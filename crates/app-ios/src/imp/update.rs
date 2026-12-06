use super::cstring::cstring_or_unknown;
use super::misc::{sotf_ios_update_now_playing, sotf_ios_update_now_playing_position};
use std::time::Instant;

#[derive(Default)]
pub(super) struct NowPlayingPublisher {
    metadata: Option<(String, String, String, f64)>,
    transport: Option<(Instant, f64, bool)>,
}

impl NowPlayingPublisher {
    pub(super) fn sync(&mut self, app: &sotf_audio_player_gpui::app::App) {
        let item = app
            .playback
            .current_queue_index
            .and_then(|index| app.queue_state.get(index));
        let Some((item, track)) =
            item.and_then(|item| item.current_track().map(|track| (item, track)))
        else {
            if self.metadata.take().is_some() {
                // SAFETY: the Swift bridge clears the system media session synchronously.
                unsafe { super::misc::sotf_ios_clear_now_playing() };
                self.transport = None;
            }
            return;
        };
        let title = track.display_title().unwrap_or_default();
        let artist = track.artist.as_deref().unwrap_or_default();
        let album = item.album.title.as_str();
        let duration = app.playback.duration_secs;
        let position = app.playback.position_secs;
        let playing = app.playback.is_playing;
        let changed = self.metadata.as_ref().is_none_or(
            |(last_title, last_artist, last_album, last_duration)| {
                last_title != title
                    || last_artist != artist
                    || last_album != album
                    || *last_duration != duration
            },
        );
        if changed {
            update_now_playing_info(title, artist, album, duration, position, playing);
            self.metadata = Some((
                title.to_owned(),
                artist.to_owned(),
                album.to_owned(),
                duration,
            ));
        } else if let Some((when, last_position, was_playing)) = self.transport {
            // MediaPlayer advances its own clock between transport changes.
            let expected = last_position
                + if was_playing {
                    when.elapsed().as_secs_f64()
                } else {
                    0.0
                };
            if was_playing == playing && (position - expected).abs() < 0.75 {
                return;
            }
            update_now_playing_position(position, playing);
        }
        self.transport = Some((Instant::now(), position, playing));
    }
}

/// Update the lock screen Now Playing info with full track metadata.
pub fn update_now_playing_info(
    title: &str,
    artist: &str,
    album: &str,
    duration: f64,
    position: f64,
    is_playing: bool,
) {
    let c_title = cstring_or_unknown(title, "title");
    let c_artist = cstring_or_unknown(artist, "artist");
    let c_album = cstring_or_unknown(album, "album");

    // SAFETY: all three pointers come from `CString`s owned in this stack
    // frame and remain valid for the entire duration of the call. The Swift
    // implementation copies the strings synchronously, so we may drop them
    // when this scope ends.
    unsafe {
        sotf_ios_update_now_playing(
            c_title.as_ptr(),
            c_artist.as_ptr(),
            c_album.as_ptr(),
            duration,
            position,
            is_playing,
        );
    }
}

/// Update just the playback position (called periodically, no metadata change).
pub fn update_now_playing_position(position: f64, is_playing: bool) {
    // SAFETY: `sotf_ios_update_now_playing_position` takes only scalar
    // arguments — no pointer lifetime to uphold.
    unsafe {
        sotf_ios_update_now_playing_position(position, is_playing);
    }
}
