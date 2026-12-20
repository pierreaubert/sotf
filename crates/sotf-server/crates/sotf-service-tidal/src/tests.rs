use crate::misc::parse_release_year;
use crate::misc::tidal_cover_url;
use crate::misc::truncate_for_log;
use crate::tidal_service::TidalService;
use sotf_services::*;

#[test]
fn test_tidal_service_not_authenticated() {
    let service = TidalService::new();
    assert!(!service.is_authenticated());
}

#[test]
fn test_tidal_quality_mapping() {
    let mut service = TidalService::new();
    service.quality = AudioQuality::Lossless;
    assert_eq!(service.quality_to_tidal_quality(), "LOSSLESS");

    service.quality = AudioQuality::High;
    assert_eq!(service.quality_to_tidal_quality(), "HIGH");

    service.quality = AudioQuality::HiRes;
    assert_eq!(service.quality_to_tidal_quality(), "HI_RES_LOSSLESS");
}

#[test]
fn test_tidal_device_code_requires_client_id() {
    // Force an empty client id so the test is hermetic: `new()` would
    // otherwise honor TIDAL_CLIENT_ID from the environment and this test
    // would POST to the real auth server.
    let mut service = TidalService::new().with_client_id("");
    let result = service.authenticate(ServiceCredentials::DeviceCode);
    assert!(result.is_err());
    match result {
        Err(ServiceError::AuthError(msg)) => {
            assert!(msg.contains("client_id"));
        }
        _ => panic!("Expected AuthError"),
    }
}

#[test]
fn test_parse_release_year_well_formed() {
    assert_eq!(parse_release_year("1991-09-24"), Some(1991));
    assert_eq!(parse_release_year("2026"), Some(2026));
    assert_eq!(parse_release_year("2026-05"), Some(2026));
}

#[test]
fn test_parse_release_year_short_input_no_panic() {
    // Inputs shorter than 4 bytes must not panic — the original code
    // sliced [..4] and would have crashed here.
    assert_eq!(parse_release_year(""), None);
    assert_eq!(parse_release_year("1"), None);
    assert_eq!(parse_release_year("12"), None);
    assert_eq!(parse_release_year("199"), None);
}

#[test]
fn test_parse_release_year_non_ascii_no_panic() {
    // A 4-byte input that is not on a UTF-8 boundary at byte 4 would have
    // panicked under the original `d[..4]` slice.
    assert_eq!(parse_release_year("éé"), None);
    // Non-numeric prefix.
    assert_eq!(parse_release_year("abcd-01-01"), None);
    // Mixed prefix.
    assert_eq!(parse_release_year("19a1-01-01"), None);
}

#[test]
fn test_tidal_cover_url_valid() {
    let url = tidal_cover_url("ab12cd34-5678-90ef-1234-567890abcdef").unwrap();
    assert!(url.starts_with("https://resources.tidal.com/images/"));
    assert!(url.ends_with("/640x640.jpg"));
    // Dashes get turned into path separators.
    assert!(url.contains("/ab12cd34/5678/90ef/1234/567890abcdef/"));
}

#[test]
fn test_tidal_cover_url_rejects_path_traversal() {
    // Inputs containing characters outside of hex+dash are rejected so a
    // hostile or unexpected `cover` value cannot form a `../` sequence.
    assert_eq!(tidal_cover_url("../../etc/passwd"), None);
    assert_eq!(tidal_cover_url("ab12/cd34"), None);
    assert_eq!(tidal_cover_url("ab12?evil=1"), None);
    assert_eq!(tidal_cover_url(""), None);
}

#[test]
fn test_truncate_for_log() {
    assert_eq!(truncate_for_log("hello", 10), "hello");
    assert_eq!(truncate_for_log("hello world", 5), "hello…");
}

#[test]
fn test_tidal_service_debug_redacts_tokens() {
    let mut service = TidalService::new();
    service.access_token = Some("xyzzy-access-token-do-not-log".to_string());
    service.refresh_token = Some("qwerty-refresh-token".to_string());
    let dbg = format!("{service:?}");
    assert!(!dbg.contains("xyzzy-access-token-do-not-log"));
    assert!(!dbg.contains("qwerty-refresh-token"));
    // No prefix characters may be leaked.
    assert!(!dbg.contains("xyzz"), "prefix leaked: {dbg}");
    assert!(!dbg.contains("qwer"), "prefix leaked: {dbg}");
    assert!(dbg.contains("[REDACTED]"));
}

#[test]
fn test_malformed_tidal_session_json_is_rejected() {
    let result: Result<crate::types::TidalSession, _> =
        serde_json::from_str(r#"{"userId": "not-a-number"}"#);
    assert!(result.is_err());

    let result: Result<crate::types::TidalSession, _> =
        serde_json::from_str(r#"{"countryCode": "US"}"#);
    assert!(result.is_err());
}

#[test]
fn test_malformed_tidal_device_auth_json_is_rejected() {
    let result: Result<crate::types::TidalDeviceAuth, _> =
        serde_json::from_str(r#"{"expiresIn": "not-a-number"}"#);
    assert!(result.is_err());
}

#[test]
fn test_service_error_auth_does_not_echo_secret() {
    let token = "bearer-secret-token-12345";
    let err = ServiceError::AuthError(format!("token validation failed: {}", redact_secret(token)));
    let text = err.to_string();
    assert!(
        !text.contains(token),
        "ServiceError must not echo the raw secret, got: {text}"
    );
    assert!(
        !text.contains("bear"),
        "ServiceError must not leak token prefix, got: {text}"
    );
    assert!(
        text.contains("[REDACTED]"),
        "ServiceError should carry the redaction placeholder, got: {text}"
    );
}

#[test]
fn test_tidal_verification_and_stream_url_validation() {
    use crate::consts::{validate_stream_url, validate_verification_url};

    validate_verification_url(
        "https://link.tidal.com/ABCDE",
        "https://auth.tidal.com/v1/oauth2",
    )
    .unwrap();
    assert!(
        validate_verification_url(
            "https://evil.example/phish",
            "https://auth.tidal.com/v1/oauth2"
        )
        .is_err()
    );
    assert!(
        validate_verification_url(
            "http://link.tidal.com/ABCDE",
            "https://auth.tidal.com/v1/oauth2"
        )
        .is_err()
    );
    validate_verification_url(
        "http://127.0.0.1:9999/verify",
        "http://127.0.0.1:9999/v1/oauth2",
    )
    .unwrap();

    validate_stream_url(
        "https://audio.tidal.com/track.flac",
        "https://api.tidal.com/v1",
    )
    .unwrap();
    assert!(
        validate_stream_url("http://127.0.0.1:8080/internal", "https://api.tidal.com/v1").is_err()
    );
    assert!(
        validate_stream_url("http://169.254.169.254/latest", "https://api.tidal.com/v1").is_err()
    );
    assert!(validate_stream_url("file:///etc/passwd", "https://api.tidal.com/v1").is_err());
}

#[test]
fn test_tidal_refresh_and_device_poll_do_not_follow_redirects() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    let target_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let target_addr = target_listener.local_addr().unwrap();
    let followed = Arc::new(AtomicBool::new(false));
    let followed_clone = Arc::clone(&followed);
    std::thread::spawn(move || {
        let _ = target_listener.set_nonblocking(false);
        if let Ok((mut stream, _)) = target_listener.accept() {
            followed_clone.store(true, Ordering::SeqCst);
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
        }
    });

    let redirect_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let redirect_addr = redirect_listener.local_addr().unwrap();
    let location = format!("http://{target_addr}/capture");
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = redirect_listener.accept() {
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 307 Temporary Redirect\r\nLocation: {location}\r\nContent-Length: 0\r\n\r\n"
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let mut service = TidalService::new()
        .with_client_id("test-client")
        .with_auth_base(&format!("http://{redirect_addr}"));
    service.set_tokens("access".into(), Some("secret-refresh".into()));
    let err = service.authenticate_refresh().unwrap_err();
    assert!(
        err.to_string().contains("307"),
        "expected 307 error, got: {err}"
    );
    assert!(
        !followed.load(Ordering::SeqCst),
        "Tidal refresh POST must never follow 307 redirect"
    );
}

#[test]
fn current_thread_runtime_rejects_calls_before_state_changes() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let mut service = TidalService::new().with_api_base("http://127.0.0.1:1");
        service.set_tokens("original".into(), None);
        let error = service.search_tracks("query", 1).unwrap_err();
        assert!(error.to_string().contains("current-thread Tokio runtime"));
        let error = service
            .authenticate(ServiceCredentials::AccessToken("replacement".into()))
            .unwrap_err();
        assert!(error.to_string().contains("current-thread Tokio runtime"));
        assert_eq!(service.access_token(), Some("original"));
        let original_quality = service.quality;
        let error = service
            .start_stream("track", AudioQuality::Low)
            .unwrap_err();
        assert!(error.to_string().contains("current-thread Tokio runtime"));
        assert_eq!(service.quality, original_quality);
    });
}
