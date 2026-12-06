use super::browse::browse_with_counts_blocking;
use super::browse_source::BrowseSource;
use super::browse_source::{paginate, paginate_browse};
use super::extract::extract_content_directory_control_url;
use super::misc::mime_to_format_hint;
use super::parse::http_get;
use super::parse::parse_didl_containers;
use super::parse::parse_didl_items;
use super::types::BrowsePage;
use crate::provider::{ProviderAlbum, ProviderError, ProviderTrack};
use sotf_audio::decoder::AudioSource;

/// Blocking implementation of `fetch_all_albums_internal`.
pub(super) fn fetch_all_albums_blocking(
    location_url: &str,
) -> Result<Vec<ProviderAlbum>, ProviderError> {
    let (_host, base_url, body) = http_get(location_url)?;
    let control_url = extract_content_directory_control_url(&body).ok_or_else(|| {
        ProviderError::Other("ContentDirectory service not found in device description".to_string())
    })?;
    let control_url = if control_url.starts_with("http") {
        control_url
    } else {
        format!("{}{}", base_url, control_url.trim_start_matches('/'))
    };

    let mut source = HttpBrowseSource {
        control_url: control_url.clone(),
        object_id: "0".to_string(),
        update_id: None,
    };
    let containers = paginate_browse(&mut source, 100)?;

    let mut all_albums = Vec::new();
    for (container_id, container_title) in &containers {
        let mut update_id = None;
        let tracks = paginate(
            100,
            |start, count| {
                let (didl, returned, total, page_update_id) =
                    browse_with_counts_blocking(&control_url, container_id, start, count)?;
                check_update_id(&mut update_id, page_update_id)?;
                let items = parse_didl_items(&didl);
                validate_parsed_count(&didl, returned, items.len())?;
                if !parse_didl_containers(&didl).is_empty() {
                    return Err(ProviderError::Other(
                        "DLNA nested containers are not supported".into(),
                    ));
                }
                Ok((items, returned, total))
            },
            |track| track.id.clone(),
        )?;

        if tracks.is_empty() {
            continue;
        }

        let artist = tracks
            .iter()
            .find_map(|t| t.artist.clone())
            .unwrap_or_default();

        let provider_tracks: Vec<ProviderTrack> = tracks
            .into_iter()
            .map(|t| {
                let format_hint = mime_to_format_hint(&t.mime_type);
                ProviderTrack {
                    external_id: t.id.clone(),
                    title: t.title,
                    artist: t.artist.clone(),
                    album_artist: t.artist,
                    track_number: t.track_number,
                    disc_number: None,
                    duration_secs: t.duration_secs,
                    genre: t.genre,
                    composer: None,
                    channels: t.channels,
                    sample_rate: t.sample_rate,
                    bit_depth: t.bit_depth,
                    audio_source: AudioSource::Url {
                        url: t.resource_url,
                        format_hint,
                        seekable: true,
                    },
                }
            })
            .collect();

        all_albums.push(ProviderAlbum {
            external_id: container_id.clone(),
            title: container_title.clone(),
            artist,
            year: None,
            album_art_url: None,
            tracks: provider_tracks,
        });
    }
    Ok(all_albums)
}

/// HTTP-backed `BrowseSource` that hits a live `ContentDirectory`.
pub(super) struct HttpBrowseSource {
    pub(super) control_url: String,
    pub(super) object_id: String,
    pub(super) update_id: Option<String>,
}

impl BrowseSource for HttpBrowseSource {
    fn browse_page(&mut self, start: u32, count: u32) -> Result<BrowsePage, ProviderError> {
        let (didl, number_returned, total_matches, update_id) =
            browse_with_counts_blocking(&self.control_url, &self.object_id, start, count)?;
        check_update_id(&mut self.update_id, update_id)?;
        let containers = parse_didl_containers(&didl);
        let items = parse_didl_items(&didl);
        validate_parsed_count(&didl, number_returned, items.len())?;
        if !items.is_empty() {
            return Err(ProviderError::Other(
                "DLNA root tracks are not supported".into(),
            ));
        }
        Ok(BrowsePage {
            containers,
            number_returned,
            total_matches,
        })
    }
}

fn validate_parsed_count(
    didl: &str,
    returned: Option<u32>,
    item_count: usize,
) -> Result<(), ProviderError> {
    let container_count = parse_didl_containers(didl).len();
    if returned != u32::try_from(container_count + item_count).ok() {
        return Err(ProviderError::Other(
            "DLNA Browse contained unparseable entries".into(),
        ));
    }
    Ok(())
}

pub(super) fn check_update_id(
    expected: &mut Option<String>,
    actual: Option<String>,
) -> Result<(), ProviderError> {
    if let Some(actual) = actual {
        if expected.as_ref().is_some_and(|id| id != &actual) {
            return Err(ProviderError::Other(
                "DLNA Browse UpdateID changed during pagination".into(),
            ));
        }
        *expected = Some(actual);
    }
    Ok(())
}
