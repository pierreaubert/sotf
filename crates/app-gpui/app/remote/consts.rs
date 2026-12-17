#[cfg(any(target_os = "linux", target_os = "windows"))]
use super::delete::delete_persisted_remote_server_token;
#[cfg(not(any(
    target_os = "ios",
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)))]
use super::delete::delete_persisted_remote_server_token;
#[cfg(target_os = "ios")]
use super::delete::delete_persisted_remote_server_token;
#[cfg(target_os = "macos")]
use super::delete::delete_persisted_remote_server_token;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use super::load::load_persisted_remote_server_token;
#[cfg(not(any(
    target_os = "ios",
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)))]
use super::load::load_persisted_remote_server_token;
#[cfg(target_os = "ios")]
use super::load::load_persisted_remote_server_token;
#[cfg(target_os = "macos")]
use super::load::load_persisted_remote_server_token;
#[cfg(target_os = "ios")]
use super::misc::persist_remote_library_identity;
use super::misc::refresh_remote_cache_worker;
use super::misc::remote_add_album_to_queue_worker;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use super::save::save_persisted_remote_server_token;
#[cfg(not(any(
    target_os = "ios",
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)))]
use super::save::save_persisted_remote_server_token;
#[cfg(target_os = "ios")]
use super::save::save_persisted_remote_server_token;
#[cfg(target_os = "macos")]
use super::save::save_persisted_remote_server_token;
use crate::app::App;
use crate::app::state::app::{
    RemoteAlbumQueueCommandResult, RemoteCacheRefreshError, RemoteCacheRefreshResult,
    RemoteRefreshRequests, RemoteServerProbeStatus,
};
use crate::app::types::ToastMessage;
use std::sync::mpsc;
use std::time::Duration;

const DEFAULT_DISCOVERY_TIMEOUT: Duration = Duration::from_secs(2);

const DEFAULT_REMOTE_PROBE_TIMEOUT: Duration = Duration::from_secs(3);

const DEFAULT_REMOTE_ALBUM_PAGE_LIMIT: usize = 50;

impl App {
    pub fn start_remote_server_discovery(&mut self) {
        self.start_remote_server_discovery_with_timeout(DEFAULT_DISCOVERY_TIMEOUT);
    }

    ///
    /// # Panics
    /// Panics if the remote worker thread cannot be spawned.
    pub fn start_remote_server_discovery_with_timeout(&mut self, timeout: Duration) {
        if self.remote.discovery_running {
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.remote.discovery_receiver = Some(rx);
        self.remote.discovery_running = true;
        self.remote.discovery_error = None;

        std::thread::Builder::new()
            .name("sotf-remote-discovery".into())
            .spawn(move || {
                let result = tokio::runtime::Runtime::new()
                    .map_err(|err| format!("Failed to start discovery runtime: {err}"))
                    .and_then(|rt| {
                        rt.block_on(sotf_audio_player::lan_discovery::discover_sotf_api_servers(
                            timeout,
                        ))
                    });
                let _ = tx.send(result);
            })
            .expect("spawn SOTF remote discovery thread");
    }

    pub fn update_remote_server_discovery(&mut self) {
        let result = match self.remote.discovery_receiver.as_ref() {
            Some(rx) => match rx.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Err("SOTF remote discovery worker disconnected".to_string())
                }
            },
            None => return,
        };

        self.remote.discovery_receiver = None;
        self.remote.discovery_running = false;

        match result {
            Ok(servers) => {
                let merged = self.remote.merge_discovered_servers(servers);
                if merged > 0 {
                    if self.save_remote_server_store("save discovered SOTF servers") {
                        self.ui_state.toast_message = Some(ToastMessage::success(format!(
                            "Found {merged} SOTF server(s)."
                        )));
                    }
                } else {
                    self.ui_state.toast_message = Some(ToastMessage::info(
                        "No SOTF servers found on the local network.",
                    ));
                }
            }
            Err(err) => {
                self.remote.discovery_error = Some(err.clone());
                self.ui_state.toast_message = Some(ToastMessage::warning(format!(
                    "SOTF discovery failed: {err}"
                )));
            }
        }
    }

    ///
    /// # Panics
    /// Panics if the remote worker thread cannot be spawned.
    pub fn start_remote_server_probe(&mut self, server_id: &str) -> bool {
        if self.remote.server_probe_receiver.is_some() {
            self.ui_state.toast_message = Some(ToastMessage::warning(
                "A SOTF server test is already running.",
            ));
            return false;
        }

        let Some(server) = self
            .remote
            .server_store
            .servers
            .iter()
            .find(|server| server.id == server_id)
            .cloned()
        else {
            return false;
        };

        let server_id = server.id.clone();
        let api_base_url = server.api_base_url.clone();
        let (tx, rx) = mpsc::channel();
        self.remote
            .set_server_probe_status(server_id.clone(), RemoteServerProbeStatus::Testing);
        self.remote.server_probe_receiver = Some(rx);

        std::thread::Builder::new()
            .name("sotf-remote-probe".into())
            .spawn(move || {
                let status = probe_remote_server_public(&api_base_url);
                let _ = tx.send((server_id, status));
            })
            .expect("spawn SOTF remote probe thread");

        true
    }

    pub fn update_remote_server_probe(&mut self) {
        let Some(rx) = self.remote.server_probe_receiver.as_ref() else {
            return;
        };

        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => (
                String::new(),
                RemoteServerProbeStatus::Failed("SOTF server test worker disconnected".to_string()),
            ),
        };

        self.remote.server_probe_receiver = None;
        let (server_id, status) = result;
        if !server_id.is_empty() {
            self.remote
                .set_server_probe_status(server_id.clone(), status.clone());
        }

        match status {
            RemoteServerProbeStatus::Reachable { friendly_name, .. } => {
                if self.remote.server_store.selected_server_id.as_deref()
                    == Some(server_id.as_str())
                {
                    if self.remote.cache_updates_disabled || self.remote.cache_last_error.is_some()
                    {
                        self.remote.reset_remote_cache_updater();
                        self.remote.refresh_requests = RemoteRefreshRequests {
                            state: true,
                            queue: true,
                            visible_album_page: true,
                        };
                    }
                    self.start_remote_event_stream();
                }
                self.ui_state.toast_message = Some(ToastMessage::success(format!(
                    "{friendly_name} is reachable."
                )));
            }
            RemoteServerProbeStatus::Failed(err) => {
                self.ui_state.toast_message = Some(ToastMessage::warning(format!(
                    "SOTF server test failed: {err}"
                )));
            }
            RemoteServerProbeStatus::Testing
            | RemoteServerProbeStatus::AwaitingCertificateApproval(_) => {}
        }
    }

    /// Approve a pending TOFU certificate fingerprint and start a background probe.
    ///
    /// # Panics
    /// Panics if the OS fails to spawn the certificate approval worker thread.
    pub fn approve_remote_server_certificate(&mut self, server_id: &str) {
        if self.remote.server_probe_receiver.is_some() {
            return;
        }
        let Some(RemoteServerProbeStatus::AwaitingCertificateApproval(fingerprint)) =
            self.remote.server_probe_statuses.get(server_id)
        else {
            return;
        };
        let fingerprint = fingerprint.clone();
        let Some(server) = self
            .remote
            .server_store
            .servers
            .iter()
            .find(|server| server.id == server_id)
        else {
            return;
        };
        let api_base_url = server.api_base_url.clone();
        let server_id = server_id.to_string();
        let (tx, rx) = mpsc::channel();
        self.remote
            .set_server_probe_status(server_id.clone(), RemoteServerProbeStatus::Testing);
        self.remote.server_probe_receiver = Some(rx);
        let fallback_server_id = server_id.clone();
        if let Err(err) = std::thread::Builder::new()
            .name("sotf-certificate-approval".into())
            .spawn(move || {
                let result = tokio::runtime::Runtime::new()
                    .map_err(|e| e.to_string())
                    .and_then(|rt| {
                        rt.block_on(
                            sotf_audio_player::sotf_api_client::approve_server_certificate(
                                &api_base_url,
                                &fingerprint,
                            ),
                        )
                        .map_err(|e| e.to_string())
                    });
                let status = match result {
                    Ok(()) => probe_remote_server_public(&api_base_url),
                    Err(error) => RemoteServerProbeStatus::Failed(error),
                };
                let _ = tx.send((server_id, status));
            })
        {
            self.remote.server_probe_receiver = None;
            self.remote.set_server_probe_status(
                fallback_server_id,
                RemoteServerProbeStatus::Failed(err.to_string()),
            );
        }
    }

    /// Adds manual remote server.
    ///
    /// # Errors
    /// Returns an error if connection or QR data are invalid, tokens cannot be stored, or server-store persistence fails.
    pub fn add_manual_remote_server(
        &mut self,
        friendly_name: impl Into<String>,
        api_base_url: impl Into<String>,
    ) -> Result<String, String> {
        let id = self
            .remote
            .add_manual_server_record(friendly_name, api_base_url)?;
        if !self.save_remote_server_store("save manual SOTF server") {
            return Err("failed to save remote server store".to_string());
        }
        self.ui_state.toast_message = Some(ToastMessage::success("SOTF server saved."));
        Ok(id)
    }

    /// Adds manual remote server from inputs.
    ///
    /// # Errors
    /// Returns an error if connection or QR data are invalid, tokens cannot be stored, or server-store persistence fails.
    pub fn add_manual_remote_server_from_inputs(&mut self) -> Result<String, String> {
        let id = self.remote.add_manual_server_from_inputs()?;
        if !self.save_remote_server_store("save manual SOTF server") {
            return Err("failed to save remote server store".to_string());
        }
        let token_persisted = self.save_cached_remote_server_token(&id);
        let _ = self.select_remote_server(&id);
        self.ui_state.toast_message = if token_persisted {
            Some(ToastMessage::success("SOTF server saved."))
        } else {
            Some(ToastMessage::warning(
                "SOTF server saved, but the API token could not be stored in Keychain.",
            ))
        };
        Ok(id)
    }

    /// Adds remote server from qr payload.
    ///
    /// # Errors
    /// Returns an error if connection or QR data are invalid, tokens cannot be stored, or server-store persistence fails.
    pub fn add_remote_server_from_qr_payload(&mut self, payload: &str) -> Result<String, String> {
        let parsed = sotf_audio_player::server::parse_sotf_api_connection_qr_payload(payload)?;
        let id = self
            .remote
            .add_manual_server_record(parsed.name, parsed.url)?;
        self.remote.server_tokens.insert(id.clone(), parsed.token);
        if !self.save_remote_server_store("save QR SOTF server") {
            return Err("failed to save remote server store".to_string());
        }
        let token_persisted = self.save_cached_remote_server_token(&id);
        let _ = self.select_remote_server(&id);
        let _ = self.start_remote_server_probe(&id);
        self.ui_state.toast_message = if token_persisted {
            Some(ToastMessage::success("SOTF server added from QR code."))
        } else {
            Some(ToastMessage::warning(
                "SOTF server added from QR code, but the API token could not be stored.",
            ))
        };
        Ok(id)
    }

    #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
    /// Adds remote server from qr image file.
    ///
    /// # Errors
    /// Returns an error if connection or QR data are invalid, tokens cannot be stored, or server-store persistence fails.
    pub fn add_remote_server_from_qr_image_file(
        &mut self,
        path: &std::path::Path,
    ) -> Result<String, String> {
        let payload = decode_sotf_api_qr_image_file(path)?;
        self.add_remote_server_from_qr_payload(&payload)
    }

    pub fn update_manual_remote_server_name(&mut self, name: impl Into<String>) {
        self.remote.set_manual_server_name(name);
    }

    pub fn update_manual_remote_server_url(&mut self, api_base_url: impl Into<String>) {
        self.remote.set_manual_api_base_url(api_base_url);
    }

    pub fn update_manual_remote_server_token(&mut self, token: impl Into<String>) {
        self.remote.set_manual_auth_token(token);
    }

    pub fn select_remote_server(&mut self, server_id: &str) -> bool {
        if !self.remote.server_store.select(server_id) {
            return false;
        }
        if self
            .remote
            .server_store
            .selected_server()
            .is_some_and(|server| {
                server
                    .api_base_url
                    .get(..8)
                    .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
            })
        {
            let _ = self.start_remote_server_probe(server_id);
        }
        // Drop any existing event stream and start a new one for the selected server
        self.remote.event_stream_receiver = None;
        self.remote.album_cache.invalidate_server(server_id);
        self.remote.current_state = None;
        self.remote.current_queue = None;
        self.remote.clear_remote_album_page();
        self.remote.reset_remote_cache_updater();
        self.remote.refresh_requests = RemoteRefreshRequests {
            state: true,
            queue: true,
            visible_album_page: true,
        };
        self.load_persisted_remote_server_token(server_id);
        if self
            .remote
            .server_tokens
            .get(server_id)
            .is_some_and(|token| !token.trim().is_empty())
        {
            self.start_remote_event_stream();
        } else {
            self.ui_state.toast_message = Some(ToastMessage::warning(
                "SOTF API token required. Enter the token from the server settings.",
            ));
        }
        self.save_remote_server_store("save selected SOTF server")
    }

    pub fn remove_remote_server(&mut self, server_id: &str) -> bool {
        let removed = self.remote.server_store.remove(server_id);
        if removed.is_none() {
            return false;
        }
        if let Some(server) = removed.as_ref() {
            delete_persisted_remote_server_token(server);
        }
        self.remote.remove_server_probe_status(server_id);
        self.remote.server_tokens.remove(server_id);
        self.remote.event_stream_receiver = None;
        self.remote.album_cache.invalidate_server(server_id);
        self.remote.clear_remote_album_page();
        self.remote.reset_remote_cache_updater();
        self.save_remote_server_store("remove SOTF server")
    }

    /// Cache a bearer token for a remote server (in-memory only).
    pub fn set_remote_server_token(
        &mut self,
        server_id: impl Into<String>,
        token: impl Into<String>,
    ) {
        let server_id = server_id.into();
        let token = token.into();
        let token = token.trim();
        if token.is_empty() {
            self.remote.server_tokens.remove(&server_id);
        } else {
            self.remote
                .server_tokens
                .insert(server_id, token.to_string());
        }
        self.remote.reset_remote_cache_updater();
    }

    /// Retrieve the cached bearer token for a remote server, if any.
    #[must_use]
    pub fn get_remote_server_token(&self, server_id: &str) -> Option<&str> {
        self.remote.server_tokens.get(server_id).map(String::as_str)
    }

    /// Remove the cached bearer token for a remote server.
    pub fn clear_remote_server_token(&mut self, server_id: &str) {
        if let Some(server) = self
            .remote
            .server_store
            .servers
            .iter()
            .find(|server| server.id == server_id)
        {
            delete_persisted_remote_server_token(server);
        }
        self.remote.server_tokens.remove(server_id);
    }

    /// Start consuming the live SSE event stream from the selected remote server.
    ///
    /// # Panics
    /// Panics if the remote worker thread cannot be spawned.
    pub fn start_remote_event_stream(&mut self) {
        let Some(server) = self.remote.server_store.selected_server().cloned() else {
            return;
        };
        let token = if let Some(token) = self.remote.server_tokens.get(&server.id) {
            token.clone()
        } else {
            log::warn!(
                "No bearer token cached for remote server {}; event stream not started",
                server.id
            );
            return;
        };
        let api_base_url = server.api_base_url.clone();

        let (tx, rx) = std::sync::mpsc::channel();
        self.remote.event_stream_receiver = Some(rx);

        std::thread::Builder::new()
            .name("sotf-remote-events".into())
            .spawn(move || {
                let rt = match tokio::runtime::Runtime::new() {
                    Ok(rt) => rt,
                    Err(err) => {
                        let _ =
                            tx.send(Err(format!("Failed to start event stream runtime: {err}")));
                        return;
                    }
                };
                rt.block_on(async {
                    let client = match sotf_audio_player::sotf_api_client::SotfApiClient::new(
                        &api_base_url,
                        &token,
                    ) {
                        Ok(client) => client,
                        Err(err) => {
                            let _ = tx.send(Err(format!("Event stream client error: {err}")));
                            return;
                        }
                    };
                    let mut stream = match client.events_stream().await {
                        Ok(stream) => stream,
                        Err(err) => {
                            let _ = tx.send(Err(format!("Event stream open error: {err}")));
                            return;
                        }
                    };
                    while let Some(result) = stream.recv().await {
                        let mapped = match result {
                            Ok(event) => Ok(event),
                            Err(err) => Err(format!("Event stream error: {err}")),
                        };
                        if tx.send(mapped).is_err() {
                            break;
                        }
                    }
                });
            })
            .expect("spawn SOTF remote event stream thread");
    }

    /// Poll the remote event stream for new server events and dispatch them into app state.
    pub fn update_remote_event_stream(&mut self) {
        let result = match self.remote.event_stream_receiver.as_ref() {
            Some(rx) => match rx.try_recv() {
                Ok(result) => result,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.remote.event_stream_receiver = None;
                    return;
                }
            },
            None => return,
        };

        match result {
            Ok(stream_event) => {
                log::debug!("[remote] SSE event received: {stream_event:?}");
                match stream_event {
                    sotf_audio_player::sotf_api_client::SotfApiStreamEvent::State(state) => {
                        log::debug!(
                            "[remote] State refresh: playback={} volume={} albums={}",
                            state.playback.state,
                            state.playback.volume,
                            state.library.albums
                        );
                        let stale_album_page = self.remote_visible_album_page_needs_refresh();
                        self.remote.current_state = Some(state);
                        if stale_album_page || self.remote_visible_album_page_needs_refresh() {
                            self.remote.refresh_requests.visible_album_page = true;
                        }
                    }
                    sotf_audio_player::sotf_api_client::SotfApiStreamEvent::Server(event) => {
                        match event {
                            sotf_audio_player::sotf_server_event::SotfServerEvent::PlaybackChanged => {
                                self.remote.refresh_requests.state = true;
                            }
                            sotf_audio_player::sotf_server_event::SotfServerEvent::QueueChanged {
                                playlist_version,
                            } => {
                                let current_version = self
                                    .remote
                                    .current_state
                                    .as_ref()
                                    .map(|state| state.playback.playlist_version);
                                if current_version != Some(playlist_version) {
                                    self.remote.refresh_requests.queue = true;
                                }
                            }
                            sotf_audio_player::sotf_server_event::SotfServerEvent::VolumeChanged {
                                volume,
                            } => {
                                if let Some(state) = self.remote.current_state.as_mut() {
                                    state.playback.volume = volume;
                                } else {
                                    self.remote.refresh_requests.state = true;
                                }
                            }
                            sotf_audio_player::sotf_server_event::SotfServerEvent::LibraryChanged { .. } => {
                                if let Some(server_id) =
                                    self.remote.server_store.selected_server_id.as_deref()
                                {
                                    self.remote.album_cache.invalidate_server(server_id);
                                } else {
                                    self.remote.album_cache.invalidate_all();
                                }
                                self.remote.clear_remote_album_page();
                                self.remote.refresh_requests.visible_album_page = true;
                            }
                            sotf_audio_player::sotf_server_event::SotfServerEvent::StreamMetadataChanged {
                                title,
                                artist,
                            } => {
                                log::info!(
                                    "[remote] Stream metadata changed: artist={artist:?} title={title:?}"
                                );
                            }
                            sotf_audio_player::sotf_server_event::SotfServerEvent::ScannerProgress {
                                done,
                                total,
                            } => {
                                log::info!("[remote] Scanner progress: {done}/{total}");
                            }
                            sotf_audio_player::sotf_server_event::SotfServerEvent::Error { message } => {
                                log::warn!("[remote] Server error: {message}");
                                self.ui_state.toast_message =
                                    Some(ToastMessage::warning(format!("Remote server: {message}")));
                            }
                        }
                    }
                }
            }
            Err(err) => {
                log::warn!("[remote] Event stream error: {err}");
                self.ui_state.toast_message =
                    Some(ToastMessage::warning(format!("Remote events: {err}")));
                self.remote.event_stream_receiver = None;
            }
        }
    }

    ///
    /// # Panics
    /// Panics if the remote worker thread cannot be spawned.
    pub fn start_remote_add_album_to_queue(
        &mut self,
        album_id: impl Into<String>,
        album_title: impl Into<String>,
        play_now: bool,
    ) -> bool {
        if self.remote.album_queue_command_receiver.is_some() {
            self.ui_state.toast_message = Some(ToastMessage::warning(
                "A remote queue command is already running.",
            ));
            return false;
        }

        let Some(server) = self.remote.server_store.selected_server().cloned() else {
            self.ui_state.toast_message =
                Some(ToastMessage::warning("Select a SOTF remote player first."));
            return false;
        };
        let Some(token) = self.remote.server_tokens.get(&server.id).cloned() else {
            self.ui_state.toast_message = Some(ToastMessage::warning(
                "SOTF API token required for this server.",
            ));
            return false;
        };

        let album_id = album_id.into();
        if album_id.trim().is_empty() {
            self.ui_state.toast_message = Some(ToastMessage::error("Remote album ID is missing."));
            return false;
        }
        let album_title = album_title.into();
        let server_id = server.id.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.remote.album_queue_command_receiver = Some(rx);

        std::thread::Builder::new()
            .name("sotf-remote-queue-album".into())
            .spawn(move || {
                let result = remote_add_album_to_queue_worker(
                    &server.api_base_url,
                    &token,
                    &album_id,
                    play_now,
                );
                let _ = tx.send(RemoteAlbumQueueCommandResult {
                    server_id,
                    album_title,
                    play_now,
                    result,
                });
            })
            .expect("spawn SOTF remote album queue worker");

        true
    }

    pub fn update_remote_album_queue_command(&mut self) {
        let Some(rx) = self.remote.album_queue_command_receiver.as_ref() else {
            return;
        };
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.remote.album_queue_command_receiver = None;
                self.ui_state.toast_message = Some(ToastMessage::error(
                    "Remote queue command worker disconnected.",
                ));
                return;
            }
        };
        self.remote.album_queue_command_receiver = None;

        if self.remote.server_store.selected_server_id.as_deref() != Some(result.server_id.as_str())
        {
            return;
        }

        match result.result {
            Ok(response) => {
                log::info!(
                    "[remote] Added album '{}' to server queue at index {:?} (playlist_version={:?})",
                    result.album_title,
                    response.index,
                    response.playlist_version
                );
                self.remote.refresh_requests.queue = true;
                if result.play_now {
                    self.remote.refresh_requests.state = true;
                }
                self.ui_state.toast_message = Some(ToastMessage::success(if result.play_now {
                    format!("Playing {} on remote server.", result.album_title)
                } else {
                    format!("Added {} to remote queue.", result.album_title)
                }));
            }
            Err(err) => {
                log::warn!(
                    "[remote] Failed to add album '{}' to server queue: {err}",
                    result.album_title
                );
                self.ui_state.toast_message =
                    Some(ToastMessage::error(format!("Remote queue: {err}")));
            }
        }
    }

    /// Poll and launch quiet remote cache refreshes requested by SSE events.
    ///
    /// This never emits user-visible toasts: it is a performance cache, and
    /// unstable network conditions simply disable it until the remote is reset.
    ///
    /// # Panics
    /// Panics if the remote worker thread cannot be spawned.
    pub fn update_remote_cache_refresh(&mut self) {
        if let Some(rx) = self.remote.cache_refresh_receiver.as_ref() {
            match rx.try_recv() {
                Ok(Ok(result)) => {
                    self.apply_remote_cache_refresh_result(result);
                    self.remote.record_remote_cache_refresh_success();
                }
                Ok(Err(err)) => {
                    log::warn!("[remote] Quiet cache refresh failed: {}", err.message);
                    self.remote.record_remote_cache_refresh_failure(err);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.remote
                        .record_remote_cache_refresh_failure(RemoteCacheRefreshError {
                            requests: RemoteRefreshRequests::default(),
                            message: "remote cache refresh worker disconnected".to_string(),
                        });
                }
            }
        }

        if self.remote.cache_updates_disabled
            || self.remote.cache_refresh_in_progress
            || self.remote.refresh_requests.is_empty()
        {
            return;
        }

        let Some(server) = self.remote.server_store.selected_server().cloned() else {
            return;
        };
        let Some(token) = self.remote.server_tokens.get(&server.id).cloned() else {
            return;
        };

        let requests = self.remote.refresh_requests;
        self.remote.refresh_requests = RemoteRefreshRequests::default();
        let page_request = requests.visible_album_page.then(|| {
            let query = self.library_state.search_query.trim().to_string();
            let (offset, limit) = self
                .remote
                .current_album_page
                .as_ref()
                .filter(|_| self.remote.current_album_page_query == query)
                .map_or((0, DEFAULT_REMOTE_ALBUM_PAGE_LIMIT), |page| {
                    (page.offset, page.limit.max(1))
                });
            (
                offset,
                limit.min(self.remote.album_cache.max_albums()),
                query,
            )
        });

        let (tx, rx) = std::sync::mpsc::channel();
        self.remote.cache_refresh_receiver = Some(rx);
        self.remote.cache_refresh_in_progress = true;
        self.remote.cache_refresh_requests_in_progress = requests;

        std::thread::Builder::new()
            .name("sotf-remote-cache".into())
            .spawn(move || {
                let result = refresh_remote_cache_worker(
                    server.id,
                    server.api_base_url,
                    token,
                    requests,
                    page_request,
                );
                let _ = tx.send(result);
            })
            .expect("spawn SOTF remote cache refresh thread");
    }

    pub fn remote_visible_album_page_needs_refresh(&self) -> bool {
        let Some(server_id) = self.remote.server_store.selected_server_id.as_deref() else {
            return false;
        };

        let query = self.library_state.search_query.trim();
        let Some(page) = self.remote.current_album_page.as_ref() else {
            return true;
        };

        if self.remote.current_album_page_server_id.as_deref() != Some(server_id) {
            return true;
        }

        if self.remote.current_album_page_query != query {
            return true;
        }

        if let Some(summary) = self
            .remote
            .current_state
            .as_ref()
            .map(|state| &state.library)
        {
            if summary.library_version != 0 && page.library_version != summary.library_version {
                return true;
            }
            if summary.albums > 0 && page.total == 0 {
                return true;
            }
        }

        false
    }

    pub(super) fn apply_remote_cache_refresh_result(&mut self, result: RemoteCacheRefreshResult) {
        let selected_server = self.remote.server_store.selected_server_id.as_deref();
        if selected_server != Some(result.server_id.as_str()) {
            return;
        }

        if let Some(state) = result.state {
            self.remote.current_state = Some(state);
        }
        if let Some(queue) = result.queue {
            self.remote.current_queue = Some(queue);
        }

        let artwork_version = result
            .album_page
            .as_ref()
            .map(|page| page.library_version)
            .or_else(|| {
                self.remote
                    .current_album_page
                    .as_ref()
                    .map(|page| page.library_version)
            });

        if let Some(page) = result.album_page {
            if self.library_state.search_query.trim() != result.album_query.as_deref().unwrap_or("")
            {
                self.remote.refresh_requests.visible_album_page = true;
                return;
            }
            self.reconcile_ios_remote_library_identity(&result.server_id, page.library_version);
            self.remote.apply_remote_album_page(
                result.server_id.clone(),
                page,
                result.album_query.unwrap_or_default(),
            );
        }

        if let Some(library_version) = artwork_version {
            for (album_id, bytes) in result.artwork {
                self.remote.album_cache.upsert_artwork(
                    &result.server_id,
                    library_version,
                    &album_id,
                    bytes,
                );
            }
        }
    }

    pub(super) fn save_remote_server_store(&mut self, action: &str) -> bool {
        match sotf_audio_player::config::save_remote_server_store(&self.remote.server_store) {
            Ok(()) => true,
            Err(err) => {
                self.ui_state.toast_message =
                    Some(ToastMessage::error(format!("Failed to {action}: {err}")));
                false
            }
        }
    }

    /// Load platform-persisted tokens for all saved remote servers.
    pub fn load_persisted_remote_server_tokens(&mut self) {
        let servers = self.remote.server_store.servers.clone();
        for server in servers {
            if let Some(token) = load_persisted_remote_server_token(&server) {
                self.remote.server_tokens.insert(server.id, token);
            }
        }
    }

    pub(super) fn load_persisted_remote_server_token(&mut self, server_id: &str) -> bool {
        if self
            .remote
            .server_tokens
            .get(server_id)
            .is_some_and(|token| !token.trim().is_empty())
        {
            return true;
        }

        let Some(server) = self
            .remote
            .server_store
            .servers
            .iter()
            .find(|server| server.id == server_id)
            .cloned()
        else {
            return false;
        };
        let Some(token) = load_persisted_remote_server_token(&server) else {
            return false;
        };
        self.remote.server_tokens.insert(server.id, token);
        true
    }

    pub(super) fn save_cached_remote_server_token(&self, server_id: &str) -> bool {
        let Some(server) = self
            .remote
            .server_store
            .servers
            .iter()
            .find(|server| server.id == server_id)
        else {
            return false;
        };
        let Some(token) = self.remote.server_tokens.get(server_id) else {
            return false;
        };
        save_persisted_remote_server_token(server, token)
    }

    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    pub(super) fn reconcile_ios_remote_library_identity(
        &mut self,
        server_id: &str,
        library_version: u64,
    ) {
        #[cfg(target_os = "ios")]
        {
            let identity = crate::config::RemoteLibraryIdentity {
                server_id: server_id.to_string(),
                library_version,
            };
            if self.remote.update_local_library_identity(identity.clone()) {
                match self.library_state.clear_library_content() {
                    Ok(removed) => {
                        log::info!(
                            "[remote] Cleared stale iOS local library for remote {}@{} ({} tracks removed)",
                            server_id,
                            library_version,
                            removed
                        );
                    }
                    Err(err) => {
                        log::warn!("[remote] Failed to clear stale iOS local library: {err}");
                    }
                }
                persist_remote_library_identity(identity);
            }
        }

        #[cfg(not(target_os = "ios"))]
        {
            let _ = (server_id, library_version);
        }
    }
}

#[cfg(not(any(target_os = "ios", target_os = "tvos")))]
fn decode_sotf_api_qr_image_file(path: &std::path::Path) -> Result<String, String> {
    let image = image::open(path)
        .map_err(|err| format!("Could not open QR image '{}': {err}", path.display()))?
        .to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(image);
    let grids = prepared.detect_grids();
    if grids.is_empty() {
        return Err("No QR code was found in the selected image.".to_string());
    }

    let mut last_error = None;
    for grid in grids {
        match grid.decode() {
            Ok((_metadata, payload)) => return Ok(payload),
            Err(err) => last_error = Some(err.to_string()),
        }
    }

    Err(last_error.map_or_else(
        || "Could not decode the QR code.".to_string(),
        |err| format!("Could not decode the QR code: {err}"),
    ))
}

fn probe_remote_server_public(api_base_url: &str) -> RemoteServerProbeStatus {
    let result = tokio::runtime::Runtime::new()
        .map_err(|err| format!("Failed to start probe runtime: {err}"))
        .and_then(|rt| {
            rt.block_on(async move {
                tokio::time::timeout(DEFAULT_REMOTE_PROBE_TIMEOUT, async move {
                    if api_base_url.get(..8).is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://")) {
                        match sotf_audio_player::sotf_api_client::probe_server_certificate(api_base_url).await.map_err(|err| err.to_string())? {
                            sotf_tls::TofuResult::Unknown { fingerprint } => return Ok(RemoteServerProbeStatus::AwaitingCertificateApproval(fingerprint)),
                            sotf_tls::TofuResult::Changed { .. } => return Err("Server certificate changed. Existing trust was retained; run `player-cli trust-server <HTTPS URL>` to review and replace the pin.".to_string()),
                            sotf_tls::TofuResult::Trusted => {}
                        }
                    }
                    let client = sotf_audio_player::sotf_api_client::SotfApiClient::new(
                        api_base_url,
                        "public-probe",
                    )
                    .map_err(|err| err.to_string())?;
                    let health = client.health().await.map_err(|err| err.to_string())?;
                    if !health.ok {
                        return Err("health endpoint reported not-ok".to_string());
                    }
                    let discovery = client.discovery().await.map_err(|err| err.to_string())?;
                    let capabilities =
                        client.capabilities().await.map_err(|err| err.to_string())?;
                    Ok(RemoteServerProbeStatus::Reachable {
                        friendly_name: discovery.friendly_name,
                        version: discovery.version,
                        auth_required: discovery.auth_required,
                        api_version: capabilities.api_version,
                        media_range: capabilities.features.media_range,
                        events: capabilities.features.events,
                    })
                })
                .await
                .map_err(|_error| {
                    format!(
                        "SOTF server test timed out after {} seconds",
                        DEFAULT_REMOTE_PROBE_TIMEOUT.as_secs()
                    )
                })?
            })
        });

    match result {
        Ok(status) => status,
        Err(err) => RemoteServerProbeStatus::Failed(err),
    }
}
