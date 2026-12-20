/// Parse the leading four ASCII digits of an ISO-8601 release date into a
/// year. Returns `None` for malformed input (too short, non-ASCII, or not
/// numeric) instead of panicking — the previous `d[..4]` slice would crash
/// on any input shorter than 4 bytes or on a non-UTF-8-boundary 4th byte.
pub(super) fn parse_release_year(date: &str) -> Option<u32> {
    let prefix = date.get(..4)?;
    if !prefix.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    prefix.parse().ok()
}

/// Build a Tidal CDN cover-art URL from a cover ID. The cover ID is expected
/// to be a UUID-like string of hex chars and dashes; the dashes are replaced
/// with `/` to form the CDN path segments. Invalid characters short-circuit
/// to `None` so a malicious payload cannot inject path traversal sequences
/// or query strings into the URL.
pub(super) fn tidal_cover_url(cover: &str) -> Option<String> {
    if cover.is_empty() || !cover.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return None;
    }
    Some(format!(
        "https://resources.tidal.com/images/{}/640x640.jpg",
        cover.replace('-', "/")
    ))
}

/// Truncate a string for safe inclusion in log/error messages, replacing the
/// trailing portion with `…` when it would otherwise exceed `max` bytes.
#[cfg(test)]
pub(super) fn truncate_for_log(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}
