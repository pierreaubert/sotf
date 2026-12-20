use sotf_services::ServiceError;

/// Tidal API base URL.
pub(super) const API_BASE: &str = "https://api.tidal.com/v1";

/// Tidal auth base URL.
pub(super) const AUTH_BASE: &str = "https://auth.tidal.com/v1/oauth2";

/// Tidal client ID for device code flow.
/// In production this should be configurable, not hardcoded.
pub(super) const DEFAULT_CLIENT_ID: &str = "";

/// Maximum JSON response body size we are willing to parse (16 MiB).
/// Anything larger is treated as a network error to prevent a malicious or
/// misbehaving peer from exhausting memory.
pub(super) const MAX_JSON_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Maximum error response body bytes streamed before extracting allowlisted
/// OAuth/API error code fields.
pub(super) const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;

/// Stream a response body chunk-by-chunk up to `max_bytes`, failing before
/// buffering unbounded data when a chunked response lacks `Content-Length`.
pub(super) async fn read_bounded_bytes(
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
pub(super) async fn read_bounded_json<T: serde::de::DeserializeOwned>(
    resp: reqwest::Response,
) -> Result<T, ServiceError> {
    let body = read_bounded_bytes(resp, MAX_JSON_BODY_BYTES).await?;
    serde_json::from_slice(&body).map_err(|e| ServiceError::Other(e.to_string()))
}

/// Stream a bounded prefix of an error response and extract only allowlisted
/// OAuth/Tidal error code fields (never returning raw bodies or echoed request
/// parameters).
pub(super) async fn read_sanitized_error_summary(resp: reqwest::Response) -> Option<String> {
    let Ok(bytes) = read_bounded_bytes(resp, MAX_ERROR_BODY_BYTES).await else {
        return None;
    };
    let text = String::from_utf8_lossy(&bytes);
    sanitize_oauth_error_body(&text)
}

/// Extract allowlisted OAuth/Tidal error code fields from a JSON error body.
pub(super) fn sanitize_oauth_error_body(body: &str) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(body).ok()?;
    let error = parsed
        .get("error")
        .and_then(serde_json::Value::as_str)
        .filter(|code| is_safe_error_code(code));
    let sub_status = parsed
        .get("sub_status")
        .or_else(|| parsed.get("subStatus"))
        .and_then(serde_json::Value::as_u64);
    match (error, sub_status) {
        (Some(code), Some(sub)) => Some(format!("{code}, sub_status={sub}")),
        (Some(code), None) => Some(code.to_string()),
        (None, Some(sub)) => Some(format!("sub_status={sub}")),
        (None, None) => None,
    }
}

fn is_safe_error_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 64
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Validate a Tidal device-auth verification URL returned by `auth_base`.
///
/// Permits `https://*.tidal.com` / `https://tidal.com`, or an explicit match
/// against `auth_base`'s own host (for local mock test servers).
pub(super) fn validate_verification_url(url: &str, auth_base: &str) -> Result<(), ServiceError> {
    let parsed = reqwest::Url::parse(url).map_err(|e| {
        ServiceError::AuthError(format!("Tidal returned an invalid verification URL: {e}"))
    })?;
    let host = parsed
        .host_str()
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| {
            ServiceError::AuthError("Tidal verification URL is missing a host".to_string())
        })?;
    let auth_parsed = reqwest::Url::parse(auth_base).ok();
    let matches_auth_host = auth_parsed
        .as_ref()
        .and_then(|u| u.host_str())
        .is_some_and(|auth_host| auth_host.eq_ignore_ascii_case(&host));

    let is_tidal_https = parsed.scheme().eq_ignore_ascii_case("https")
        && (host == "tidal.com" || host.ends_with(".tidal.com"));
    let is_local_test_match = matches_auth_host
        && (parsed.scheme().eq_ignore_ascii_case("https")
            || (parsed.scheme().eq_ignore_ascii_case("http")
                && matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1" | "[::1]")));

    if is_tidal_https || is_local_test_match {
        Ok(())
    } else {
        Err(ServiceError::AuthError(
            "Tidal returned a verification URL outside tidal.com".to_string(),
        ))
    }
}

/// Validate a stream URL returned by Tidal against SSRF.
///
/// When `api_base` is a public origin (production), rejects any stream URL
/// targeting a loopback, private, or link-local host.
pub(super) fn validate_stream_url(url: &str, api_base: &str) -> Result<(), ServiceError> {
    let parsed = reqwest::Url::parse(url).map_err(|e| {
        ServiceError::NetworkError(format!("Tidal returned an invalid stream URL: {e}"))
    })?;
    let scheme = parsed.scheme();
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err(ServiceError::NetworkError(format!(
            "Tidal returned unsupported stream URL scheme: {scheme}"
        )));
    }
    let api_is_local =
        reqwest::Url::parse(api_base).is_ok_and(|u| is_private_or_local_url(&u));
    if !api_is_local && is_private_or_local_url(&parsed) {
        return Err(ServiceError::NetworkError(
            "Tidal returned a stream URL targeting a private or loopback host".to_string(),
        ));
    }
    Ok(())
}

fn is_private_or_local_url(url: &reqwest::Url) -> bool {
    let Some(raw_host) = url.host_str() else {
        return true;
    };
    let unbracketed = raw_host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(raw_host);
    if let Ok(ip) = unbracketed.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => {
                let [a, b, ..] = v4.octets();
                let is_cgnat = a == 100 && (b & 0b1100_0000) == 64;
                v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.is_broadcast()
                    || v4.is_multicast()
                    || is_cgnat
                    || a >= 240
            }
            std::net::IpAddr::V6(v6) => {
                if let Some(mapped) = v6.to_ipv4_mapped() {
                    let [a, b, ..] = mapped.octets();
                    let is_cgnat = a == 100 && (b & 0b1100_0000) == 64;
                    return mapped.is_loopback()
                        || mapped.is_private()
                        || mapped.is_link_local()
                        || mapped.is_unspecified()
                        || mapped.is_broadcast()
                        || mapped.is_multicast()
                        || is_cgnat
                        || a >= 240;
                }
                v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || v6.is_unique_local()
                    || v6.is_unicast_link_local()
            }
        };
    }
    let lower = raw_host.trim_end_matches('.').to_ascii_lowercase();
    lower == "localhost" || lower.ends_with(".localhost")
}
