use sotf_services::ServiceError;

/// Spotify Web API base URL.
pub(crate) const SPOTIFY_API_BASE: &str = "https://api.spotify.com/v1";

/// Spotify OAuth authorize endpoint.
pub(crate) const SPOTIFY_AUTH_URL: &str = "https://accounts.spotify.com/authorize";

/// Spotify OAuth token endpoint.
pub(crate) const SPOTIFY_TOKEN_URL: &str = "https://accounts.spotify.com/api/token";

/// OAuth client ID registered for librespot, with the loopback redirect
/// below. Same convention as the `librespot-oauth` example: custom
/// deployments can register their own client ID, but the loopback redirect
/// must match exactly what is registered.
pub(crate) const SPOTIFY_CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";

/// Loopback redirect URI registered against `SPOTIFY_CLIENT_ID`. Spotify
/// requires an exact match, so the port is fixed rather than ephemeral.
pub(crate) const SPOTIFY_REDIRECT_URI: &str = "http://127.0.0.1:8898/login";

/// Scopes requested during OAuth login: `streaming` is required for the
/// librespot session, the read scopes back the Web API library/search calls.
pub(crate) const SPOTIFY_SCOPES: [&str; 5] = [
    "streaming",
    "user-read-private",
    "user-read-email",
    "user-library-read",
    "playlist-read-private",
];

/// How long `login_with_oauth` waits for the browser callback before giving up.
pub(crate) const OAUTH_CALLBACK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// Maximum JSON response body size we are willing to parse (16 MiB).
/// Anything larger is treated as a network error to prevent a malicious or
/// misbehaving peer from exhausting memory.
pub(crate) const MAX_JSON_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Maximum error response body bytes streamed before extracting allowlisted
/// OAuth/API error fields.
pub(crate) const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;

/// Stream a response body chunk-by-chunk up to `max_bytes`, failing before
/// buffering unbounded data when a chunked response lacks `Content-Length`.
pub(crate) async fn read_bounded_bytes(
    mut resp: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, ServiceError> {
    if let Some(len) = resp.content_length()
        && len > max_bytes as u64
    {
        return Err(ServiceError::NetworkError(format!(
            "Response body too large: {len} bytes (max {max_bytes})"
        )));
    }

    let mut body = Vec::new();
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| ServiceError::NetworkError(e.to_string()))?
    {
        if body.len().saturating_add(chunk.len()) > max_bytes {
            return Err(ServiceError::NetworkError(format!(
                "Response body exceeded {max_bytes} bytes"
            )));
        }
        body.extend_from_slice(&chunk);
    }

    Ok(body)
}

/// Read a response body and decode it as JSON, refusing to buffer or parse
/// anything larger than `MAX_JSON_BODY_BYTES`.
pub(crate) async fn read_bounded_json<T: serde::de::DeserializeOwned>(
    resp: reqwest::Response,
) -> Result<T, ServiceError> {
    let body = read_bounded_bytes(resp, MAX_JSON_BODY_BYTES).await?;
    serde_json::from_slice(&body).map_err(|e| ServiceError::Other(e.to_string()))
}

/// Stream a bounded prefix of an error response and extract only allowlisted
/// OAuth/API error code fields. Raw response bodies are never returned so an
/// error response that echoes credentials or request parameters cannot leak
/// secrets into logs or UI messages.
pub(crate) async fn read_sanitized_error_summary(resp: reqwest::Response) -> Option<String> {
    let Ok(bytes) = read_bounded_bytes(resp, MAX_ERROR_BODY_BYTES).await else {
        return None;
    };
    let text = String::from_utf8_lossy(&bytes);
    sanitize_oauth_error_body(&text)
}

/// Extract allowlisted OAuth/Spotify error code fields from a JSON error body.
pub(crate) fn sanitize_oauth_error_body(body: &str) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(body).ok()?;
    if let Some(code) = parsed.get("error").and_then(serde_json::Value::as_str)
        && is_safe_error_code(code)
    {
        return Some(code.to_string());
    }
    if let Some(err_obj) = parsed.get("error").and_then(serde_json::Value::as_object) {
        if let Some(reason) = err_obj.get("reason").and_then(serde_json::Value::as_str)
            && is_safe_error_code(reason)
        {
            return Some(reason.to_string());
        }
        if let Some(status) = err_obj.get("status").and_then(serde_json::Value::as_u64) {
            return Some(format!("status={status}"));
        }
    }
    None
}

fn is_safe_error_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 64
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
}
