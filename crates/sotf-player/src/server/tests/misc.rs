use super::super::api::api_library_album_artwork_response;
use super::super::api::api_library_albums_json;
use super::super::consts::API_LIBRARY_MAX_LIMIT;
use super::super::handle::handle_sotf_api_request;
use super::super::misc::redact_api_path_secrets;
use super::super::run::run_sotf_api_server;
use super::super::server_state::ServerState;
use super::super::server_state::build_mpd_tls_acceptor;
use super::super::types::ApiRequest;
use super::super::validate::sotf_api_plaintext_guard;
use super::super::validate::validate_server_mode_config;
use super::super::validate::validate_sotf_api_token;
use crate::federation_config::{self, ServerConfig, SotfApiSettings};
use crate::library::MusicLibrary;
use crate::player::Player;
use crate::queue::Queue;
use parking_lot::Mutex;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::net::TcpListener;

pub(super) fn api_settings(token: Option<&str>) -> SotfApiSettings {
    SotfApiSettings {
        enabled: true,
        bind_address: "127.0.0.1".to_string(),
        port: 8732,
        friendly_name: "Test SOTF".to_string(),
        tls_enabled: false,
        auth_token: token.map(str::to_string),
    }
}

#[test]
fn sotf_api_requires_non_empty_token() {
    assert!(validate_sotf_api_token(&api_settings(None)).is_err());
    assert!(validate_sotf_api_token(&api_settings(Some("   "))).is_err());
    assert_eq!(
        validate_sotf_api_token(&api_settings(Some("secret"))).unwrap(),
        "secret"
    );
}

fn empty_trusted_client_store() -> (tempfile::TempDir, sotf_tls::TrustedClientStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = sotf_tls::TrustedClientStore::load(dir.path()).unwrap();
    (dir, store)
}

fn valid_fingerprint() -> String {
    (0..32).map(|_| "AA").collect::<Vec<_>>().join(":")
}

#[test]
fn mpd_rejects_unprotected_authentication() {
    let (_dir, trusted_clients) = empty_trusted_client_store();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;
    config.mpd.tls_enabled = false;
    config.mpd.auth_mode = federation_config::MpdAuthMode::Certificate;
    assert!(validate_server_mode_config(&config, &trusted_clients).is_err());

    config.mpd.auth_mode = federation_config::MpdAuthMode::Password;
    config.mpd.password = None;
    assert!(validate_server_mode_config(&config, &trusted_clients).is_err());
    config.mpd.password = Some("test-password".into());
    assert!(validate_server_mode_config(&config, &trusted_clients).is_ok());
}

static PLAINTEXT_LAN_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct PlaintextLanEnvGuard {
    key: &'static str,
    previous: Option<std::ffi::OsString>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

impl PlaintextLanEnvGuard {
    fn unset() -> Self {
        Self::with_value(None)
    }

    fn set(value: &'static str) -> Self {
        Self::with_value(Some(value))
    }

    fn with_value(value: Option<&str>) -> Self {
        let lock = PLAINTEXT_LAN_ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let key = super::super::validate::PLAINTEXT_LAN_OPT_IN_VAR;
        let previous = std::env::var_os(key);
        unsafe {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
        Self {
            key,
            previous,
            _lock: lock,
        }
    }
}

impl Drop for PlaintextLanEnvGuard {
    fn drop(&mut self) {
        unsafe {
            match &self.previous {
                Some(value) => std::env::set_var(self.key, value),
                None => std::env::remove_var(self.key),
            }
        }
    }
}

#[test]
fn server_mode_preflight_accepts_mpd_certificate_auth_without_trusted_clients() {
    let (_dir, trusted_clients) = empty_trusted_client_store();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;

    validate_server_mode_config(&config, &trusted_clients).unwrap();
}

#[test]
fn mpd_tls_acceptor_allows_empty_certificate_trust_for_pairing_bootstrap() {
    let dir = tempfile::tempdir().unwrap();
    let cert_store = sotf_tls::CertStore::load_or_generate(dir.path()).unwrap();
    let state = test_state();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;

    build_mpd_tls_acceptor(&config, &cert_store, &state).unwrap();
}

#[test]
fn server_mode_preflight_reports_invalid_configured_client_fingerprints() {
    let (_dir, trusted_clients) = empty_trusted_client_store();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;
    config.mpd.trusted_client_fingerprints = vec!["AA:BB:CC".to_string()];

    let err = validate_server_mode_config(&config, &trusted_clients)
        .expect_err("invalid configured fingerprint should be reported")
        .to_string();

    assert!(err.contains("invalid fingerprint"));
    assert!(err.contains("AA:BB:CC"));
    assert!(!err.contains("no trusted client fingerprints"));
}

#[test]
fn server_mode_preflight_accepts_mpd_certificate_auth_with_configured_fingerprint() {
    let (_dir, trusted_clients) = empty_trusted_client_store();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;
    config.mpd.trusted_client_fingerprints = vec![valid_fingerprint()];

    validate_server_mode_config(&config, &trusted_clients).unwrap();
}

#[test]
fn server_mode_preflight_accepts_mpd_certificate_auth_with_paired_client() {
    let (_dir, mut trusted_clients) = empty_trusted_client_store();
    trusted_clients
        .add(&valid_fingerprint(), "Test Client")
        .unwrap();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;

    validate_server_mode_config(&config, &trusted_clients).unwrap();
}

#[test]
fn server_mode_preflight_rejects_mpd_password_auth_without_password() {
    let (_dir, trusted_clients) = empty_trusted_client_store();
    let mut config = ServerConfig::default();
    config.mpd.enabled = true;
    config.mpd.auth_mode = federation_config::MpdAuthMode::Password;

    let err = validate_server_mode_config(&config, &trusted_clients)
        .expect_err("password auth without password should be rejected")
        .to_string();

    assert!(err.contains("no password is configured"));
}

#[test]
fn sotf_api_capabilities_are_public_and_media_aware() {
    let request = ApiRequest {
        method: "GET".to_string(),
        path: "/api/v1/capabilities".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
    };
    let state = Arc::new(ServerState {
        player: Mutex::new(Player::new()),
        library: Mutex::new(MusicLibrary::default()),
        media_source_index: Mutex::new(Default::default()),
        queue: Mutex::new(Queue::new()),
        playlist_version: std::sync::atomic::AtomicU32::new(1),
        library_version: std::sync::atomic::AtomicU64::new(1),
        events: crate::sotf_server_event::new_event_broadcaster(64),
        library_scan_active: std::sync::atomic::AtomicBool::new(false),
        pairing_mode: std::sync::atomic::AtomicBool::new(false),
        pairing_nonce: parking_lot::Mutex::new(String::new()),
        pairing_enabled_at: parking_lot::Mutex::new(None),
        trusted_clients: parking_lot::Mutex::new(
            sotf_tls::TrustedClientStore::load(std::env::temp_dir().as_path()).unwrap(),
        ),
        trusted_client_fingerprints: Arc::new(std::sync::Mutex::new(HashSet::new())),
        server_fingerprint: "AA:BB:CC".to_string(),
    });
    let response =
        handle_sotf_api_request(request, &state, &api_settings(Some("secret")), "secret");
    let response = String::from_utf8(response).unwrap();
    assert!(response.starts_with("HTTP/1.1 200 OK"));
    assert!(response.contains("\"media_range\":true"));
    assert!(response.contains("\"events\":true"));
    assert!(response.contains("\"pairing\":true"));
    assert!(response.contains("\"library_search\":false"));
}

pub(super) fn test_state() -> Arc<ServerState> {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let pid = std::process::id();
    let tmp = std::env::temp_dir().join(format!("sotf_test_tls_{pid}_{n}"));
    std::fs::create_dir_all(&tmp).ok();
    Arc::new(ServerState {
            player: Mutex::new(Player::new()),
            library: Mutex::new(MusicLibrary::default()),
            media_source_index: Mutex::new(Default::default()),
            queue: Mutex::new(Queue::new()),
            playlist_version: std::sync::atomic::AtomicU32::new(1),
            library_version: std::sync::atomic::AtomicU64::new(1),
            events: crate::sotf_server_event::new_event_broadcaster(64),
            library_scan_active: std::sync::atomic::AtomicBool::new(false),
            pairing_mode: std::sync::atomic::AtomicBool::new(false),
            pairing_nonce: parking_lot::Mutex::new(String::new()),
            pairing_enabled_at: parking_lot::Mutex::new(None),
            trusted_clients: parking_lot::Mutex::new(
                sotf_tls::TrustedClientStore::load(&tmp).unwrap()
            ),
            trusted_client_fingerprints: Arc::new(std::sync::Mutex::new(HashSet::new())),
            server_fingerprint: "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99".to_string(),
        })
}

pub(super) async fn try_spawn_test_api_server(
    state: Arc<ServerState>,
) -> std::io::Result<(
    std::net::SocketAddr,
    tokio::sync::watch::Sender<bool>,
    tokio::task::JoinHandle<Result<(), String>>,
)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let handle = tokio::spawn(run_sotf_api_server(
        api_settings(Some("secret")),
        state,
        listener,
        None,
        shutdown_rx,
    ));
    Ok((addr, shutdown_tx, handle))
}

pub(super) async fn stop_test_api_server(
    shutdown_tx: tokio::sync::watch::Sender<bool>,
    handle: tokio::task::JoinHandle<Result<(), String>>,
) {
    let _ = shutdown_tx.send(true);
    tokio::time::timeout(std::time::Duration::from_secs(2), handle)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}

pub(super) fn album(title: &str, artist: &str, year: u32) -> crate::library::Album {
    crate::library::Album {
        title: title.to_string(),
        year: Some(year),
        tracks: vec![crate::library::Track {
            title: Some(format!("{title} track")),
            artist: Some(artist.to_string()),
            album_artist: Some(artist.to_string()),
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn album_list_body(state: &Arc<ServerState>, path: &str) -> Value {
    api_library_albums_json(state, path).unwrap()
}

#[test]
fn api_library_albums_pages_empty_library() {
    let state = test_state();
    let body = album_list_body(&state, "/api/v1/library/albums?offset=0&limit=10");
    assert_eq!(body["albums"].as_array().unwrap().len(), 0);
    assert_eq!(body["total"], 0);
    assert_eq!(body["offset"], 0);
    assert_eq!(body["limit"], 10);
    assert_eq!(body["library_version"], 1);
}

#[test]
fn api_library_albums_pages_small_library() {
    let state = test_state();
    state.library.lock().albums = vec![
        album("Zebra", "Beta", 2020),
        album("Alpha", "Alpha", 2010),
        album("Moon", "Alpha", 2005),
    ];

    let body = album_list_body(&state, "/api/v1/library/albums?offset=1&limit=1");
    let albums = body["albums"].as_array().unwrap();
    assert_eq!(body["total"], 3);
    assert_eq!(albums.len(), 1);
    assert_eq!(albums[0]["title"], "Moon");
}

#[test]
fn api_library_albums_pages_large_library_and_clamps_limit() {
    let state = test_state();
    state.library.lock().albums = (0..300)
        .map(|i| album(&format!("Album {i:03}"), "Artist", 2000 + (i % 20)))
        .collect();

    let body = album_list_body(&state, "/api/v1/library/albums?offset=250&limit=999");
    assert_eq!(body["total"], 300);
    assert_eq!(body["offset"], 250);
    assert_eq!(body["limit"], API_LIBRARY_MAX_LIMIT);
    assert_eq!(body["albums"].as_array().unwrap().len(), 50);
}

#[test]
fn api_library_albums_query_filters_and_sorts() {
    let state = test_state();
    state.library.lock().albums = vec![
        album("Late", "Beta", 2020),
        album("Early", "Beta", 1990),
        album("Other", "Alpha", 2015),
    ];

    let body = album_list_body(&state, "/api/v1/library/albums?q=beta&sort=year&limit=10");
    let albums = body["albums"].as_array().unwrap();
    assert_eq!(body["total"], 2);
    assert_eq!(albums[0]["title"], "Early");
    assert_eq!(albums[1]["title"], "Late");
}

#[test]
fn api_library_album_artwork_returns_png_bytes() {
    let state = test_state();
    let mut album = album("Art", "Artist", 2024);
    album.id = Some(42);
    album.album_art_thumbnail = Some(vec![137, 80, 78, 71]);
    state.library.lock().albums = vec![album];

    let response =
        api_library_album_artwork_response(&state, "/api/v1/library/albums/id:42/artwork").unwrap();
    let response = String::from_utf8_lossy(&response);
    assert!(response.starts_with("HTTP/1.1 200 OK"));
    assert!(response.contains("Content-Type: image/png"));
}

#[test]
fn pairing_status_is_public_and_reflects_mode() {
    let state = test_state();

    // Pairing disabled
    let req = ApiRequest {
        method: "GET".to_string(),
        path: "/api/v1/pairing/status".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 200 OK"));
    assert!(resp_str.contains("\"pairing_enabled\":false"));
    assert!(resp_str.contains("\"server_fingerprint\""));

    // Enable pairing
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "ABC123".to_string();
    *state.pairing_enabled_at.lock() = Some(std::time::Instant::now());

    let req = ApiRequest {
        method: "GET".to_string(),
        path: "/api/v1/pairing/status".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 200 OK"));
    assert!(resp_str.contains("\"pairing_enabled\":true"));
    assert!(resp_str.contains("\"nonce\":null"));
}

#[test]
fn pairing_status_expires_lapsed_window() {
    let state = test_state();
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "ABC123".to_string();
    *state.pairing_enabled_at.lock() =
        Some(std::time::Instant::now() - super::super::consts::PAIRING_MAX_LIFETIME);

    let req = ApiRequest {
        method: "GET".to_string(),
        path: "/api/v1/pairing/status".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 200 OK"));
    assert!(resp_str.contains("\"pairing_enabled\":false"));
    assert!(
        !state
            .pairing_mode
            .load(std::sync::atomic::Ordering::Relaxed)
    );
    assert!(state.pairing_nonce.lock().is_empty());
}

#[test]
fn pairing_complete_requires_enabled_mode() {
    let state = test_state();

    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/complete".to_string(),
        headers: Vec::new(),
        body: br#"{"nonce":"abc","fingerprint":"AA:BB:CC","name":"Test"}"#.to_vec(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 400"));
    assert!(resp_str.contains("pairing is not enabled"));
}

#[test]
fn pairing_complete_validates_nonce() {
    let state = test_state();
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "GOOD01".to_string();
    *state.pairing_enabled_at.lock() = Some(std::time::Instant::now());

    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/complete".to_string(),
        headers: Vec::new(),
        body: br#"{"nonce":"BAD001","fingerprint":"AA:BB:CC","name":"Test"}"#.to_vec(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 400"));
    assert!(resp_str.contains("invalid nonce"));
}

#[test]
fn pairing_complete_rejects_malformed_fingerprint() {
    let state = test_state();
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "PAIR01".to_string();
    *state.pairing_enabled_at.lock() = Some(std::time::Instant::now());

    let body = r#"{"nonce":"PAIR01","fingerprint":"ZZ:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99","name":"Bad"}"#;
    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/complete".to_string(),
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 400"));
    assert!(resp_str.contains("invalid fingerprint format"));
}

#[test]
fn pairing_complete_adds_trusted_client() {
    let state = test_state();
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "PAIR01".to_string();
    *state.pairing_enabled_at.lock() = Some(std::time::Instant::now());

    let valid_fp = "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99";
    let body = format!(
        "{{\"nonce\":\"PAIR01\",\"fingerprint\":\"{}\",\"name\":\"iPhone\"}}",
        valid_fp
    );
    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/complete".to_string(),
        headers: Vec::new(),
        body: body.into_bytes(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 200 OK"));
    assert!(resp_str.contains("\"command\":\"pairing.complete\""));

    assert!(state.trusted_clients.lock().contains(valid_fp));
    assert!(
        state
            .trusted_client_fingerprints
            .lock()
            .unwrap()
            .contains(valid_fp)
    );
    assert!(
        !state
            .pairing_mode
            .load(std::sync::atomic::Ordering::Relaxed)
    );
    assert!(state.pairing_nonce.lock().is_empty());
}

#[test]
fn pairing_admin_requires_auth() {
    let state = test_state();

    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/enable".to_string(),
        headers: Vec::new(),
        body: Vec::new(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "wrong");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 401"));
}

#[test]
fn pairing_complete_rejects_expired_window() {
    let state = test_state();
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "PAIR01".to_string();
    // Simulate an old pairing window by back-dating the start timestamp.
    *state.pairing_enabled_at.lock() =
        Some(std::time::Instant::now() - super::super::consts::PAIRING_MAX_LIFETIME);

    let valid_fp = "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99";
    let body =
        format!("{{\"nonce\":\"PAIR01\",\"fingerprint\":\"{valid_fp}\",\"name\":\"iPhone\"}}");
    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/complete".to_string(),
        headers: Vec::new(),
        body: body.into_bytes(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 400"));
    assert!(resp_str.contains("pairing window has expired"));
    assert!(!state.trusted_clients.lock().contains(valid_fp));
}

#[test]
fn pairing_complete_rejects_missing_start_timestamp() {
    let state = test_state();
    state
        .pairing_mode
        .store(true, std::sync::atomic::Ordering::Relaxed);
    *state.pairing_nonce.lock() = "PAIR01".to_string();
    // Leave pairing_enabled_at as None to simulate a corrupted/window-less state.

    let valid_fp = "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99";
    let body =
        format!("{{\"nonce\":\"PAIR01\",\"fingerprint\":\"{valid_fp}\",\"name\":\"iPhone\"}}");
    let req = ApiRequest {
        method: "POST".to_string(),
        path: "/api/v1/pairing/complete".to_string(),
        headers: Vec::new(),
        body: body.into_bytes(),
    };
    let resp = handle_sotf_api_request(req, &state, &api_settings(Some("secret")), "secret");
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 400"));
    assert!(!state.trusted_clients.lock().contains(valid_fp));
}

#[test]
fn plaintext_guard_allows_loopback_and_blocks_lan_without_opt_in() {
    let _env = PlaintextLanEnvGuard::unset();
    let loopback = SotfApiSettings {
        enabled: true,
        bind_address: "127.0.0.1".to_string(),
        port: 8732,
        friendly_name: "SOTF".to_string(),
        tls_enabled: false,
        auth_token: Some("secret".to_string()),
    };
    assert!(sotf_api_plaintext_guard(&loopback).is_ok());

    let lan = SotfApiSettings {
        bind_address: "0.0.0.0".to_string(),
        ..loopback.clone()
    };
    assert!(sotf_api_plaintext_guard(&lan).is_err());

    let specific_lan = SotfApiSettings {
        bind_address: "192.168.1.42".to_string(),
        ..loopback.clone()
    };
    assert!(sotf_api_plaintext_guard(&specific_lan).is_err());
}

#[test]
fn plaintext_guard_allows_lan_with_environment_opt_in() {
    let _env = PlaintextLanEnvGuard::set("1");
    let settings = SotfApiSettings {
        enabled: true,
        bind_address: "0.0.0.0".to_string(),
        port: 8732,
        friendly_name: "SOTF".to_string(),
        tls_enabled: false,
        auth_token: Some("secret".to_string()),
    };
    assert!(sotf_api_plaintext_guard(&settings).is_ok());
}

#[test]
fn sotf_api_log_redacts_pairing_secrets() {
    let redacted = redact_api_path_secrets(
        "/api/v1/pair?nonce=PAIR01&fingerprint=AA:BB:CC&code=abc123&pin=9999&foo=bar",
    );
    assert_eq!(
        redacted,
        "/api/v1/pair?nonce=%3Credacted%3E&fingerprint=%3Credacted%3E&code=%3Credacted%3E&pin=%3Credacted%3E&foo=bar"
    );
    assert!(!redacted.contains("PAIR01"));
    assert!(!redacted.contains("AA:BB:CC"));
    assert!(!redacted.contains("abc123"));
    assert!(!redacted.contains("9999"));
}
