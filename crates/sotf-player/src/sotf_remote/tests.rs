use super::misc::REMOTE_SERVER_STORE_VERSION;
use super::misc::REMOTE_TOKEN_STORE_VERSION;
use super::sotf_remote_auth_token::SotfRemoteAuthToken;
use super::sotf_remote_server::SotfRemoteServer;
use super::sotf_remote_server_store::SotfRemoteServerStore;
use super::sotf_remote_token_store::SotfRemoteTokenStore;
use crate::lan_discovery::DiscoveredSotfApiServer;
use std::collections::BTreeMap;

use std::net::Ipv4Addr;

fn discovered_server() -> DiscoveredSotfApiServer {
    DiscoveredSotfApiServer {
        instance_name: "Listening Room._sotf._tcp.local".to_string(),
        friendly_name: "Listening Room".to_string(),
        host_name: "listening-room.local".to_string(),
        address: Ipv4Addr::new(192, 168, 1, 23),
        port: 8732,
        protocol: "http".to_string(),
        api_path: "/api/v1".to_string(),
        auth: "bearer".to_string(),
        origin_url: "http://192.168.1.23:8732".to_string(),
        api_base_url: "http://192.168.1.23:8732/api/v1".to_string(),
        txt_records: BTreeMap::new(),
    }
}

#[test]
fn discovered_server_maps_to_non_secret_remote_record() {
    let server = SotfRemoteServer::from_discovered(&discovered_server()).unwrap();
    assert_eq!(server.friendly_name, "Listening Room");
    assert_eq!(server.address.as_deref(), Some("192.168.1.23"));
    assert_eq!(server.api_base_url, "http://192.168.1.23:8732/api/v1");
    assert_eq!(server.auth, "bearer");
    assert!(!format!("{server:?}").contains("secret"));
}

#[test]
fn manual_server_normalizes_base_url_and_fills_defaults() {
    let server = SotfRemoteServer::manual("  ", "http://host.local:8732/").unwrap();
    assert_eq!(server.friendly_name, "SOTF Player");
    assert_eq!(server.api_base_url, "http://host.local:8732/api/v1");
    assert_eq!(server.origin_url, "http://host.local:8732");
    assert_eq!(server.host_name.as_deref(), Some("host.local"));
    assert_eq!(server.port, 8732);
}

#[test]
fn server_store_upserts_selects_and_removes_records() {
    let mut store = SotfRemoteServerStore::default();
    assert_eq!(store.version, REMOTE_SERVER_STORE_VERSION);
    let mut first = SotfRemoteServer::from_discovered(&discovered_server()).unwrap();
    let id = first.id.clone();
    store.upsert(first.clone());
    assert!(store.select(&id));
    assert_eq!(
        store.selected_server().unwrap().friendly_name,
        "Listening Room"
    );

    first.friendly_name = "Updated Room".to_string();
    store.upsert(first);
    assert_eq!(store.servers.len(), 1);
    assert_eq!(
        store.selected_server().unwrap().friendly_name,
        "Updated Room"
    );

    let removed = store.remove(&id).unwrap();
    assert_eq!(removed.id, id);
    assert!(store.selected_server().is_none());
}

#[test]
fn server_store_serializes_without_token_material() {
    let mut store = SotfRemoteServerStore::default();
    store.upsert(SotfRemoteServer::from_discovered(&discovered_server()).unwrap());
    let json = serde_json::to_string(&store).unwrap();
    assert!(json.contains("Listening Room"));
    assert!(!json.contains("auth_token"));
    assert!(!json.contains("secret"));
}

#[test]
fn server_store_deserializes_missing_version_as_current() {
    let store: SotfRemoteServerStore = serde_json::from_str(r#"{"servers":[]}"#).unwrap();
    assert_eq!(store.version, REMOTE_SERVER_STORE_VERSION);
    assert!(store.servers.is_empty());
}

#[test]
fn server_store_round_trips_to_json_file_without_token_material() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("remote_servers.json");
    let mut store = SotfRemoteServerStore::default();
    let server = SotfRemoteServer::from_discovered(&discovered_server()).unwrap();
    let key = server.token_secret_key();
    store.selected_server_id = Some(server.id.clone());
    store.upsert(server);

    store.save_to_path(&path).unwrap();
    let json = std::fs::read_to_string(&path).unwrap();
    assert!(!json.contains("remote_servers.json"));
    assert!(json.contains("Listening Room"));
    assert!(!json.contains("very-secret-token"));
    assert!(!json.contains("auth_token"));
    assert!(!json.contains(&key));

    let loaded = SotfRemoteServerStore::load_from_path(&path).unwrap();
    assert_eq!(loaded, store);
    assert_eq!(
        loaded.selected_token_secret_key().as_deref(),
        Some(key.as_str())
    );
}

#[test]
fn token_store_round_trips_to_json_file_and_redacts_debug() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("remote_server_tokens.json");
    let mut store = SotfRemoteTokenStore::default();
    store.set("remote-key", " very-secret-token ");
    store.set("empty-token", " ");
    store.set("", "ignored");

    store.save_to_path(&path).unwrap();
    let json = std::fs::read_to_string(&path).unwrap();
    assert!(json.contains("remote-key"));
    assert!(json.contains("very-secret-token"));
    assert!(!json.contains("empty-token"));
    assert!(!json.contains("ignored"));

    let loaded = SotfRemoteTokenStore::load_from_path(&path).unwrap();
    assert_eq!(loaded.get("remote-key"), Some("very-secret-token"));
    assert_eq!(loaded.get("missing"), None);

    let debug = format!("{loaded:?}");
    assert!(debug.contains("<1 redacted>"));
    assert!(!debug.contains("very-secret-token"));
}

#[cfg(unix)]
#[test]
fn token_store_file_is_owner_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("remote_server_tokens.json");
    let mut store = SotfRemoteTokenStore::default();
    store.set("remote-key", "very-secret-token");

    store.save_to_path(&path).unwrap();

    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[cfg(unix)]
#[test]
fn failed_token_store_save_leaves_previous_file_intact() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("remote_server_tokens.json");
    let mut store = SotfRemoteTokenStore::default();
    store.set("remote-key", "original-token");
    store.save_to_path(&path).unwrap();
    let original = std::fs::read(&path).unwrap();

    // A read-only directory prevents creating the replacement temp file.
    // The previous file must survive the failed save byte-for-byte.
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
    let mut replacement = SotfRemoteTokenStore::default();
    replacement.set("remote-key", "replacement-token");
    let result = replacement.save_to_path(&path);
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();

    assert!(result.is_err(), "save into a read-only directory must fail");
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let loaded = SotfRemoteTokenStore::load_from_path(&path).unwrap();
    assert_eq!(loaded.get("remote-key"), Some("original-token"));
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(
        leftovers,
        [std::ffi::OsString::from("remote_server_tokens.json")]
    );
}

#[test]
fn token_store_deserializes_missing_version_as_current() {
    let store: SotfRemoteTokenStore =
        serde_json::from_str(r#"{"tokens":{"remote-key":"secret"}}"#).unwrap();
    assert_eq!(store.version, REMOTE_TOKEN_STORE_VERSION);
    assert_eq!(store.get("remote-key"), Some("secret"));
}

#[test]
fn auth_token_debug_is_redacted() {
    let token = SotfRemoteAuthToken::new("very-secret-token").unwrap();
    assert_eq!(token.as_str(), "very-secret-token");
    let debug = format!("{token:?}");
    assert!(debug.contains("<redacted:17>"));
    assert!(!debug.contains("very-secret-token"));
    assert!(SotfRemoteAuthToken::new("  ").is_err());
}

#[test]
fn connection_debug_redacts_client_token() {
    let server = SotfRemoteServer::from_discovered(&discovered_server()).unwrap();
    let token = SotfRemoteAuthToken::new("very-secret-token").unwrap();
    let connection = server.connect(&token).unwrap();
    let debug = format!("{connection:?}");
    assert!(debug.contains("SotfApiClient"));
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("very-secret-token"));
}

#[test]
fn pairing_url_uses_host_name_and_port() {
    let server = SotfRemoteServer::from_discovered(&discovered_server()).unwrap();
    let url = server.pairing_url("FP:00", "NONCE1");
    assert!(url.starts_with("sotf://pair?"));
    assert!(url.contains("host=listening-room.local"));
    assert!(url.contains("port=8732"));
    assert!(url.contains("fingerprint=FP:00"));
    assert!(url.contains("nonce=NONCE1"));
}

#[test]
fn pairing_url_falls_back_to_address() {
    let mut server = SotfRemoteServer::manual("Desk", "http://desk.local:8732").unwrap();
    server.host_name = None;
    server.address = Some("192.168.1.5".to_string());
    let url = server.pairing_url("FP:00", "NONCE1");
    assert!(url.contains("host=192.168.1.5"));
}

// =========================================================================
// Remote server/token store schema compatibility tests (QA-CORE-001)
// =========================================================================

#[test]
fn remote_server_store_ignores_unknown_fields() {
    let json = r#"{
        "version": 1,
        "selected_server_id": "server-1",
        "servers": [
            {
                "id": "server-1",
                "friendly_name": "Living Room",
                "api_base_url": "http://192.168.1.5:8732/api/v1",
                "origin_url": "http://192.168.1.5:8732",
                "host_name": "room.local",
                "address": "192.168.1.5",
                "port": 8732,
                "protocol": "http",
                "api_path": "/api/v1",
                "auth": "bearer",
                "future_field": "ignored"
            }
        ],
        "unknown_nested": {"x": 1}
    }"#;

    let store: SotfRemoteServerStore = serde_json::from_str(json).unwrap();
    assert_eq!(store.version, REMOTE_SERVER_STORE_VERSION);
    assert_eq!(store.servers.len(), 1);
    assert_eq!(store.servers[0].friendly_name, "Living Room");
}

#[test]
fn remote_server_store_missing_version_defaults() {
    let store: SotfRemoteServerStore = serde_json::from_str(r#"{"servers":[]}"#).unwrap();
    assert_eq!(store.version, REMOTE_SERVER_STORE_VERSION);
    assert!(store.servers.is_empty());
    assert_eq!(store.selected_server_id, None);
}

#[test]
fn remote_token_store_ignores_unknown_fields() {
    let json = r#"{
        "version": 1,
        "tokens": {"remote-key": "secret"},
        "future_field": "ignored"
    }"#;

    let store: SotfRemoteTokenStore = serde_json::from_str(json).unwrap();
    assert_eq!(store.version, REMOTE_TOKEN_STORE_VERSION);
    assert_eq!(store.get("remote-key"), Some("secret"));
}

#[test]
fn remote_server_store_serde_roundtrip() {
    let mut store = SotfRemoteServerStore::default();
    let server = SotfRemoteServer::manual("Desk", "http://desk.local:8732").unwrap();
    store.upsert(server);

    let json = serde_json::to_string(&store).unwrap();
    let decoded: SotfRemoteServerStore = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.version, store.version);
    assert_eq!(decoded.servers.len(), store.servers.len());
}

#[test]
fn remote_token_store_serde_roundtrip() {
    let mut store = SotfRemoteTokenStore::default();
    store.set("key", "token");

    let json = serde_json::to_string(&store).unwrap();
    let decoded: SotfRemoteTokenStore = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.get("key"), Some("token"));
}
