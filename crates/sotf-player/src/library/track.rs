use super::types::TrackWaveform;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Track {
    pub path: PathBuf,
    /// Explicit audio source override. When set, this is used instead of `path`.
    /// `None` means the source is `AudioSource::File(path)`.
    pub source: Option<sotf_audio::decoder::AudioSource>,
    pub title: Option<String>,
    pub artist: Option<String>, // Track artist (may differ from album artist for compilations)
    pub track_number: Option<u32>,
    pub duration_secs: Option<u64>,
    pub channels: Option<u32>,
    pub sample_rate: Option<u32>, // Sample rate in Hz (e.g., 44100, 48000, 96000)
    pub bit_depth: Option<u32>,   // Bits per sample (e.g., 16, 24, 32)
    pub replay_gain: Option<f64>, // Track gain in dB
    pub replay_peak: Option<f64>, // Track peak (0.0 - 1.0)
    pub album_gain: Option<f64>,  // Album gain in dB
    pub album_peak: Option<f64>,  // Album peak (0.0 - 1.0)
    pub waveform: Option<TrackWaveform>, // 128 amplitude samples (0-255)
    // Extended metadata fields (from audio file tags)
    pub genre: Option<String>,
    pub composer: Option<String>,
    pub disc_number: Option<u32>,
    pub conductor: Option<String>,
    pub performer: Option<String>,
    pub isrc: Option<String>,
    pub album_artist: Option<String>,
    pub ensemble: Option<String>,
    pub edition: Option<String>,
    pub is_favorite: bool,
    pub play_count: usize,
    /// Stable UUID v5 for cross-instance identity (P2P sync, federation).
    pub uuid: Option<String>,
}

impl Track {
    /// The tagged title, or the filename stem for an untagged recording.
    #[must_use]
    pub fn display_title(&self) -> Option<&str> {
        self.title
            .as_deref()
            .filter(|title| !title.trim().is_empty())
            .or_else(|| self.path.file_stem()?.to_str())
    }

    pub(super) fn from_metadata(path: PathBuf, metadata: super::types::TrackMetadata) -> Self {
        Self {
            path,
            title: metadata.title,
            artist: metadata.artist,
            track_number: metadata.track_number,
            duration_secs: metadata.duration_secs,
            channels: metadata.channels,
            sample_rate: metadata.sample_rate,
            bit_depth: metadata.bit_depth,
            genre: metadata.genre,
            composer: metadata.composer,
            disc_number: metadata.disc_number,
            conductor: metadata.conductor,
            performer: metadata.performer,
            isrc: metadata.isrc,
            album_artist: metadata.album_artist,
            ensemble: metadata.ensemble,
            edition: metadata.edition,
            ..Self::default()
        }
    }

    /// Get the audio source for this track.
    ///
    /// If an explicit `source` override is set (e.g. for streaming tracks),
    /// it is returned. Otherwise, the local file path is used.
    #[must_use]
    pub fn audio_source(&self) -> sotf_audio::decoder::AudioSource {
        self.source
            .clone()
            .unwrap_or_else(|| sotf_audio::decoder::AudioSource::File(self.path.clone()))
    }
}
