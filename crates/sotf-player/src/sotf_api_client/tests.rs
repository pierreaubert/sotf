use super::SotfApiClient;
use super::sotf_api_client_error::validate_api_path_segment;
use super::types::SotfApiAlbumList;
use super::types::SotfApiAlbumTracks;
use super::types::SotfApiCapabilities;
use super::types::SotfApiErrorResponse;
use super::types::SotfApiPairingStatus;
use super::types::SotfApiQueueEditResponse;
use super::types::SotfApiState;
use super::types::SotfApiStreamEvent;
use super::types::SotfApiTrustedClientList;
use super::types::parse_sse_frame;
use crate::lan_discovery::DiscoveredSotfApiServer;
use crate::sotf_server_event::SotfServerEvent;

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

#[test]
fn invalid_explicit_tls_pin_cannot_replace_an_existing_pin_or_apply_to_http() {
    let dir = tempfile::tempdir().unwrap();
    let (cert, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let fingerprint = sotf_tls::fingerprint(&cert);
    let mut store = sotf_tls::TofuStore::load(dir.path()).unwrap();
    store
        .accept("localhost:443", &fingerprint, "existing")
        .unwrap();
    for invalid in ["", "AA:BB", "not-a-fingerprint"] {
        assert!(
            super::sotf_api_tls_options("https://localhost", Some(dir.path()), Some(invalid))
                .is_err()
        );
        let reloaded = sotf_tls::TofuStore::load(dir.path()).unwrap();
        assert!(matches!(
            reloaded.check("localhost:443", &fingerprint),
            sotf_tls::TofuResult::Trusted
        ));
    }
    assert!(
        super::sotf_api_tls_options("http://localhost", Some(dir.path()), Some(&fingerprint))
            .is_err()
    );
    let compact = fingerprint.replace(':', "").to_ascii_lowercase();
    assert!(super::canonical_certificate_fingerprint(&compact).is_ok_and(|v| v == fingerprint));
}

#[test]
fn client_normalizes_base_url() {
    let client = SotfApiClient::new("http://192.168.1.10:8732/", "secret").unwrap();
    assert_eq!(client.base_url(), "http://192.168.1.10:8732/api/v1");
    assert_eq!(
        client.endpoint_url("/state"),
        "http://192.168.1.10:8732/api/v1/state"
    );

    let client = SotfApiClient::new("http://host:8732/api/v1/", "secret").unwrap();
    assert_eq!(client.base_url(), "http://host:8732/api/v1");
}

#[test]
fn client_rejects_invalid_config() {
    assert!(SotfApiClient::new("ftp://host", "secret").is_err());
    assert!(SotfApiClient::new("http://host:8732", " ").is_err());
    assert!(validate_api_path_segment("id:42").is_ok());
    assert!(validate_api_path_segment("hash:abc-123_def").is_ok());
    assert!(validate_api_path_segment("../music").is_err());
    assert!(validate_api_path_segment("id/42").is_err());
}

#[test]
fn client_debug_redacts_token() {
    let client = SotfApiClient::new("http://host:8732", "very-secret-token").unwrap();
    let debug = format!("{client:?}");
    assert!(debug.contains("SotfApiClient"));
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("very-secret-token"));
}

#[test]
fn client_can_be_created_from_discovered_server() {
    let server = DiscoveredSotfApiServer {
        instance_name: "Kitchen._sotf._tcp.local".to_string(),
        friendly_name: "Kitchen".to_string(),
        host_name: "Kitchen.local".to_string(),
        address: Ipv4Addr::new(192, 168, 1, 42),
        port: 8732,
        protocol: "http".to_string(),
        api_path: "/api/v1".to_string(),
        auth: "bearer".to_string(),
        origin_url: "http://192.168.1.42:8732".to_string(),
        api_base_url: "http://192.168.1.42:8732/api/v1".to_string(),
        txt_records: BTreeMap::new(),
    };
    let client = SotfApiClient::from_discovered(&server, "secret").unwrap();
    assert_eq!(client.base_url(), "http://192.168.1.42:8732/api/v1");
}

#[test]
fn parses_state_response_shape() {
    let state: SotfApiState = serde_json::from_str(
        r#"{
              "playback": {
                "state": "play",
                "position_secs": 12.5,
                "duration_secs": 240.0,
                "volume": 42,
                "current_index": 0,
                "playlist_length": 1,
                "playlist_version": 7,
                "audio": "44100:16:2"
              },
              "current_song": {
                "file": "/music/a.flac",
                "title": "A",
                "artist": "Artist",
                "album": "Album",
                "track": 1,
                "date": null,
                "genre": null,
                "duration_secs": 240.0,
                "pos": 0,
                "id": 0
              },
              "library": { "albums": 10, "tracks": 100 }
            }"#,
    )
    .unwrap();
    assert_eq!(state.playback.state, "play");
    assert_eq!(state.playback.volume, 42);
    assert_eq!(state.current_song.unwrap().title.as_deref(), Some("A"));
    assert_eq!(state.library.albums, 10);
}

#[test]
fn parses_capabilities_response_shape() {
    let capabilities: SotfApiCapabilities = serde_json::from_str(
        r#"{
              "api_version": 1,
              "features": {
                "playback_control": true,
                "queue_editing": true,
                "library_browse": true,
                "library_search": false,
                "media_range": true,
                "events": true,
                "outputs": false,
                "plugin_presets": false,
                "room_eq": false,
                "headphone_eq": false,
                "pairing": false
              },
              "endpoints": {
                "health": "/api/v1/health",
                "discovery": "/api/v1/discovery",
                "capabilities": "/api/v1/capabilities",
                "state": "/api/v1/state",
                "events": "/api/v1/events",
                "queue": "/api/v1/queue",
                "library_albums": "/api/v1/library/albums",
                "media": "/api/v1/media/{track_id}"
              }
            }"#,
    )
    .unwrap();
    assert!(capabilities.features.media_range);
    assert!(capabilities.features.events);
    assert!(!capabilities.features.pairing);
    assert_eq!(capabilities.endpoints.media, "/api/v1/media/{track_id}");
}

#[test]
fn builds_media_and_event_urls() {
    let client = SotfApiClient::new("http://host:8732", "secret").unwrap();
    assert_eq!(
        client.media_url("track-abc_123").unwrap(),
        "http://host:8732/api/v1/media/track-abc_123"
    );
    assert_eq!(
        client.authenticated_media_url("track-abc_123").unwrap(),
        "http://host:8732/api/v1/media/track-abc_123?token=secret"
    );
    assert_eq!(client.events_url(), "http://host:8732/api/v1/events");
    assert!(client.media_url("../secret").is_err());
}

#[test]
fn parses_error_response_shape() {
    let error: SotfApiErrorResponse =
        serde_json::from_str(r#"{ "ok": false, "error": "missing token" }"#).unwrap();
    assert_eq!(error.error.as_deref(), Some("missing token"));
}

#[test]
fn parses_library_album_response_shapes() {
    let albums: SotfApiAlbumList = serde_json::from_str(
        r#"{
              "albums": [
                {
                  "id": "id:42",
                  "title": "Quartets",
                  "artist": "Example Ensemble",
                  "year": 2024,
                  "track_count": 2,
                  "edition": "Blu-ray",
                  "dynamic_range": 14.5,
                  "is_favorite": true,
                  "play_count": 3
                }
              ]
            }"#,
    )
    .unwrap();
    assert_eq!(albums.albums[0].id, "id:42");
    assert_eq!(albums.albums[0].track_count, 2);

    let tracks: SotfApiAlbumTracks = serde_json::from_str(
        r#"{
              "album": {
                "id": "id:42",
                "title": "Quartets",
                "artist": "Example Ensemble",
                "year": 2024,
                "track_count": 1,
                "edition": null,
                "dynamic_range": null,
                "is_favorite": false,
                "play_count": 0
              },
              "tracks": [
                {
                  "id": "uuid:abc",
                  "title": "I. Allegro",
                  "artist": "Example Ensemble",
                  "album": "Quartets",
                  "track": 1,
                  "duration_secs": 615,
                  "genre": "Classical",
                  "composer": "Composer",
                  "disc_number": 1,
                  "conductor": null,
                  "performer": null,
                  "ensemble": "Example Ensemble",
                  "channels": 2,
                  "sample_rate": 96000,
                  "bit_depth": 24,
                  "is_favorite": false,
                  "play_count": 1
                }
              ]
            }"#,
    )
    .unwrap();
    assert_eq!(tracks.album.title, "Quartets");
    assert_eq!(tracks.tracks[0].duration_secs, Some(615));
    assert_eq!(tracks.tracks[0].sample_rate, Some(96000));
}

#[test]
fn parses_queue_edit_response_shape() {
    let response: SotfApiQueueEditResponse = serde_json::from_str(
        r#"{
              "ok": true,
              "command": "queue.delete",
              "index": 1,
              "was_current": false,
              "playlist_version": 8
            }"#,
    )
    .unwrap();
    assert_eq!(response.index, Some(1));
    assert_eq!(response.was_current, Some(false));
    assert_eq!(response.playlist_version, Some(8));
}

#[test]
fn parse_sse_frame_extracts_event_and_data() {
    let frame = "event: volume_changed\ndata: {\"event\":\"volume_changed\",\"volume\":42}";
    let event = parse_sse_frame(frame).expect("should parse");
    assert_eq!(
        event,
        SotfApiStreamEvent::Server(SotfServerEvent::VolumeChanged { volume: 42 })
    );
}

#[test]
fn parse_sse_frame_surfaces_state_snapshot() {
    let frame = r#"event: state
data: {"playback":{"state":"play","position_secs":1.0,"duration_secs":2.0,"volume":42,"current_index":0,"playlist_length":1,"playlist_version":7,"audio":null},"current_song":null,"library":{"albums":10,"tracks":100}}"#;
    let event = parse_sse_frame(frame).expect("should parse");
    let SotfApiStreamEvent::State(state) = event else {
        panic!("expected state frame");
    };
    assert_eq!(state.playback.volume, 42);
    assert_eq!(state.library.tracks, 100);
}

#[test]
fn parse_sse_frame_ignores_ping() {
    let frame = "event: ping\ndata: {}";
    assert!(parse_sse_frame(frame).is_none());
}

#[test]
fn parse_sse_frame_returns_none_for_missing_data() {
    let frame = "event: playback_changed";
    assert!(parse_sse_frame(frame).is_none());
}

#[test]
fn parses_pairing_status_response() {
    let status: SotfApiPairingStatus = serde_json::from_str(
        r#"{
                "pairing_enabled": true,
                "nonce": null,
                "server_fingerprint": "AA:BB:CC"
            }"#,
    )
    .unwrap();
    assert!(status.pairing_enabled);
    assert_eq!(status.nonce, None);
    assert_eq!(status.server_fingerprint, "AA:BB:CC");
}

#[test]
fn parses_pairing_status_when_disabled() {
    let status: SotfApiPairingStatus = serde_json::from_str(
        r#"{
                "pairing_enabled": false,
                "nonce": null,
                "server_fingerprint": "DD:EE:FF"
            }"#,
    )
    .unwrap();
    assert!(!status.pairing_enabled);
    assert_eq!(status.nonce, None);
}

#[test]
fn parses_trusted_client_list() {
    let list: SotfApiTrustedClientList = serde_json::from_str(
        r#"{
                "clients": [
                    {
                        "fingerprint": "AA:BB",
                        "name": "iPhone",
                        "paired_at": "2026-05-30"
                    }
                ]
            }"#,
    )
    .unwrap();
    assert_eq!(list.clients.len(), 1);
    assert_eq!(list.clients[0].name, "iPhone");
}
