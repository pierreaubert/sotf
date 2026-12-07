use super::api_library_album_query::ApiLibraryAlbumQuery;
use super::consts::API_LIBRARY_MAX_LIMIT;
use super::misc::hex_prefix;
use super::misc::is_safe_media_id;
use super::misc::media_track_id;
use super::misc::normalize_certificate_fingerprint;
use super::misc::sanitize_pairing_client_name;
use super::mpd::mpd_song_json;
use super::mpd::mpd_state_name;
use super::mpd_player_adapter::MpdPlayerAdapter;
use super::server_state::ServerState;
use super::server_state::insert_live_trusted_client;
use super::types::ApiLibraryAlbumSort;
use super::types::ApiMediaSource;
use super::types::ApiRequest;
use crate::sotf_server_event::SotfServerEvent;
use crate::{PluginController, PluginGraph, PluginType};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sotf_mpd::PlayerAdapter;
use std::sync::Arc;

pub(super) fn api_media_source(state: &Arc<ServerState>, track_id: &str) -> Option<ApiMediaSource> {
    let library_version = state
        .library_version
        .load(std::sync::atomic::Ordering::Relaxed);
    let library = state.library.lock();
    state
        .media_source_index
        .lock()
        .lookup(&library, library_version, track_id)
}

#[allow(
    clippy::result_unit_err,
    reason = "internal range parser: unit error is intentionally opaque to callers"
)]
/// Api parse range header.
///
/// # Errors
/// Returns an error if the range header is malformed, unsupported, or outside the resource.
pub fn api_parse_range_header(
    range_header: Option<&str>,
    file_len: u64,
) -> Result<Option<(u64, u64)>, ()> {
    let Some(raw) = range_header else {
        return Ok(None);
    };
    let Some(spec) = raw.trim().strip_prefix("bytes=") else {
        return Err(());
    };
    if spec.contains(',') || file_len == 0 {
        return Err(());
    }
    let Some((start_raw, end_raw)) = spec.split_once('-') else {
        return Err(());
    };

    let (start, end) = if start_raw.is_empty() {
        let suffix_len = end_raw.parse::<u64>().map_err(|_error| ())?;
        if suffix_len == 0 {
            return Err(());
        }
        (file_len.saturating_sub(suffix_len), file_len - 1)
    } else {
        let start = start_raw.parse::<u64>().map_err(|_error| ())?;
        if start >= file_len {
            return Err(());
        }
        let end = if end_raw.is_empty() {
            file_len - 1
        } else {
            end_raw
                .parse::<u64>()
                .map_err(|_error| ())?
                .min(file_len - 1)
        };
        if end < start {
            return Err(());
        }
        (start, end)
    };

    Ok(Some((start, end)))
}

pub(super) fn api_capabilities_json() -> Value {
    json!({
        "api_version": 1,
        "features": {
            "playback_control": true,
            "queue_editing": true,
            "library_browse": true,
            "library_search": false,
            "media_range": true,
            "events": true,
            "outputs": true,
            "plugin_graph": true,
            "plugin_presets": true,
            "room_eq": false,
            "headphone_eq": false,
            "pairing": true,
        },
        "endpoints": {
            "health": "/api/v1/health",
            "discovery": "/api/v1/discovery",
            "capabilities": "/api/v1/capabilities",
            "state": "/api/v1/state",
            "events": "/api/v1/events",
            "queue": "/api/v1/queue",
            "library_albums": "/api/v1/library/albums",
            "media": "/api/v1/media/{track_id}",
            "outputs": "/api/v1/outputs",
            "plugin_graph": "/api/v1/plugin-graph",
            "plugin_presets": "/api/v1/plugin-presets",
        },
    })
}

pub(super) fn api_state_json(state: &Arc<ServerState>, adapter: &MpdPlayerAdapter) -> Value {
    let status = adapter.status();
    let current_song = adapter.current_song().map(|song| mpd_song_json(&song));
    let stream_metadata = {
        let player = state.player.lock();
        player.get_engine_state().stream_metadata
    };
    let (album_count, track_count) = {
        let mut library = state.library.lock();
        let album_count = library.album_count();
        let track_count = library.stats().total_tracks;
        (album_count, track_count)
    };
    let library_version = state
        .library_version
        .load(std::sync::atomic::Ordering::Relaxed);

    json!({
        "playback": {
            "state": mpd_state_name(status.state),
            "position_secs": status.elapsed,
            "duration_secs": status.duration,
            "volume": status.volume,
            "current_index": status.song,
            "playlist_length": status.playlist_length,
            "playlist_version": status.playlist_version,
            "audio": status.audio,
        },
        "current_song": current_song,
        "library": {
            "albums": album_count,
            "tracks": track_count,
            "library_version": library_version,
        },
        "stream_metadata": stream_metadata,
    })
}

pub(super) fn api_queue_json(adapter: &MpdPlayerAdapter) -> Value {
    let songs: Vec<_> = adapter
        .playlist_info(None)
        .iter()
        .map(mpd_song_json)
        .collect();
    json!({ "items": songs })
}

pub(super) fn api_outputs_json(state: &Arc<ServerState>) -> Value {
    let devices = sotf_audio::devices::get_audio_devices().unwrap_or_default();
    let engine_state = state.player.lock().get_engine_state();
    json!({
        "outputs": devices.get("output").cloned().unwrap_or_default(),
        "selected_output": engine_state.playback_output_device,
        "output_access": engine_state.output_access_status,
    })
}

pub(super) fn api_plugin_graph_json(state: &Arc<ServerState>) -> Value {
    let graph = PluginGraph::new();
    let engine_state = state.player.lock().get_engine_state();
    json!({
        "nodes": graph.nodes,
        "special_nodes": graph.special_nodes,
        "connections": graph.connections,
        "canvas": {
            "offset": graph.canvas_offset,
            "zoom": graph.canvas_zoom,
        },
        "engine": {
            "sample_rate": engine_state.sample_rate,
            "num_channels": engine_state.num_channels,
            "diagnostics": engine_state.plugin_build_diagnostics,
        },
        "read_only": true,
    })
}

pub(super) fn api_plugin_presets_json(path: &str) -> Result<Value, String> {
    if let Some(plugin_type) = api_query_param(path, "plugin_type") {
        let plugin_type = PluginType::from_name(&plugin_type)
            .ok_or_else(|| format!("unknown plugin type: {plugin_type}"))?;
        return Ok(json!({
            "plugin_type": plugin_type.wire_name(),
            "presets": PluginController::list_plugin_presets(&plugin_type),
        }));
    }

    let plugin_types: Vec<_> = PluginType::all()
        .into_iter()
        .map(|plugin_type| {
            json!({
                "plugin_type": plugin_type.wire_name(),
                "display_name": plugin_type.name(),
                "presets": PluginController::list_plugin_presets(&plugin_type),
            })
        })
        .collect();
    Ok(json!({ "plugin_types": plugin_types }))
}

pub(super) fn api_library_albums_json(
    state: &Arc<ServerState>,
    path: &str,
) -> Result<Value, String> {
    let query = api_parse_library_album_query(path)?;
    let library = state.library.lock();
    let mut albums: Vec<_> = library.albums.iter().collect();

    if let Some(search) = query.query.as_deref() {
        let search = search.to_ascii_lowercase();
        albums.retain(|album| {
            album.title.to_ascii_lowercase().contains(&search)
                || album.artist().to_ascii_lowercase().contains(&search)
                || album
                    .edition
                    .as_deref()
                    .is_some_and(|edition| edition.to_ascii_lowercase().contains(&search))
        });
    }

    match query.sort {
        ApiLibraryAlbumSort::ArtistTitle => albums.sort_by(|a, b| {
            a.artist()
                .to_ascii_lowercase()
                .cmp(&b.artist().to_ascii_lowercase())
                .then_with(|| {
                    a.title
                        .to_ascii_lowercase()
                        .cmp(&b.title.to_ascii_lowercase())
                })
        }),
        ApiLibraryAlbumSort::Title => {
            albums.sort_by_key(|album| album.title.to_ascii_lowercase());
        }
        ApiLibraryAlbumSort::Year => {
            albums.sort_by_key(|album| {
                (
                    album.year.unwrap_or(u32::MAX),
                    album.title.to_ascii_lowercase(),
                )
            });
        }
    }

    let total = albums.len();
    let page: Vec<_> = albums
        .into_iter()
        .skip(query.offset)
        .take(query.limit)
        .map(api_album_json)
        .collect();
    let library_version = state
        .library_version
        .load(std::sync::atomic::Ordering::Relaxed);

    Ok(json!({
        "albums": page,
        "total": total,
        "offset": query.offset,
        "limit": query.limit,
        "library_version": library_version,
    }))
}

pub(super) fn api_parse_library_album_query(path: &str) -> Result<ApiLibraryAlbumQuery, String> {
    let Some((_, raw_query)) = path.split_once('?') else {
        return Ok(ApiLibraryAlbumQuery::default());
    };

    let mut query = ApiLibraryAlbumQuery::default();
    for (key, value) in url::form_urlencoded::parse(raw_query.as_bytes()) {
        match key.as_ref() {
            "offset" => {
                query.offset = value
                    .parse::<usize>()
                    .map_err(|_error| "offset must be a non-negative integer".to_string())?;
            }
            "limit" => {
                let limit = value
                    .parse::<usize>()
                    .map_err(|_error| "limit must be a positive integer".to_string())?;
                if limit == 0 {
                    return Err("limit must be greater than zero".to_string());
                }
                query.limit = limit.min(API_LIBRARY_MAX_LIMIT);
            }
            "q" => {
                let value = value.trim();
                if !value.is_empty() {
                    query.query = Some(value.to_string());
                }
            }
            "sort" => {
                query.sort = match value.as_ref() {
                    "artist_title" | "artist" => ApiLibraryAlbumSort::ArtistTitle,
                    "title" => ApiLibraryAlbumSort::Title,
                    "year" => ApiLibraryAlbumSort::Year,
                    _ => return Err(format!("unsupported album sort: {value}")),
                };
            }
            _ => {}
        }
    }
    Ok(query)
}

pub(super) fn api_library_album_tracks_json(
    state: &Arc<ServerState>,
    route: &str,
) -> Result<Value, String> {
    let album_id = route
        .strip_prefix("/api/v1/library/albums/")
        .and_then(|tail| tail.strip_suffix("/tracks"))
        .ok_or_else(|| "invalid album tracks route".to_string())?;
    let library = state.library.lock();
    let album = library
        .albums
        .iter()
        .find(|album| api_album_id(album) == album_id)
        .ok_or_else(|| "album not found".to_string())?;
    let tracks: Vec<_> = album
        .tracks
        .iter()
        .enumerate()
        .map(|(index, track)| api_track_json(track, album, index))
        .collect();
    Ok(json!({ "album": api_album_json(album), "tracks": tracks }))
}

pub(super) fn api_library_album_artwork_response(
    state: &Arc<ServerState>,
    route: &str,
) -> Result<Vec<u8>, String> {
    let album_id = route
        .strip_prefix("/api/v1/library/albums/")
        .and_then(|tail| tail.strip_suffix("/artwork"))
        .ok_or_else(|| "invalid album artwork route".to_string())?;
    let library = state.library.lock();
    let album = library
        .albums
        .iter()
        .find(|album| api_album_id(album) == album_id)
        .ok_or_else(|| "album not found".to_string())?;
    let artwork = album
        .album_art_thumbnail
        .as_ref()
        .ok_or_else(|| "album artwork not found".to_string())?;
    let content_type = sniff_image_content_type(artwork);
    Ok(api_binary_response(200, content_type, artwork))
}

fn sniff_image_content_type(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "image/gif"
    } else {
        "application/octet-stream"
    }
}

pub(super) fn api_add_album_to_queue(
    state: &Arc<ServerState>,
    request: &ApiRequest,
) -> Result<Value, String> {
    let body = api_json_body(request)?;
    let album_id = body
        .get("album_id")
        .and_then(Value::as_str)
        .ok_or_else(|| "album_id is required".to_string())?;
    let play_now = body
        .get("play_now")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let album = {
        let library = state.library.lock();
        library
            .albums
            .iter()
            .find(|album| api_album_id(album) == album_id)
            .cloned()
            .ok_or_else(|| "album not found".to_string())?
    };

    let mut queue = state.queue.lock();
    let index = queue.add(album);
    let source = if play_now { queue.jump_to(index) } else { None };
    let version = state
        .playlist_version
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        + 1;
    drop(queue);

    if let Some(source) = source {
        let mut player = state.player.lock();
        player
            .load_and_play_source(source, vec![], 2, None)
            .map_err(|e| e.to_string())?;
        drop(player);
        state.broadcast(SotfServerEvent::PlaybackChanged);
    }

    state.broadcast(SotfServerEvent::QueueChanged {
        playlist_version: version,
    });

    Ok(json!({
        "ok": true,
        "command": "queue.add-album",
        "index": index,
        "playlist_version": version,
    }))
}

pub(super) fn api_clear_queue(state: &Arc<ServerState>) -> Result<Value, String> {
    let mut queue = state.queue.lock();
    queue.clear();
    let version = state
        .playlist_version
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        + 1;
    drop(queue);
    let mut player = state.player.lock();
    player.stop().map_err(|e| e.to_string())?;
    drop(player);
    state.broadcast(SotfServerEvent::PlaybackChanged);
    state.broadcast(SotfServerEvent::QueueChanged {
        playlist_version: version,
    });
    Ok(json!({
        "ok": true,
        "command": "queue.clear",
        "playlist_version": version,
    }))
}

pub(super) fn api_delete_queue_album(
    state: &Arc<ServerState>,
    request: &ApiRequest,
) -> Result<Value, String> {
    let index = api_body_index(request)?;
    let mut queue = state.queue.lock();
    if index >= queue.items.len() {
        return Err("queue index out of range".to_string());
    }
    let was_current = queue.remove(index);
    let replacement = if was_current {
        queue.current_track_source()
    } else {
        None
    };
    let is_empty = queue.items.is_empty();
    let version = state
        .playlist_version
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        + 1;
    drop(queue);

    if was_current {
        let mut player = state.player.lock();
        if let Some(source) = replacement {
            player
                .load_and_play_source(source, vec![], 2, None)
                .map_err(|e| e.to_string())?;
        } else if is_empty {
            player.stop().map_err(|e| e.to_string())?;
        }
        drop(player);
        state.broadcast(SotfServerEvent::PlaybackChanged);
    }

    state.broadcast(SotfServerEvent::QueueChanged {
        playlist_version: version,
    });

    Ok(json!({
        "ok": true,
        "command": "queue.delete",
        "index": index,
        "was_current": was_current,
        "playlist_version": version,
    }))
}

pub(super) fn api_jump_queue_album(
    state: &Arc<ServerState>,
    request: &ApiRequest,
) -> Result<Value, String> {
    let index = api_body_index(request)?;
    let mut queue = state.queue.lock();
    let source = queue
        .jump_to(index)
        .ok_or_else(|| "queue index out of range".to_string())?;
    drop(queue);
    let mut player = state.player.lock();
    player
        .load_and_play_source(source, vec![], 2, None)
        .map_err(|e| e.to_string())?;
    drop(player);
    state.broadcast(SotfServerEvent::PlaybackChanged);
    Ok(json!({
        "ok": true,
        "command": "queue.jump",
        "index": index,
    }))
}

pub(super) fn api_body_index(request: &ApiRequest) -> Result<usize, String> {
    let body = api_json_body(request)?;
    let index = body
        .get("index")
        .and_then(Value::as_u64)
        .ok_or_else(|| "index is required".to_string())?;
    usize::try_from(index).map_err(|_error| "index is too large".to_string())
}

pub(super) fn api_command_response(command: &str, result: Result<(), String>) -> Vec<u8> {
    match result {
        Ok(()) => api_json_response(200, json!({ "ok": true, "command": command })),
        Err(err) => api_error_response(400, &err),
    }
}

pub(super) fn api_json_body(request: &ApiRequest) -> Result<Value, String> {
    if request.body.is_empty() {
        return Err("JSON body is required".to_string());
    }
    serde_json::from_slice(&request.body).map_err(|e| format!("invalid JSON body: {e}"))
}

/// Handle a client completing the pairing ceremony.
/// Validates the nonce and adds the client's fingerprint to the trusted store.
pub(super) fn api_pairing_complete(
    state: &Arc<ServerState>,
    request: &ApiRequest,
) -> Result<Value, String> {
    if !state.pairing_window_valid() {
        return Err("pairing is not enabled or the pairing window has expired".to_string());
    }

    let body = api_json_body(request)?;
    let nonce = body
        .get("nonce")
        .and_then(Value::as_str)
        .ok_or_else(|| "nonce is required".to_string())?;
    let fingerprint = body
        .get("fingerprint")
        .and_then(Value::as_str)
        .ok_or_else(|| "fingerprint is required".to_string())?;
    let name = body.get("name").and_then(Value::as_str).map_or_else(
        || "Unnamed Device".to_string(),
        sanitize_pairing_client_name,
    );

    if !state.consume_pairing_nonce(nonce) {
        return Err("invalid nonce".to_string());
    }

    let fingerprint = normalize_certificate_fingerprint(fingerprint)?;

    state
        .trusted_clients
        .lock()
        .add(&fingerprint, &name)
        .map_err(|e| format!("failed to save trusted client: {e}"))?;
    insert_live_trusted_client(state, &fingerprint)?;

    log::info!("[pairing] Added a trusted client");
    Ok(json!({ "ok": true, "command": "pairing.complete" }))
}

pub(super) fn api_album_json(album: &crate::library::Album) -> Value {
    json!({
        "id": api_album_id(album),
        "title": &album.title,
        "artist": album.artist(),
        "year": album.year,
        "track_count": album.tracks.len(),
        "edition": &album.edition,
        "dynamic_range": album.dynamic_range,
        "is_favorite": album.is_favorite,
        "play_count": album.play_count,
    })
}

pub(super) fn api_track_json(
    track: &crate::library::Track,
    album: &crate::library::Album,
    index: usize,
) -> Value {
    json!({
        "id": api_track_id(track, album, index),
        "title": &track.title,
        "artist": &track.artist,
        "album": &album.title,
        "track": track.track_number,
        "duration_secs": track.duration_secs,
        "genre": &track.genre,
        "composer": &track.composer,
        "disc_number": track.disc_number,
        "conductor": &track.conductor,
        "performer": &track.performer,
        "ensemble": &track.ensemble,
        "channels": track.channels,
        "sample_rate": track.sample_rate,
        "bit_depth": track.bit_depth,
        "is_favorite": track.is_favorite,
        "play_count": track.play_count,
    })
}

pub(super) fn api_album_id(album: &crate::library::Album) -> String {
    if let Some(id) = album.id {
        return format!("id:{id}");
    }
    if let Some(uuid) = album.uuid.as_deref()
        && is_safe_media_id(uuid)
    {
        return format!("uuid:{uuid}");
    }
    let mut hasher = Sha256::new();
    hasher.update(album.title.as_bytes());
    hasher.update([0]);
    hasher.update(album.artist().as_bytes());
    hasher.update([0]);
    hasher.update(album.edition.as_deref().unwrap_or_default().as_bytes());
    hasher.update([0]);
    if let Some(first_path) = album
        .tracks
        .first()
        .map(|track| track.path.to_string_lossy())
    {
        hasher.update(first_path.as_bytes());
    }
    let digest = hasher.finalize();
    format!("hash:{}", hex_prefix(&digest, 24))
}

pub(super) fn api_track_id(
    track: &crate::library::Track,
    album: &crate::library::Album,
    index: usize,
) -> String {
    if let Some(uuid) = track.uuid.as_deref()
        && is_safe_media_id(uuid)
    {
        return format!("uuid:{uuid}");
    }
    media_track_id(track, album, index)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Response builders accept ownership of their one-shot JSON body "
)]
pub(super) fn api_json_response(status: u16, body: Value) -> Vec<u8> {
    let body = serde_json::to_vec(&body).unwrap_or_else(|_| b"{\"error\":\"json\"}".to_vec());
    let headers = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        api_status_text(status),
        body.len()
    );
    let mut response = headers.into_bytes();
    response.extend_from_slice(&body);
    response
}

pub(super) fn api_binary_response(status: u16, content_type: &str, body: &[u8]) -> Vec<u8> {
    let headers = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        api_status_text(status),
        content_type,
        body.len()
    );
    let mut response = headers.into_bytes();
    response.extend_from_slice(body);
    response
}

pub(super) fn api_error_response(status: u16, error: &str) -> Vec<u8> {
    api_json_response(status, json!({ "ok": false, "error": error }))
}

pub(super) fn api_response_status(response: &[u8]) -> Option<u16> {
    let header = std::str::from_utf8(response.get(..response.len().min(32))?).ok()?;
    let mut parts = header.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some(version), Some(status)) if version.starts_with("HTTP/") => status.parse().ok(),
        _ => None,
    }
}

pub(super) fn api_status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        416 => "Range Not Satisfiable",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Error",
    }
}

fn constant_time_secret_eq(provided: &str, expected: &str) -> bool {
    let provided_digest = Sha256::digest(provided.as_bytes());
    let expected_digest = Sha256::digest(expected.as_bytes());
    let mut diff = 0u8;
    for (a, b) in provided_digest.iter().zip(expected_digest.iter()) {
        diff |= a ^ b;
    }
    diff == 0 && provided.len() == expected.len()
}

pub(super) fn api_auth_valid(headers: &[(String, String)], auth_token: &str) -> bool {
    let Some(value) = api_header(headers, "authorization") else {
        return false;
    };
    let Some(token) = value.trim().strip_prefix("Bearer ") else {
        return false;
    };
    constant_time_secret_eq(token, auth_token)
}

pub(super) fn api_media_auth_valid(request: &ApiRequest, auth_token: &str) -> bool {
    api_auth_valid(&request.headers, auth_token)
        || api_query_param(&request.path, "token")
            .is_some_and(|token| constant_time_secret_eq(&token, auth_token))
}

pub(super) fn api_query_param(path: &str, name: &str) -> Option<String> {
    let (_, query) = path.split_once('?')?;
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

pub(super) fn api_header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(header, _)| header == name)
        .map(|(_, value)| value.as_str())
}

pub(super) fn api_content_length_from_headers(header_bytes: &[u8]) -> Result<usize, String> {
    let header_text = std::str::from_utf8(header_bytes)
        .map_err(|_error| "request headers are not valid UTF-8".to_string())?;
    let headers: Vec<_> = header_text
        .split("\r\n")
        .skip(1)
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_ascii_lowercase(), value.trim().to_string()))
        })
        .collect();
    api_content_length(&headers)
}

pub(super) fn api_content_length(headers: &[(String, String)]) -> Result<usize, String> {
    match api_header(headers, "content-length") {
        Some(value) => value
            .parse::<usize>()
            .map_err(|_error| "invalid Content-Length".to_string()),
        None => Ok(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_parse_range_header_no_header() {
        assert_eq!(api_parse_range_header(None, 100), Ok(None));
    }

    #[test]
    fn api_parse_range_header_full_range() {
        assert_eq!(
            api_parse_range_header(Some("bytes=0-99"), 100),
            Ok(Some((0, 99)))
        );
    }

    #[test]
    fn api_parse_range_header_open_ended() {
        assert_eq!(
            api_parse_range_header(Some("bytes=10-"), 100),
            Ok(Some((10, 99)))
        );
    }

    #[test]
    fn api_parse_range_header_suffix() {
        assert_eq!(
            api_parse_range_header(Some("bytes=-10"), 100),
            Ok(Some((90, 99)))
        );
    }

    #[test]
    fn api_parse_range_header_end_beyond_file() {
        assert_eq!(
            api_parse_range_header(Some("bytes=0-999"), 100),
            Ok(Some((0, 99)))
        );
    }

    #[test]
    fn api_parse_range_header_missing_bytes_prefix() {
        assert_eq!(api_parse_range_header(Some("0-99"), 100), Err(()));
    }

    #[test]
    fn api_parse_range_header_multiple_ranges() {
        assert_eq!(
            api_parse_range_header(Some("bytes=0-9,10-19"), 100),
            Err(())
        );
    }

    #[test]
    fn api_parse_range_header_start_at_or_beyond_length() {
        assert_eq!(api_parse_range_header(Some("bytes=100-"), 100), Err(()));
        assert_eq!(api_parse_range_header(Some("bytes=101-"), 100), Err(()));
    }

    #[test]
    fn api_parse_range_header_end_before_start() {
        assert_eq!(api_parse_range_header(Some("bytes=10-5"), 100), Err(()));
    }

    #[test]
    fn api_parse_range_header_zero_suffix() {
        assert_eq!(api_parse_range_header(Some("bytes=-0"), 100), Err(()));
    }

    #[test]
    fn api_parse_range_header_zero_file_length() {
        assert_eq!(api_parse_range_header(Some("bytes=0-"), 0), Err(()));
    }

    #[test]
    fn api_parse_range_header_invalid_numbers() {
        assert_eq!(api_parse_range_header(Some("bytes=abc-"), 100), Err(()));
        assert_eq!(api_parse_range_header(Some("bytes=0-xyz"), 100), Err(()));
        assert_eq!(api_parse_range_header(Some("bytes=-abc"), 100), Err(()));
    }

    mod property_tests {
        use super::super::api_parse_range_header;
        use proptest::prelude::*;

        proptest! {
            #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

            /// INVARIANT: a missing or non-bytes Range header always returns Ok(None) or Err(()).
            #[test]
            fn parse_range_header_rejects_invalid_prefix(
                header in prop::option::of("[^b][^=]*"),
                file_len in 0u64..1_000_000u64,
            ) {
                let result = api_parse_range_header(header.as_deref(), file_len);
                if header.as_deref().map(|h| h.trim().starts_with("bytes=")).unwrap_or(false) {
                    // Valid prefix branch is covered by other tests; do not assert here.
                } else {
                    prop_assert!(
                        result == Ok(None) || result == Err(()),
                        "non-bytes/missing header should be None or Err: got {:?}",
                        result
                    );
                }
            }

            /// INVARIANT: a single closed byte range is parsed consistently with
            /// the HTTP Range spec: both bounds are inclusive and clamped to the file.
            #[test]
            fn parse_range_header_single_closed_range(
                start in 0u64..1_000_000u64,
                end in 0u64..1_000_000u64,
                file_len in 1u64..1_000_000u64,
            ) {
                let header = format!("bytes={}-{}", start, end);
                let result = api_parse_range_header(Some(&header), file_len);
                if end < start {
                    prop_assert_eq!(result, Err(()));
                } else if start >= file_len {
                    prop_assert_eq!(result, Err(()));
                } else {
                    let expected_end = end.min(file_len - 1);
                    prop_assert_eq!(result, Ok(Some((start, expected_end))));
                }
            }

            /// INVARIANT: an open-ended byte range clamps the end to file_len - 1.
            #[test]
            fn parse_range_header_open_ended_range(
                start in 0u64..1_000_000u64,
                file_len in 1u64..1_000_000u64,
            ) {
                let header = format!("bytes={}-", start);
                let result = api_parse_range_header(Some(&header), file_len);
                if start >= file_len {
                    prop_assert_eq!(result, Err(()));
                } else {
                    prop_assert_eq!(result, Ok(Some((start, file_len - 1))));
                }
            }

            /// INVARIANT: a suffix range returns the last N bytes when N > 0.
            #[test]
            fn parse_range_header_suffix_range(
                suffix_len in 1u64..1_000_000u64,
                file_len in 1u64..1_000_000u64,
            ) {
                let header = format!("bytes=-{}", suffix_len);
                let result = api_parse_range_header(Some(&header), file_len);
                let start = file_len.saturating_sub(suffix_len);
                prop_assert_eq!(result, Ok(Some((start, file_len - 1))));
            }

            /// INVARIANT: multi-range and zero-suffix headers are rejected.
            #[test]
            fn parse_range_header_rejects_multi_range_and_zero_suffix(
                a in 0u64..100u64,
                b in 0u64..100u64,
                file_len in 1u64..1_000_000u64,
            ) {
                let multi = format!("bytes={}-{},{}-{}", a, b, b + 1, b + 2);
                prop_assert_eq!(api_parse_range_header(Some(&multi), file_len), Err(()));
                prop_assert_eq!(api_parse_range_header(Some("bytes=-0"), file_len), Err(()));
            }
        }
    }
}
