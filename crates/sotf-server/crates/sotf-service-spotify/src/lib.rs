// ============================================================================
// Spotify Integration via librespot
// ============================================================================
//
// Uses librespot to connect to Spotify and decode audio.
// librespot decodes Vorbis/AAC internally and provides raw PCM samples.
// We capture these via a custom Sink and feed them to the engine's decoder thread.
//
// Authentication is OAuth2 authorization-code + PKCE (see `oauth.rs`):
// Spotify disabled username/password login server-side. Search and library
// browsing go through the Spotify Web API with the OAuth access token
// (see `web_api.rs`).

// This direct dependency pins librespot's transitive build dependency.
use sotf_services::{
    AudioQuality, PcmStream, ServiceAlbum, ServiceCredentials, ServiceError, ServiceStreamResult,
    ServiceTrack, StreamingService, redact_secret,
};
use std::collections::VecDeque;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use std::sync::{Condvar, Mutex};
use vergen as _;

mod async_runtime;
mod consts;
mod misc;
mod oauth;
#[cfg(test)]
mod test_util;
mod token_store;
mod web_api;

/// Per-packet channel capacity between librespot's `Sink` and the decoder
/// thread. Librespot delivers packets of a few thousand samples each, so 16
/// in-flight packets gives roughly one second of buffering at 44.1 kHz stereo
/// without bloating the decoder thread's working set.
const PCM_CHANNEL_CAPACITY: usize = 16;

/// f32 sample clamp range. Librespot's internal pipeline produces normalised
/// f64 samples in [-1.0, 1.0], but the dithering / normalisation passes can
/// momentarily push values slightly past the limits. We clamp before
/// downstream processing to keep the engine's contract that PCM samples are
/// inside [-1, 1].
const F32_SAMPLE_MIN: f32 = -1.0;
const F32_SAMPLE_MAX: f32 = 1.0;

pub struct SpotifyService {
    session: Option<librespot_core::Session>,
    quality: AudioQuality,
    /// Active librespot player handle. Kept alive across `start_stream` so the
    /// decoder thread keeps running, and shut down explicitly in
    /// `stop_stream` (or on drop) to release CPU and network resources.
    player: Option<ActiveStream>,
    /// Drives async HTTP from the sync trait surface (ambient runtime when
    /// available, embedded fallback otherwise).
    rt: Arc<async_runtime::AsyncRuntime>,
    /// OAuth access token; backs the Web API client. Never logged unredacted.
    access_token: Option<String>,
    web_api: Option<web_api::SpotifyWebApi>,
}

impl std::fmt::Debug for SpotifyService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpotifyService")
            .field("session", &self.session.is_some())
            .field("quality", &self.quality)
            .field("player", &self.player.is_some())
            .field(
                "access_token",
                &self.access_token.as_deref().map(redact_secret),
            )
            .field("web_api", &self.web_api.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for SpotifyService {
    fn default() -> Self {
        Self::new()
    }
}

impl SpotifyService {
    #[must_use]
    /// Create a Spotify client.
    ///
    /// # Panics
    /// Panics if the asynchronous runtime cannot be created.
    pub fn new() -> Self {
        let rt = async_runtime::AsyncRuntime::new()
            .expect("Failed to create async runtime for SpotifyService");
        Self {
            session: None,
            quality: AudioQuality::High,
            player: None,
            rt: Arc::new(rt),
            access_token: None,
            web_api: None,
        }
    }

    #[must_use]
    pub fn with_quality(mut self, quality: AudioQuality) -> Self {
        self.quality = quality;
        self
    }

    fn quality_to_bitrate(
        quality: AudioQuality,
    ) -> Result<librespot_playback::config::Bitrate, ServiceError> {
        match quality {
            AudioQuality::Low => Ok(librespot_playback::config::Bitrate::Bitrate96),
            AudioQuality::Normal => Ok(librespot_playback::config::Bitrate::Bitrate160),
            AudioQuality::High => Ok(librespot_playback::config::Bitrate::Bitrate320),
            AudioQuality::Lossless | AudioQuality::HiRes => Err(ServiceError::Other(format!(
                "Spotify {quality:?} quality is unavailable via librespot; choose High or lower"
            ))),
        }
    }

    /// Interactive OAuth login (authorization code + PKCE).
    ///
    /// Builds the Spotify authorize URL, hands it to `open_url` (the UI
    /// opens a browser), then waits on a loopback listener
    /// (`http://127.0.0.1:8898/login`) for the callback, exchanges the code
    /// for an access token, and connects a librespot `Session`. The resulting
    /// credentials are persisted under `cache_dir` so the next run can use
    /// [`Self::login_with_cached_credentials`] instead, along with the Web
    /// API token pair (`web_api_token.json`) used for search/library calls.
    ///
    /// Call from a plain thread or a multi-thread Tokio runtime.
    ///
    /// # Errors
    /// Returns an error if the callback listener, authorization exchange, persistence, or session connection fails.
    pub fn login_with_oauth(
        &mut self,
        cache_dir: &Path,
        open_url: impl FnOnce(&str),
    ) -> Result<(), ServiceError> {
        async_runtime::AsyncRuntime::ensure_supported()?;
        let client = oauth::build_client(
            consts::SPOTIFY_CLIENT_ID,
            consts::SPOTIFY_REDIRECT_URI,
            consts::SPOTIFY_AUTH_URL,
            consts::SPOTIFY_TOKEN_URL,
        )?;
        let request = oauth::build_authorize_request(&client, &consts::SPOTIFY_SCOPES);

        // The redirect URI (and thus the port) is registered against the
        // client ID, so it must match exactly — bind the fixed port.
        let listener = std::net::TcpListener::bind("127.0.0.1:8898").map_err(|e| {
            ServiceError::Other(format!(
                "Cannot bind OAuth loopback listener on 127.0.0.1:8898 ({e}); \
                 is another login already in progress?"
            ))
        })?;

        open_url(&request.url);

        let code = oauth::await_auth_code(
            &listener,
            &request.csrf_state,
            consts::OAUTH_CALLBACK_TIMEOUT,
        )?;
        let token = oauth::exchange_code(&client, code, request.verifier)?;
        log::info!(
            "[Spotify] OAuth login returned access token {}",
            redact_secret(&token.access_token)
        );

        // Persist the Web API token pair so the next restart can restore (and
        // refresh) search/library access without a new browser login — the
        // credentials librespot caches do not carry a usable Web API token.
        let web_token = token.clone();
        if let Err(e) = web_token.save(cache_dir) {
            log::warn!("[Spotify] Failed to persist Web API token: {e}");
        }

        self.connect_with_access_token(&token.access_token, Some(cache_dir), Some(web_token))
    }

    /// Restore a session from credentials cached by a previous OAuth login.
    ///
    /// Returns `Ok(false)` when the cache holds no credentials (the caller
    /// should fall back to [`Self::login_with_oauth`]).
    ///
    /// Also restores Web API access: after a restart the librespot cache
    /// holds *stored* credentials (not the OAuth token), so the token pair
    /// persisted in `web_api_token.json` is used instead, refreshing it
    /// against the token endpoint when expired.
    ///
    /// Call from a plain thread or a multi-thread Tokio runtime.
    ///
    /// # Errors
    /// Returns an error if cached credentials cannot be loaded or restored.
    pub fn login_with_cached_credentials(
        &mut self,
        cache_dir: &Path,
    ) -> Result<bool, ServiceError> {
        async_runtime::AsyncRuntime::ensure_supported()?;
        let cache = librespot_core::cache::Cache::new(Some(cache_dir), None, None, None)
            .map_err(|e| ServiceError::Other(format!("Failed to open credential cache: {e}")))?;
        let Some(credentials) = cache.credentials() else {
            return Ok(false);
        };

        // Token-based cached credentials double as the Web API token
        // (same-process re-login). After a restart the cache holds stored
        // credentials instead, so fall back to the persisted token file.
        let mut web_token = if credentials.auth_type
            == librespot_protocol::authentication::AuthenticationType::AUTHENTICATION_SPOTIFY_TOKEN
        {
            String::from_utf8(credentials.auth_data.clone())
                .ok()
                .map(|access_token| token_store::WebApiToken {
                    access_token,
                    refresh_token: String::new(),
                    // Validity is unknown; a stale token is recovered by the
                    // 401 refresh-retry in the Web API client.
                    expires_at: u64::MAX,
                })
        } else {
            token_store::WebApiToken::load(cache_dir)
        };

        // Refresh an expired Web API token before connecting, so search and
        // library calls work right after the session is restored.
        if let Some(token) = &web_token
            && token.is_expired()
            && !token.refresh_token.is_empty()
        {
            match self.rt.block_on(oauth::refresh_access_token(
                consts::SPOTIFY_TOKEN_URL,
                consts::SPOTIFY_CLIENT_ID,
                &token.refresh_token,
            )) {
                Ok(fresh) => {
                    if let Err(e) = fresh.save(cache_dir) {
                        log::warn!("[Spotify] Failed to persist refreshed Web API token: {e}");
                    }
                    web_token = Some(fresh);
                }
                Err(e) => {
                    // Keep the stale token: the Web API client's 401
                    // refresh-retry gets another shot on the next call.
                    log::warn!("[Spotify] Web API token refresh failed: {e}");
                }
            }
        }

        let session = self.rt.block_on(async {
            let session =
                librespot_core::Session::new(librespot_core::SessionConfig::default(), Some(cache));
            session
                .connect(credentials, false)
                .await
                .map(|()| session)
                .map_err(|e| ServiceError::AuthError(format!("Spotify cached login failed: {e}")))
        })?;

        log::info!("[Spotify] Authenticated from cached credentials");
        self.session = Some(session);
        if let Some(token) = web_token {
            self.access_token = Some(token.access_token.clone());
            let mut api = web_api::SpotifyWebApi::new(token.access_token, Arc::clone(&self.rt));
            if !token.refresh_token.is_empty() {
                api = api.with_refresh(Some(cache_dir.to_path_buf()), token.refresh_token);
            }
            self.web_api = Some(api);
        }
        Ok(true)
    }

    /// Connect a librespot session with an OAuth access token and set up the
    /// Web API client. When `cache_dir` is given, librespot persists the
    /// (reusable) credentials it negotiates there. `web_token` carries the
    /// refresh token when the access token came from the OAuth flow.
    fn connect_with_access_token(
        &mut self,
        token: &str,
        cache_dir: Option<&Path>,
        web_token: Option<token_store::WebApiToken>,
    ) -> Result<(), ServiceError> {
        async_runtime::AsyncRuntime::ensure_supported()?;
        // `Session::new` requires an entered Tokio runtime.
        let cache = match cache_dir {
            Some(dir) => Some(
                librespot_core::cache::Cache::new(Some(dir), None, None, None).map_err(|e| {
                    ServiceError::Other(format!("Failed to open credential cache: {e}"))
                })?,
            ),
            None => None,
        };
        let store_credentials = cache.is_some();

        let credentials = librespot_core::authentication::Credentials::with_access_token(token);
        let session = self.rt.block_on(async {
            let session =
                librespot_core::Session::new(librespot_core::SessionConfig::default(), cache);
            session
                .connect(credentials, store_credentials)
                .await
                .map(|()| session)
                .map_err(|e| ServiceError::AuthError(format!("Spotify login failed: {e}")))
        })?;

        log::info!(
            "[Spotify] Authenticated successfully (token {})",
            redact_secret(token)
        );
        self.session = Some(session);
        self.access_token = Some(token.to_string());
        let mut api = web_api::SpotifyWebApi::new(token.to_string(), Arc::clone(&self.rt));
        if let Some(web_token) = web_token
            && !web_token.refresh_token.is_empty()
        {
            api = api.with_refresh(cache_dir.map(Path::to_path_buf), web_token.refresh_token);
        }
        self.web_api = Some(api);
        Ok(())
    }

    fn web_api(&self) -> Result<&web_api::SpotifyWebApi, ServiceError> {
        self.web_api.as_ref().ok_or_else(|| {
            ServiceError::AuthError(
                "Not authenticated with the Spotify Web API (no access token); \
                 use login_with_oauth() or login_with_cached_credentials()"
                    .to_string(),
            )
        })
    }

    /// Albums saved to the user's library (requires the `user-library-read`
    /// scope, requested by `login_with_oauth`).
    ///
    /// # Errors
    /// Returns an error if authentication is missing or the saved-albums request fails.
    pub fn saved_albums(&self) -> Result<Vec<ServiceAlbum>, ServiceError> {
        self.web_api()?.saved_albums()
    }

    /// Tracks saved to the user's library (requires the `user-library-read`
    /// scope, requested by `login_with_oauth`).
    ///
    /// # Errors
    /// Returns an error if authentication is missing or the saved-tracks request fails.
    pub fn saved_tracks(&self) -> Result<Vec<ServiceTrack>, ServiceError> {
        self.web_api()?.saved_tracks()
    }

    /// Test seam for downstream integration tests: inject a Web API client
    /// pointed at `api_base` with the given access token, bypassing login.
    /// Library/search calls work against the mock; `start_stream` and
    /// `is_authenticated` still require a real librespot session.
    #[doc(hidden)]
    #[must_use]
    pub fn with_test_web_api(mut self, api_base: &str, access_token: &str) -> Self {
        self.access_token = Some(access_token.to_string());
        self.web_api = Some(
            web_api::SpotifyWebApi::new(access_token.to_string(), Arc::clone(&self.rt))
                .with_api_base(api_base),
        );
        self
    }
}

impl StreamingService for SpotifyService {
    fn authenticate(&mut self, credentials: ServiceCredentials) -> Result<(), ServiceError> {
        match credentials {
            ServiceCredentials::UsernamePassword { .. } => Err(ServiceError::AuthError(
                "Spotify disabled username/password login server-side; use \
                 SpotifyService::login_with_oauth() to sign in via browser OAuth"
                    .to_string(),
            )),
            ServiceCredentials::AccessToken(token) => {
                // No refresh token is available for a bare access token, so
                // the Web API client is built without refresh support.
                self.connect_with_access_token(&token, None, None)
            }
            ServiceCredentials::CachedSession(_) => Err(ServiceError::AuthError(
                "Raw CachedSession bytes are not supported for Spotify; use \
                 SpotifyService::login_with_cached_credentials(cache_dir)"
                    .to_string(),
            )),
            ServiceCredentials::DeviceCode => Err(ServiceError::AuthError(
                "Spotify uses the authorization-code flow, not device codes; \
                 use SpotifyService::login_with_oauth()"
                    .to_string(),
            )),
        }
    }

    fn is_authenticated(&self) -> bool {
        self.session.is_some()
    }

    fn search_tracks(&self, query: &str, limit: u32) -> Result<Vec<ServiceTrack>, ServiceError> {
        self.web_api()?.search_tracks(query, limit)
    }

    fn search_albums(&self, query: &str, limit: u32) -> Result<Vec<ServiceAlbum>, ServiceError> {
        self.web_api()?.search_albums(query, limit)
    }

    fn album_tracks(&self, album_id: &str) -> Result<Vec<ServiceTrack>, ServiceError> {
        self.web_api()?.album_tracks(album_id)
    }

    fn start_stream(
        &mut self,
        track_id: &str,
        quality: AudioQuality,
    ) -> Result<ServiceStreamResult, ServiceError> {
        let bitrate = Self::quality_to_bitrate(quality)?;
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| ServiceError::AuthError("Not authenticated".to_string()))?
            .clone();

        let track_uri = if track_id.starts_with("spotify:track:") {
            track_id.to_string()
        } else {
            format!("spotify:track:{track_id}")
        };

        let spotify_id = librespot_core::SpotifyUri::from_uri(&track_uri)
            .map_err(|e| ServiceError::NotFound(format!("Invalid track URI: {e:?}")))?;

        self.stop_stream();
        self.quality = quality;
        let pcm = Arc::new(PcmQueue::new(PCM_CHANNEL_CAPACITY));
        let player_config = librespot_playback::config::PlayerConfig {
            bitrate,
            ..Default::default()
        };

        let sink_pcm = Arc::clone(&pcm);
        let sink_builder = move || -> Box<dyn librespot_playback::audio_backend::Sink> {
            Box::new(ChannelSink::new(sink_pcm))
        };

        let player = librespot_playback::player::Player::new(
            player_config,
            session.clone(),
            Box::new(librespot_playback::mixer::NoOpVolume),
            sink_builder,
        );

        // Register before loading so a short or unavailable track cannot race
        // the subscription. The player retains its sink even after EOF.
        watch_player_events(player.get_player_event_channel(), Arc::clone(&pcm));
        player.load(spotify_id, true, 0);

        log::info!("[Spotify] Streaming track {track_id} at {quality:?} quality");
        self.player = Some(ActiveStream {
            player,
            pcm: Arc::clone(&pcm),
        });
        let reader = ChannelReader::new(pcm);

        Ok(ServiceStreamResult::Pcm(PcmStream {
            sample_rate: 44100, // Spotify always outputs 44.1kHz
            channels: 2,
            // `bits_per_sample` is metadata-only per the trait; samples on the
            // wire are f32. Reflect that.
            bits_per_sample: 32,
            total_frames: None, // Unknown until track metadata is fetched.
            reader: Box::new(reader),
        }))
    }

    fn stop_stream(&mut self) {
        if let Some(stream) = self.player.take() {
            stream.pcm.cancel();
            stream.player.stop();
        }
    }

    fn service_name(&self) -> &'static str {
        "Spotify"
    }
}

impl Drop for SpotifyService {
    fn drop(&mut self) {
        self.stop_stream();
    }
}

fn watch_player_events(
    mut events: librespot_playback::player::PlayerEventChannel,
    pcm: Arc<PcmQueue>,
) {
    std::thread::spawn(move || {
        use librespot_playback::player::PlayerEvent;
        while let Some(event) = events.blocking_recv() {
            match event {
                PlayerEvent::EndOfTrack { .. } => {
                    pcm.finish();
                    return;
                }
                PlayerEvent::Unavailable { .. } => {
                    pcm.fail();
                    return;
                }
                _ => {}
            }
        }
        pcm.fail();
    });
}

struct ActiveStream {
    player: Arc<librespot_playback::player::Player>,
    pcm: Arc<PcmQueue>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PcmState {
    Open,
    Finished,
    Failed,
    Cancelled,
}

struct PcmQueueInner {
    packets: VecDeque<Vec<f32>>,
    state: PcmState,
}

struct PcmQueue {
    inner: Mutex<PcmQueueInner>,
    changed: Condvar,
    capacity: usize,
}

impl PcmQueue {
    fn new(capacity: usize) -> Self {
        Self {
            inner: Mutex::new(PcmQueueInner {
                packets: VecDeque::new(),
                state: PcmState::Open,
            }),
            changed: Condvar::new(),
            capacity,
        }
    }

    fn send(&self, samples: Vec<f32>) -> bool {
        let mut inner = self.inner.lock().unwrap();
        while inner.packets.len() >= self.capacity && inner.state == PcmState::Open {
            inner = self.changed.wait(inner).unwrap();
        }
        if inner.state == PcmState::Open {
            inner.packets.push_back(samples);
            self.changed.notify_all();
            true
        } else {
            false
        }
    }

    fn transition(&self, state: PcmState) {
        let mut inner = self.inner.lock().unwrap();
        if state == PcmState::Cancelled || inner.state == PcmState::Open {
            inner.state = state;
            if state == PcmState::Cancelled {
                inner.packets.clear();
            }
            self.changed.notify_all();
        }
    }

    fn finish(&self) {
        self.transition(PcmState::Finished);
    }
    fn fail(&self) {
        self.transition(PcmState::Failed);
    }
    fn cancel(&self) {
        self.transition(PcmState::Cancelled);
    }
}

// ============================================================================
// librespot Sink that captures PCM to a channel
// ============================================================================

struct ChannelSink {
    pcm: Arc<PcmQueue>,
}

impl ChannelSink {
    fn new(pcm: Arc<PcmQueue>) -> Self {
        Self { pcm }
    }
}

impl librespot_playback::audio_backend::Sink for ChannelSink {
    fn start(&mut self) -> Result<(), librespot_playback::audio_backend::SinkError> {
        Ok(())
    }

    fn stop(&mut self) -> Result<(), librespot_playback::audio_backend::SinkError> {
        Ok(())
    }

    fn write(
        &mut self,
        packet: librespot_playback::decoder::AudioPacket,
        _converter: &mut librespot_playback::convert::Converter,
    ) -> librespot_playback::audio_backend::SinkResult<()> {
        match packet {
            librespot_playback::decoder::AudioPacket::Samples(samples) => {
                // librespot delivers normalised f64 interleaved samples in
                // [-1.0, 1.0]. Convert to f32 with a defensive clamp — see
                // `convert_librespot_samples` for the rationale and tests.
                let f32_samples = convert_librespot_samples(&samples);
                if self.pcm.send(f32_samples) {
                    Ok(())
                } else {
                    Err(librespot_playback::audio_backend::SinkError::OnWrite(
                        "Spotify PCM stream closed".into(),
                    ))
                }
            }
            librespot_playback::decoder::AudioPacket::Raw(_) => {
                // We don't handle raw encoded data; this shouldn't happen with
                // our config (we only use the Vorbis decoder path).
                Ok(())
            }
        }
    }
}

/// Convert a slice of librespot f64 PCM samples (interleaved, range
/// [-1.0, 1.0]) to f32, clamping out-of-range values that may appear after
/// librespot's normalisation / dithering passes.
///
/// Exposed as a free function so it can be unit-tested without needing the
/// librespot stack.
#[expect(
    clippy::cast_possible_truncation,
    reason = "The audio boundary intentionally quantizes librespot f64 PCM to f32"
)]
fn convert_librespot_samples(samples: &[f64]) -> Vec<f32> {
    samples
        .iter()
        .map(|&s| (s as f32).clamp(F32_SAMPLE_MIN, F32_SAMPLE_MAX))
        .collect()
}

// ============================================================================
// Reader that consumes PCM from the channel
// ============================================================================

struct ChannelReader {
    pcm: Arc<PcmQueue>,
    current_buf: Vec<u8>,
    pos: usize,
}

impl ChannelReader {
    fn new(pcm: Arc<PcmQueue>) -> Self {
        Self {
            pcm,
            current_buf: Vec::new(),
            pos: 0,
        }
    }
}

impl Drop for ChannelReader {
    fn drop(&mut self) {
        self.pcm.cancel();
    }
}

impl Read for ChannelReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let mut inner = self.pcm.inner.lock().unwrap();
            if inner.state == PcmState::Cancelled {
                return Ok(0);
            }
            if self.pos < self.current_buf.len() {
                let to_copy = buf.len().min(self.current_buf.len() - self.pos);
                buf[..to_copy].copy_from_slice(&self.current_buf[self.pos..self.pos + to_copy]);
                self.pos += to_copy;
                return Ok(to_copy);
            }
            let deadline = std::time::Instant::now() + std::time::Duration::from_millis(50);
            while inner.packets.is_empty() && inner.state == PcmState::Open {
                let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                if remaining.is_zero() {
                    return Err(std::io::Error::from(std::io::ErrorKind::WouldBlock));
                }
                inner = self.pcm.changed.wait_timeout(inner, remaining).unwrap().0;
            }
            if let Some(samples) = inner.packets.pop_front() {
                self.pcm.changed.notify_all();
                drop(inner);
                self.current_buf.clear();
                self.current_buf.reserve(samples.len() * 4);
                for sample in samples {
                    self.current_buf.extend_from_slice(&sample.to_le_bytes());
                }
                self.pos = 0;
                continue;
            }
            return match inner.state {
                PcmState::Failed => Err(std::io::Error::other(
                    "Spotify track unavailable or player exited",
                )),
                _ => Ok(0),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn unsupported_quality_fails_before_authentication_or_stream_changes() {
        let mut service = SpotifyService::new();
        for quality in [AudioQuality::Lossless, AudioQuality::HiRes] {
            let error = service.start_stream("track", quality).unwrap_err();
            assert!(error.to_string().contains("choose High or lower"));
            assert!(service.player.is_none());
            assert!(matches!(service.quality, AudioQuality::High));
        }
        for quality in [AudioQuality::Low, AudioQuality::Normal, AudioQuality::High] {
            assert!(SpotifyService::quality_to_bitrate(quality).is_ok());
        }
    }

    #[test]
    fn current_thread_runtime_returns_error_before_login_or_http() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let mut service =
                SpotifyService::new().with_test_web_api("http://127.0.0.1:1", "token");
            let error = service.search_tracks("query", 1).unwrap_err();
            assert!(error.to_string().contains("current-thread Tokio runtime"));
            let error = service
                .login_with_oauth(std::path::Path::new("."), |_| panic!("browser opened"))
                .unwrap_err();
            assert!(error.to_string().contains("current-thread Tokio runtime"));
            assert!(!service.is_authenticated());
        });
    }

    #[test]
    fn service_requests_succeed_on_supported_runtimes() {
        let server = crate::test_util::spawn_mock_server(|_| {
            (200, r#"{"tracks":{"items":[],"next":null}}"#.into())
        });
        let service = SpotifyService::new().with_test_web_api(&server.base_url, "token");
        assert!(service.search_tracks("query", 1).unwrap().is_empty());
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            assert!(service.search_tracks("query", 1).unwrap().is_empty());
        });
    }

    #[test]
    fn test_convert_librespot_samples_basic() {
        // f64 in [-1, 1] should map to f32 with the same value.
        let input: Vec<f64> = vec![0.0, 0.5, -0.5, 1.0, -1.0];
        let out = convert_librespot_samples(&input);
        assert_eq!(out.len(), input.len());
        for (a, b) in out.iter().zip(input.iter()) {
            assert!((*a as f64 - *b).abs() < 1e-6, "got {a} expected {b}");
        }
    }

    #[test]
    fn test_convert_librespot_samples_clamps_out_of_range() {
        // Slightly over- and under-range f64 values (which the dithering /
        // normalisation passes can occasionally produce) must be clamped to
        // [-1.0, 1.0] before reaching the engine.
        let input: Vec<f64> = vec![1.5, -1.5, 2.0, -2.0, 1.0000001, -1.0000001];
        let out = convert_librespot_samples(&input);
        for s in &out {
            assert!(*s <= 1.0 && *s >= -1.0, "sample {s} out of range");
        }
        assert_eq!(out[0], 1.0);
        assert_eq!(out[1], -1.0);
        assert_eq!(out[2], 1.0);
        assert_eq!(out[3], -1.0);
    }

    #[test]
    fn test_convert_librespot_samples_does_not_divide_by_32768() {
        // This is the bug the review flagged: the original code treated each
        // element as i16 and divided by 32768, which against the actual f64
        // input would produce essentially silence. A sample of 0.5 must map
        // to roughly 0.5, NOT 0.5 / 32768 ≈ 1.5e-5.
        let out = convert_librespot_samples(&[0.5f64]);
        assert!(
            out[0] > 0.49 && out[0] < 0.51,
            "expected ~0.5, got {} — sample format conversion is wrong",
            out[0]
        );
    }

    #[test]
    fn test_channel_reader_eof_after_finish() {
        let pcm = Arc::new(PcmQueue::new(4));
        pcm.send(vec![0.25f32, -0.25]);
        pcm.finish();
        let mut reader = ChannelReader::new(pcm);
        // Read the buffered packet (8 bytes = 2 * f32).
        let mut buf = [0u8; 32];
        let n = reader.read(&mut buf).unwrap();
        assert_eq!(n, 8, "should read both f32 samples as 8 bytes");

        // Next read must return Ok(0) — EOF — not hang.
        let n = reader.read(&mut buf).unwrap();
        assert_eq!(n, 0, "finished stream must signal EOF");
    }

    #[test]
    fn reader_skips_empty_packets_and_empty_reads_do_not_wait() {
        let pcm = Arc::new(PcmQueue::new(4));
        let mut reader = ChannelReader::new(Arc::clone(&pcm));
        assert_eq!(reader.read(&mut []).unwrap(), 0);
        pcm.send(vec![]);
        pcm.send(vec![0.25]);
        let mut bytes = [0; 4];
        assert_eq!(reader.read(&mut bytes).unwrap(), 4);
        assert_eq!(f32::from_le_bytes(bytes), 0.25);
    }

    #[test]
    fn idle_reader_yields_then_resumes_without_ending_stream() {
        let pcm = Arc::new(PcmQueue::new(1));
        let mut reader = ChannelReader::new(Arc::clone(&pcm));
        let mut bytes = [0; 4];
        assert_eq!(
            reader.read(&mut bytes).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        pcm.send(vec![0.5]);
        assert_eq!(reader.read(&mut bytes).unwrap(), 4);
        assert_eq!(f32::from_le_bytes(bytes), 0.5);
        pcm.finish();
        assert_eq!(reader.read(&mut bytes).unwrap(), 0);
    }

    #[test]
    fn end_event_drains_queued_pcm_while_sink_is_retained() {
        use librespot_playback::audio_backend::Sink;
        use librespot_playback::decoder::AudioPacket;
        use librespot_playback::player::PlayerEvent;
        let pcm = Arc::new(PcmQueue::new(4));
        let mut sink = ChannelSink::new(Arc::clone(&pcm));
        let mut converter = librespot_playback::convert::Converter::new(None);
        sink.write(AudioPacket::Samples(vec![0.5, -0.25]), &mut converter)
            .unwrap();
        let (event_tx, event_rx) = tokio::sync::mpsc::unbounded_channel();
        watch_player_events(event_rx, Arc::clone(&pcm));
        event_tx
            .send(PlayerEvent::EndOfTrack {
                play_request_id: 0,
                track_id: librespot_core::SpotifyUri::from_uri(
                    "spotify:track:0000000000000000000000",
                )
                .unwrap(),
            })
            .unwrap();
        let mut reader = ChannelReader::new(Arc::clone(&pcm));
        let mut bytes = [0; 8];
        assert_eq!(reader.read(&mut bytes).unwrap(), 8);
        assert_eq!(f32::from_le_bytes(bytes[..4].try_into().unwrap()), 0.5);
        assert_eq!(f32::from_le_bytes(bytes[4..].try_into().unwrap()), -0.25);
        assert_eq!(reader.read(&mut bytes).unwrap(), 0);
        drop(sink);
    }

    #[test]
    fn cancellation_releases_blocked_sink_and_reader() {
        use std::sync::mpsc;
        use std::time::Duration;
        let timeout = Duration::from_secs(2);
        let pcm = Arc::new(PcmQueue::new(1));
        pcm.send(vec![1.0]);
        let (started_tx, started_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let producer_pcm = Arc::clone(&pcm);
        let producer = std::thread::spawn(move || {
            use librespot_playback::audio_backend::Sink;
            let mut sink = ChannelSink::new(producer_pcm);
            let mut converter = librespot_playback::convert::Converter::new(None);
            started_tx.send(()).unwrap();
            let result = sink.write(
                librespot_playback::decoder::AudioPacket::Samples(vec![0.5]),
                &mut converter,
            );
            done_tx.send(result.is_err()).unwrap();
        });
        started_rx.recv_timeout(timeout).unwrap();
        assert!(done_rx.recv_timeout(Duration::from_millis(30)).is_err());
        pcm.cancel();
        assert!(done_rx.recv_timeout(timeout).unwrap());
        producer.join().unwrap();
        let mut reader = ChannelReader::new(Arc::clone(&pcm));
        assert_eq!(reader.read(&mut [0; 4]).unwrap(), 0);

        let pcm = Arc::new(PcmQueue::new(1));
        let reader_pcm = Arc::clone(&pcm);
        let (done_tx, done_rx) = mpsc::channel();
        let reader_thread = std::thread::spawn(move || {
            let mut reader = ChannelReader::new(reader_pcm);
            done_tx.send(reader.read(&mut [0; 4]).unwrap()).unwrap();
        });
        pcm.cancel();
        assert_eq!(done_rx.recv_timeout(timeout).unwrap(), 0);
        reader_thread.join().unwrap();
    }

    #[test]
    fn cancellation_discards_partially_read_packet() {
        let pcm = Arc::new(PcmQueue::new(1));
        pcm.send(vec![0.25, 0.5]);
        let mut reader = ChannelReader::new(Arc::clone(&pcm));
        assert_eq!(reader.read(&mut [0; 4]).unwrap(), 4);
        pcm.cancel();
        assert_eq!(reader.read(&mut [0; 4]).unwrap(), 0);
    }

    #[test]
    fn dropping_reader_releases_backpressured_producer() {
        use std::sync::mpsc;
        use std::time::Duration;
        let pcm = Arc::new(PcmQueue::new(1));
        let reader = ChannelReader::new(Arc::clone(&pcm));
        pcm.send(vec![1.0]);
        let (done_tx, done_rx) = mpsc::channel();
        let producer_pcm = Arc::clone(&pcm);
        let producer = std::thread::spawn(move || {
            producer_pcm.send(vec![2.0]);
            done_tx.send(()).unwrap();
        });
        drop(reader);
        done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        producer.join().unwrap();
    }

    #[test]
    fn test_channel_reader_roundtrip_f32_bytes() {
        // f32 samples sent over the channel come back as little-endian bytes.
        let pcm = Arc::new(PcmQueue::new(4));
        let samples = vec![1.0f32, -1.0, 0.5];
        pcm.send(samples.clone());
        pcm.finish();
        let mut reader = ChannelReader::new(pcm);
        let mut buf = vec![0u8; samples.len() * 4];
        let n = reader.read(&mut buf).unwrap();
        assert_eq!(n, buf.len());

        for (i, s) in samples.iter().enumerate() {
            let bytes: [u8; 4] = buf[i * 4..i * 4 + 4].try_into().unwrap();
            assert_eq!(f32::from_le_bytes(bytes), *s);
        }
    }

    #[test]
    fn authenticate_rejects_username_password_credentials() {
        // Spotify disabled password auth server-side; the trait method must
        // steer callers to the OAuth login instead of attempting a connect.
        let mut service = SpotifyService::new();
        let result = service.authenticate(ServiceCredentials::UsernamePassword {
            username: "alice".to_string(),
            password: "secret".to_string(),
        });
        match result {
            Err(ServiceError::AuthError(msg)) => {
                assert!(msg.contains("login_with_oauth"), "got: {msg}");
            }
            other => panic!("expected AuthError, got: {other:?}"),
        }
    }

    #[test]
    fn authenticate_rejects_empty_username_password() {
        // Regression: this used to panic inside `Session::new`
        // (`Handle::current()` with no runtime). Username/password auth now
        // fails fast with an AuthError directing the user to OAuth, before
        // any librespot session is constructed — no panic, no credential leak.
        let mut service = SpotifyService::new();
        let result = service.authenticate(ServiceCredentials::UsernamePassword {
            username: "".to_string(),
            password: "".to_string(),
        });
        assert!(result.is_err());
        match result {
            Err(ServiceError::AuthError(msg)) => {
                assert!(msg.contains("login_with_oauth"), "got: {msg}");
            }
            other => panic!("expected AuthError, got: {other:?}"),
        }
    }

    #[test]
    fn authenticate_access_token_works_without_ambient_runtime() {
        // Regression: this used to fail fast with "No tokio runtime" (and
        // before that, panic inside `Session::new` on `Handle::current()`).
        // The session work now runs inside the service's own runtime, so the
        // call must proceed to the actual connect — which fails here on the
        // bogus token — instead of erroring on the missing ambient runtime.
        let mut service = SpotifyService::new();
        let result =
            service.authenticate(ServiceCredentials::AccessToken("some-token".to_string()));
        match result {
            Err(ServiceError::Other(msg)) => {
                assert!(!msg.contains("No tokio runtime"), "got: {msg}");
            }
            // A failed connect surfaces as AuthError; either way the runtime
            // pre-check is gone and nothing panicked.
            Err(ServiceError::AuthError(_)) => {}
            other => panic!("expected connect failure, got: {other:?}"),
        }
        assert!(!service.is_authenticated());
    }

    #[test]
    fn authenticate_rejects_cached_session_and_device_code() {
        let mut service = SpotifyService::new();
        let result = service.authenticate(ServiceCredentials::CachedSession(vec![1, 2, 3]));
        match result {
            Err(ServiceError::AuthError(msg)) => {
                assert!(msg.contains("login_with_cached_credentials"), "got: {msg}");
            }
            other => panic!("expected AuthError, got: {other:?}"),
        }

        let result = service.authenticate(ServiceCredentials::DeviceCode);
        match result {
            Err(ServiceError::AuthError(msg)) => {
                assert!(msg.contains("login_with_oauth"), "got: {msg}");
            }
            other => panic!("expected AuthError, got: {other:?}"),
        }
    }

    #[test]
    fn login_with_cached_credentials_returns_false_when_nothing_cached() {
        // A fresh cache dir has no credentials.json; must report false (not
        // error, not panic) and must not require a tokio runtime.
        let dir = std::env::temp_dir().join(format!(
            "sotf-spotify-empty-cache-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut service = SpotifyService::new();
        let result = service.login_with_cached_credentials(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        match result {
            Ok(false) => {}
            other => panic!("expected Ok(false), got: {other:?}"),
        }
        assert!(!service.is_authenticated());
    }

    #[test]
    fn login_with_cached_credentials_works_from_runtime_less_thread() {
        // Regression: the engine's decoder thread is a plain `std::thread`
        // with no tokio runtime, and the old `Handle::try_current()` pre-check
        // made cached login fail there with "No tokio runtime" even though
        // the service owns a runtime it could do the work in. Seed a cache
        // with valid-looking stored credentials and call from a bare thread:
        // the connect must be attempted (and fail on the bogus credentials /
        // no network), not rejected up front.
        let dir = std::env::temp_dir().join(format!(
            "sotf-spotify-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let cache = librespot_core::cache::Cache::new(Some(&dir), None, None, None).unwrap();
        cache.save_credentials(&librespot_core::authentication::Credentials {
            username: Some("sotf-test".to_string()),
            auth_type: librespot_protocol::authentication::AuthenticationType::AUTHENTICATION_STORED_SPOTIFY_CREDENTIALS,
            auth_data: b"not-a-real-stored-credential".to_vec(),
        });

        let dir_in_thread = dir.clone();
        let result = std::thread::spawn(move || {
            let mut service = SpotifyService::new();
            service.login_with_cached_credentials(&dir_in_thread)
        })
        .join()
        .expect("login panicked on a runtime-less thread");
        let _ = std::fs::remove_dir_all(&dir);

        match result {
            // The expected outcome: librespot rejected the bogus stored
            // credentials (or the network was unavailable).
            Err(ServiceError::AuthError(_)) | Err(ServiceError::NetworkError(_)) => {}
            Err(ServiceError::Other(msg)) => {
                assert!(!msg.contains("No tokio runtime"), "got: {msg}");
            }
            // A connect that somehow succeeded is fine too — the point is the
            // runtime pre-check is gone.
            _ => {}
        }
    }

    #[test]
    fn search_before_login_is_auth_error() {
        let service = SpotifyService::new();
        match service.search_tracks("anything", 5) {
            Err(ServiceError::AuthError(msg)) => {
                assert!(msg.contains("no access token"), "got: {msg}");
            }
            other => panic!("expected AuthError, got: {other:?}"),
        }
        assert!(service.search_albums("anything", 5).is_err());
        assert!(service.album_tracks("abc").is_err());
        assert!(service.saved_albums().is_err());
        assert!(service.saved_tracks().is_err());
    }
}
