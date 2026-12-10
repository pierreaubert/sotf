use serde::{Deserialize, Serialize};
use sotf_audio_player::{DirectoryInfo, ReleaseChannel};

use crate::app::constants::recording::DEFAULT_SIGNAL_LEVEL_DB;
use crate::app::types::{
    DensityMode, PlaybackDeviceConfig, RecordingDeviceConfig, RecordingSignalType,
};
use crate::components::plugins::theme::RackThemeState;
use crate::i18n::Language;
use crate::keybindings::{CustomKeybinding, KeymapPreset};
use crate::theme::{CommunityThemeId, ThemeAccentPreference, ThemeId};
use gpui_themes::{AccessibilityPalette, ThemeModePreference};

pub(crate) fn default_recording_paths() -> (Option<String>, Option<String>) {
    let Some(base_dir) = sotf_audio_player::config::get_recordings_dir() else {
        return (None, None);
    };

    let timestamp_dir = format!("recording-{}", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    let recording_dir = base_dir.join(timestamp_dir);
    let _ = std::fs::create_dir_all(&recording_dir);

    (
        Some(base_dir.to_string_lossy().to_string()),
        Some(recording_dir.to_string_lossy().to_string()),
    )
}

fn default_recording_base_directory() -> Option<String> {
    default_recording_paths().0
}

fn default_recording_directory() -> Option<String> {
    default_recording_paths().1
}

fn directory_is_writable(path: &str) -> bool {
    std::fs::create_dir_all(path).is_ok()
}

/// Current on-disk config schema version written by this build.
///
/// Version 0 is the legacy pre-versioning format: files without a
/// `schema_version` field deserialize as 0 and are migrated in memory to
/// this version on load. Files written by a newer build (version greater
/// than this constant) must never be loaded or overwritten silently.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Schema version of config files written before versioning existed.
pub const LEGACY_SCHEMA_VERSION: u32 = 0;

/// Inclusive `font_scale` bounds. Mirrors the clamp applied by the zoom
/// actions in `ui/player_view.rs` and the QA payload check in
/// `app/dev_api/server/qa.rs`.
const FONT_SCALE_MIN: f32 = 0.5;
const FONT_SCALE_MAX: f32 = 2.0;

/// Inclusive bounds for the optional min/max font size overrides, in
/// pixels. The lower bound is `MIN_CONFIGURABLE_FONT_SIZE_PX` and the
/// upper bound is the settings UI cap, both from `ui/consts.rs` and
/// `components/settings/appearance/theme.rs`.
const FONT_SIZE_PX_MIN: f32 = 8.0;
const FONT_SIZE_PX_MAX: f32 = 48.0;

/// Inclusive bounds for `RecordingConfigState::signal_level_db`. Mirrors
/// the `NumberInput` range in `components/recording/spl_calibration.rs`:
/// positive dBFS clips the test signal, below -60 dBFS is inaudible.
const SIGNAL_LEVEL_DB_MIN: f32 = -60.0;
const SIGNAL_LEVEL_DB_MAX: f32 = 0.0;

/// Sanity cap for `RecordingConfigState::signal_duration_secs`. The UI
/// select only offers 5-20s and QA uses 1s; one hour is far beyond any
/// real measurement sweep while still rejecting corrupt values.
const SIGNAL_DURATION_SECS_MAX: f32 = 3600.0;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Failed to determine config directory")]
    NoConfigDirectory,
    #[error("Failed to read config file: {path}")]
    ReadError {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("Failed to parse config file: {path}")]
    ParseError {
        path: std::path::PathBuf,
        source: serde_json::Error,
    },
    #[error(
        "Config schema version {found} in {path} is newer than the supported version {supported}; refusing to load"
    )]
    UnsupportedSchemaVersion {
        path: std::path::PathBuf,
        found: u32,
        supported: u32,
    },
    #[error("Invalid config value in {path}: {message}")]
    ValidationError {
        path: std::path::PathBuf,
        message: String,
    },
    #[error("Failed to quarantine corrupt config {path} to {backup_path}: {source}")]
    QuarantineError {
        path: std::path::PathBuf,
        backup_path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("Failed to write config file: {path}")]
    WriteError {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("Failed to serialize config: {source}")]
    SerializeError { source: serde_json::Error },
}

/// How a startup config load obtained its configuration.
#[derive(Debug, Clone)]
pub enum ConfigLoadStatus {
    /// No config file existed; defaults were used and nothing was written.
    Fresh,
    /// A current-version config file was loaded unchanged.
    Loaded,
    /// A legacy (version 0) config file was migrated in memory to the
    /// current schema version. The file on disk is left untouched until
    /// the next save.
    Migrated {
        /// Schema version found in the file (`LEGACY_SCHEMA_VERSION`).
        from_version: u32,
    },
    /// The config file was corrupt (parse or validation failure). It was
    /// renamed to `backup_path` before defaults were returned, so the
    /// original bytes are preserved for manual recovery.
    Recovered {
        /// Timestamped sibling the corrupt file was moved to.
        backup_path: std::path::PathBuf,
        /// Why the original file was rejected.
        error: String,
    },
}

/// Result of [`Config::load_for_startup`]: the config to run with plus how
/// it was obtained, so callers can surface recovery instead of swallowing it.
#[derive(Debug, Clone)]
pub struct ConfigLoadReport {
    pub config: Config,
    pub status: ConfigLoadStatus,
}

/// Persisted state for recording screen
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingConfigState {
    pub playback: PlaybackDeviceConfig,
    pub recording: RecordingDeviceConfig,
    pub signal_type: RecordingSignalType,
    pub signal_duration_secs: f32,
    pub signal_level_db: f32,
    pub mic_calibration_path: Option<String>,
    /// Per-channel microphone calibration file paths
    #[serde(default)]
    pub mic_calibration_paths: Vec<Option<String>>,
    #[serde(default = "default_recording_directory")]
    pub recording_directory: Option<String>,
    #[serde(default = "default_recording_base_directory")]
    pub recording_base_directory: Option<String>,
}

impl Default for RecordingConfigState {
    fn default() -> Self {
        let (recording_base_directory, recording_directory) = default_recording_paths();
        Self {
            playback: PlaybackDeviceConfig::default(),
            recording: RecordingDeviceConfig::default(),
            signal_type: RecordingSignalType::Sweep,
            signal_duration_secs: 5.0,
            signal_level_db: DEFAULT_SIGNAL_LEVEL_DB,
            mic_calibration_path: None,
            mic_calibration_paths: Vec::new(),
            recording_directory,
            recording_base_directory,
        }
    }
}

impl RecordingConfigState {
    /// Migrate from old single-path format to per-channel format if needed
    pub fn migrate_calibration_paths(&mut self) {
        if self.mic_calibration_paths.is_empty()
            && let Some(ref path) = self.mic_calibration_path
        {
            self.mic_calibration_paths = vec![Some(path.clone())];
        }
    }

    pub fn ensure_writable_recording_directory(&mut self) {
        if let Some(ref directory) = self.recording_directory
            && directory_is_writable(directory)
        {
            return;
        }

        if self.recording_directory.is_none()
            && let Some(ref base_directory) = self.recording_base_directory
            && directory_is_writable(base_directory)
        {
            let timestamp_dir =
                format!("recording-{}", chrono::Local::now().format("%Y%m%d-%H%M%S"));
            let recording_dir = std::path::Path::new(base_directory).join(timestamp_dir);
            let _ = std::fs::create_dir_all(&recording_dir);
            self.recording_directory = Some(recording_dir.to_string_lossy().to_string());
            return;
        }

        let (recording_base_directory, recording_directory) = default_recording_paths();
        self.recording_base_directory = recording_base_directory;
        self.recording_directory = recording_directory;
    }
}

/// Window geometry for persisting window size and position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowGeometry {
    /// Window X position
    pub x: f32,
    /// Window Y position
    pub y: f32,
    /// Window width
    pub width: f32,
    /// Window height
    pub height: f32,
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            x: 100.0,
            y: 100.0,
            width: 1200.0,
            height: 800.0,
        }
    }
}

/// Panel layout configuration for resizable panels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelLayout {
    /// Queue panel height ratio (0.0-1.0), default 0.35
    #[serde(default = "default_queue_ratio")]
    pub queue_ratio: f32,
    /// Level meters width ratio (0.0-1.0), default 0.25
    #[serde(default = "default_meters_ratio")]
    pub meters_ratio: f32,
    /// Queue list width ratio (0.0-1.0), default 0.30
    #[serde(default = "default_queue_list_ratio")]
    pub queue_list_ratio: f32,
    /// LUFS panel width ratio (0.0-1.0), default 0.25
    #[serde(default = "default_lufs_ratio")]
    pub lufs_ratio: f32,
    /// Rack strip height ratio inside Studio (0.0-1.0), default 0.22
    #[serde(default = "default_rack_detail_ratio")]
    pub rack_detail_ratio: f32,
    // 3-Panel Layout ratios (horizontal mode)
    #[serde(default = "default_library_h_ratio")]
    pub library_h_ratio: f32,
    #[serde(default = "default_queue_h_ratio")]
    pub queue_h_ratio: f32,
    #[serde(default = "default_rack_h_ratio")]
    pub rack_h_ratio: f32,
    // 3-Panel Layout ratios (vertical mode)
    #[serde(default = "default_library_v_ratio")]
    pub library_v_ratio: f32,
    #[serde(default = "default_queue_v_ratio")]
    pub queue_v_ratio: f32,
    #[serde(default = "default_rack_v_ratio")]
    pub rack_v_ratio: f32,
}

fn default_queue_ratio() -> f32 {
    0.35
}

fn default_meters_ratio() -> f32 {
    0.25
}

fn default_lufs_ratio() -> f32 {
    0.25
}

fn default_rack_detail_ratio() -> f32 {
    0.22
}

fn default_queue_list_ratio() -> f32 {
    0.30
}

fn default_library_h_ratio() -> f32 {
    0.30
}

fn default_queue_h_ratio() -> f32 {
    0.40
}

fn default_rack_h_ratio() -> f32 {
    0.30
}

fn default_library_v_ratio() -> f32 {
    0.40
}

fn default_queue_v_ratio() -> f32 {
    0.35
}

fn default_rack_v_ratio() -> f32 {
    0.25
}

impl Default for PanelLayout {
    fn default() -> Self {
        Self {
            queue_ratio: default_queue_ratio(),
            meters_ratio: default_meters_ratio(),
            queue_list_ratio: default_queue_list_ratio(),
            lufs_ratio: default_lufs_ratio(),
            rack_detail_ratio: default_rack_detail_ratio(),
            library_h_ratio: default_library_h_ratio(),
            queue_h_ratio: default_queue_h_ratio(),
            rack_h_ratio: default_rack_h_ratio(),
            library_v_ratio: default_library_v_ratio(),
            queue_v_ratio: default_queue_v_ratio(),
            rack_v_ratio: default_rack_v_ratio(),
        }
    }
}

/// GPUI-specific application configuration persisted between sessions
/// Uses shared library's config helper functions for paths
/// Keymap persistence is decomposed from [`Config`] so new shortcut concerns
/// do not grow the already allowlisted application configuration struct.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeymapConfig {
    /// The serde name preserves the existing top-level JSON field.
    #[serde(default, rename = "keymap_preset")]
    pub preset: KeymapPreset,
    #[serde(default)]
    pub custom_keybindings: Vec<CustomKeybinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// On-disk schema version. Absent in legacy files, which deserialize
    /// as `LEGACY_SCHEMA_VERSION` (0) and are migrated in memory on load.
    #[serde(default)]
    pub schema_version: u32,
    /// Committed playback preferences; absent in configurations before this field.
    #[serde(default)]
    pub audio: sotf_audio_player::ui_models::audio_preferences::AudioPreferences,
    /// Directories to scan for music files
    pub directories: Vec<DirectoryInfo>,
    /// Last loaded plugin preset name
    pub last_loaded_plugin_preset: Option<String>,
    /// Selected theme
    #[serde(default)]
    pub theme: ThemeId,
    /// Light/dark mode policy for app-wide theme selection
    #[serde(default)]
    pub theme_mode_preference: ThemeModePreference,
    /// Accessibility palette preset applied to the global app theme
    #[serde(default)]
    pub accessibility_palette: AccessibilityPalette,
    /// Accent override applied to the selected app theme
    #[serde(default)]
    pub theme_accent_preference: ThemeAccentPreference,
    /// Selected curated community theme, when the gallery is active
    #[serde(default)]
    pub community_theme_id: Option<CommunityThemeId>,
    /// Disable theme and UI transition motion
    #[serde(default)]
    pub reduce_motion: bool,
    /// UI density: Standard is calm/single-surface, Expert enables dense multi-panel workflows.
    #[serde(default)]
    pub density_mode: DensityMode,
    /// Selected language
    #[serde(default)]
    pub language: Language,
    /// Preset and custom shortcuts, flattened to preserve the existing JSON.
    #[serde(flatten)]
    pub keymap: KeymapConfig,
    /// Panel layout configuration
    #[serde(default)]
    pub panel_layout: PanelLayout,
    /// Window geometry (size and position)
    #[serde(default)]
    pub window_geometry: WindowGeometry,
    /// Volume level (0.0-1.0)
    #[serde(default = "default_volume")]
    pub volume: f32,
    /// Muted state
    #[serde(default)]
    pub muted: bool,
    /// Recording screen configuration
    #[serde(default)]
    pub recording_config: RecordingConfigState,
    /// Font scale factor (1.0 = normal)
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    /// Feature release channel (Prod/Beta/Alpha)
    #[serde(default)]
    pub release_channel: ReleaseChannel,
    /// Number of scanner threads for waveform/bliss/replaygain (None = auto-detect)
    #[serde(default)]
    pub scanner_threads: Option<u8>,
    /// Maximum number of CPU cores `SotF` is allowed to use (None = all available)
    #[serde(default)]
    pub max_cpu_cores: Option<u8>,
    /// Minimum font size in pixels (None = default 12px)
    #[serde(default)]
    pub min_font_size_px: Option<f32>,
    /// Maximum font size in pixels (None = default 32px)
    #[serde(default)]
    pub max_font_size_px: Option<f32>,
    /// Whether the tutorial has been completed/dismissed
    #[serde(default)]
    pub tutorial_completed: bool,
    /// Contextual hints that have been seen and dismissed
    #[serde(default)]
    pub seen_hints: Vec<String>,
    /// Selected design system language (`None` = platform default).
    /// Supported values: "neutral", "`apple_hig`", "material3", "fluent".
    #[serde(default)]
    pub design_language: Option<String>,
    /// Plugin chassis theme: rack default + per-plugin overrides. Independent
    /// from `theme` (which controls the global app palette).
    #[serde(default)]
    pub rack_theme_state: RackThemeState,
    /// Remote library identity currently associated with the local database.
    /// iOS uses this to clear stale local data when switching remote servers or
    /// when the connected server's library version changes.
    #[serde(default)]
    pub remote_library_identity: Option<RemoteLibraryIdentity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteLibraryIdentity {
    pub server_id: String,
    pub library_version: u64,
}

fn default_font_scale() -> f32 {
    1.0
}

#[must_use]
pub fn default_volume() -> f32 {
    crate::app::constants::ui::DEFAULT_CONFIG_VOLUME
}

/// Returns true when `value` is finite and inside the inclusive range.
fn finite_in_range(value: f32, min: f32, max: f32) -> bool {
    value.is_finite() && (min..=max).contains(&value)
}

impl Config {
    /// Default configuration stamped with the current schema version.
    fn fresh() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            audio: sotf_audio_player::ui_models::audio_preferences::AudioPreferences::default(),
            directories: Vec::new(),
            last_loaded_plugin_preset: None,
            theme: ThemeId::default(),
            theme_mode_preference: ThemeModePreference::default(),
            accessibility_palette: AccessibilityPalette::default(),
            theme_accent_preference: ThemeAccentPreference::default(),
            community_theme_id: None,
            reduce_motion: false,
            density_mode: DensityMode::default(),
            language: Language::default(),
            keymap: KeymapConfig::default(),
            panel_layout: PanelLayout::default(),
            window_geometry: WindowGeometry::default(),
            volume: default_volume(),
            muted: false,
            recording_config: RecordingConfigState::default(),
            font_scale: default_font_scale(),
            release_channel: ReleaseChannel::default(),
            scanner_threads: None,
            max_cpu_cores: None,
            min_font_size_px: None,
            max_font_size_px: None,
            tutorial_completed: false,
            seen_hints: Vec::new(),
            design_language: None,
            rack_theme_state: RackThemeState::default(),
            remote_library_identity: None,
        }
    }

    /// Validate every numeric field, not just the audio preferences.
    ///
    /// Ranges mirror the use sites that clamp or range-check these fields
    /// at runtime (see the `*_MIN`/`*_MAX` constants): volume and panel
    /// ratios are 0.0-1.0, `font_scale` is 0.5-2.0, font-size overrides are
    /// 8-48 px with min below max, thread/core counts are at least 1,
    /// window width/height are positive and finite (positions may be
    /// negative on multi-monitor setups), recording duration is in
    /// (0, 3600] seconds and signal level is -60..=0 dBFS. Legacy schema
    /// version 0 is accepted here; migration to the current version
    /// happens on load, before this is consulted for saving.
    ///
    /// # Errors
    /// Returns a message naming the first invalid field.
    #[expect(
        clippy::too_many_lines,
        reason = "Keep every field range check in one ordered pass so error precedence is stable"
    )]
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version > CURRENT_SCHEMA_VERSION {
            return Err(format!(
                "schema_version {} is newer than supported version {CURRENT_SCHEMA_VERSION}",
                self.schema_version
            ));
        }
        self.audio
            .validate()
            .map_err(|message| format!("audio: {message}"))?;
        if !finite_in_range(self.volume, 0.0, 1.0) {
            return Err(format!(
                "volume must be finite and between 0.0 and 1.0, got {}",
                self.volume
            ));
        }
        if !finite_in_range(self.font_scale, FONT_SCALE_MIN, FONT_SCALE_MAX) {
            return Err(format!(
                "font_scale must be finite and between {FONT_SCALE_MIN} and {FONT_SCALE_MAX}, got {}",
                self.font_scale
            ));
        }
        if let Some(min_px) = self.min_font_size_px
            && !finite_in_range(min_px, FONT_SIZE_PX_MIN, FONT_SIZE_PX_MAX)
        {
            return Err(format!(
                "min_font_size_px must be finite and between {FONT_SIZE_PX_MIN} and {FONT_SIZE_PX_MAX}, got {min_px}"
            ));
        }
        if let Some(max_px) = self.max_font_size_px
            && !finite_in_range(max_px, FONT_SIZE_PX_MIN, FONT_SIZE_PX_MAX)
        {
            return Err(format!(
                "max_font_size_px must be finite and between {FONT_SIZE_PX_MIN} and {FONT_SIZE_PX_MAX}, got {max_px}"
            ));
        }
        if let (Some(min_px), Some(max_px)) = (self.min_font_size_px, self.max_font_size_px)
            && min_px >= max_px
        {
            return Err(format!(
                "min_font_size_px ({min_px}) must be smaller than max_font_size_px ({max_px})"
            ));
        }
        if self.scanner_threads == Some(0) {
            return Err("scanner_threads must be at least 1 when set".to_string());
        }
        if self.max_cpu_cores == Some(0) {
            return Err("max_cpu_cores must be at least 1 when set".to_string());
        }
        let geometry = &self.window_geometry;
        if !geometry.x.is_finite() || !geometry.y.is_finite() {
            return Err(format!(
                "window_geometry position must be finite, got ({}, {})",
                geometry.x, geometry.y
            ));
        }
        if !geometry.width.is_finite() || geometry.width <= 0.0 {
            return Err(format!(
                "window_geometry.width must be finite and positive, got {}",
                geometry.width
            ));
        }
        if !geometry.height.is_finite() || geometry.height <= 0.0 {
            return Err(format!(
                "window_geometry.height must be finite and positive, got {}",
                geometry.height
            ));
        }
        let layout = &self.panel_layout;
        let ratios: [(&str, f32); 11] = [
            ("queue_ratio", layout.queue_ratio),
            ("meters_ratio", layout.meters_ratio),
            ("queue_list_ratio", layout.queue_list_ratio),
            ("lufs_ratio", layout.lufs_ratio),
            ("rack_detail_ratio", layout.rack_detail_ratio),
            ("library_h_ratio", layout.library_h_ratio),
            ("queue_h_ratio", layout.queue_h_ratio),
            ("rack_h_ratio", layout.rack_h_ratio),
            ("library_v_ratio", layout.library_v_ratio),
            ("queue_v_ratio", layout.queue_v_ratio),
            ("rack_v_ratio", layout.rack_v_ratio),
        ];
        for (name, value) in ratios {
            if !finite_in_range(value, 0.0, 1.0) {
                return Err(format!(
                    "panel_layout.{name} must be finite and between 0.0 and 1.0, got {value}"
                ));
            }
        }
        let recording = &self.recording_config;
        if !recording.signal_duration_secs.is_finite()
            || recording.signal_duration_secs <= 0.0
            || recording.signal_duration_secs > SIGNAL_DURATION_SECS_MAX
        {
            return Err(format!(
                "recording_config.signal_duration_secs must be finite, positive and at most {SIGNAL_DURATION_SECS_MAX}, got {}",
                recording.signal_duration_secs
            ));
        }
        if !finite_in_range(
            recording.signal_level_db,
            SIGNAL_LEVEL_DB_MIN,
            SIGNAL_LEVEL_DB_MAX,
        ) {
            return Err(format!(
                "recording_config.signal_level_db must be finite and between {SIGNAL_LEVEL_DB_MIN} and {SIGNAL_LEVEL_DB_MAX}, got {}",
                recording.signal_level_db
            ));
        }
        Ok(())
    }

    /// Parse, version-check, validate and migrate the config at `path`.
    /// Returns the migrated config and the schema version found on disk.
    /// A missing file yields fresh defaults at the current version.
    fn load_parsed(path: &std::path::Path) -> Result<(Self, u32), ConfigError> {
        if !path.exists() {
            return Ok((Self::fresh(), CURRENT_SCHEMA_VERSION));
        }
        let json = std::fs::read_to_string(path).map_err(|source| ConfigError::ReadError {
            path: path.to_path_buf(),
            source,
        })?;
        let mut config: Self =
            serde_json::from_str(&json).map_err(|source| ConfigError::ParseError {
                path: path.to_path_buf(),
                source,
            })?;
        let found_version = config.schema_version;
        if found_version > CURRENT_SCHEMA_VERSION {
            return Err(ConfigError::UnsupportedSchemaVersion {
                path: path.to_path_buf(),
                found: found_version,
                supported: CURRENT_SCHEMA_VERSION,
            });
        }
        config
            .validate()
            .map_err(|message| ConfigError::ValidationError {
                path: path.to_path_buf(),
                message,
            })?;
        if found_version == LEGACY_SCHEMA_VERSION {
            config.schema_version = CURRENT_SCHEMA_VERSION;
        }
        config
            .recording_config
            .ensure_writable_recording_directory();
        Ok((config, found_version))
    }

    /// Loads the config from `path`.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read, parsed, validated, or
    /// was written by a newer schema version. A missing file yields
    /// defaults. Corrupt files are reported, never silently discarded;
    /// see [`Config::load_for_startup`] for the quarantining startup path.
    pub fn load_from_path(path: &std::path::Path) -> Result<Self, ConfigError> {
        Ok(Self::load_parsed(path)?.0)
    }

    /// Loads the persisted config, or defaults when no file exists yet.
    ///
    /// # Errors
    /// Returns an error if application settings cannot be read or validated.
    pub fn load() -> Result<Self, ConfigError> {
        let path = sotf_audio_player::config::get_gpui_state_path()
            .ok_or(ConfigError::NoConfigDirectory)?;
        Self::load_from_path(&path)
    }

    /// Startup load with corrupt-file quarantine.
    ///
    /// Parse and validation failures move the offending file to a
    /// timestamped `.bak-` sibling and only then fall back to defaults,
    /// reported as [`ConfigLoadStatus::Recovered`]. A newer schema version
    /// is an error and the file is left untouched. Read failures and
    /// quarantine failures are errors too: defaults are only ever returned
    /// after a verified backup exists.
    ///
    /// # Errors
    /// Returns an error for unsupported schema versions, unreadable files,
    /// and when a corrupt file cannot be quarantined.
    pub fn load_for_startup_from_path(
        path: &std::path::Path,
    ) -> Result<ConfigLoadReport, ConfigError> {
        if !path.exists() {
            return Ok(ConfigLoadReport {
                config: Self::fresh(),
                status: ConfigLoadStatus::Fresh,
            });
        }
        match Self::load_parsed(path) {
            Ok((config, found_version)) => {
                let status = if found_version == LEGACY_SCHEMA_VERSION {
                    ConfigLoadStatus::Migrated {
                        from_version: found_version,
                    }
                } else {
                    ConfigLoadStatus::Loaded
                };
                Ok(ConfigLoadReport { config, status })
            }
            Err(error @ (ConfigError::ParseError { .. } | ConfigError::ValidationError { .. })) => {
                let backup_path = Self::quarantine_corrupt_file(path)?;
                Ok(ConfigLoadReport {
                    config: Self::fresh(),
                    status: ConfigLoadStatus::Recovered {
                        backup_path,
                        error: error.to_string(),
                    },
                })
            }
            Err(error) => Err(error),
        }
    }

    /// Startup load from the persisted config path; see
    /// [`Config::load_for_startup_from_path`].
    ///
    /// # Errors
    /// Returns an error if there is no config directory, the schema
    /// version is unsupported, the file is unreadable, or a corrupt file
    /// cannot be quarantined.
    pub fn load_for_startup() -> Result<ConfigLoadReport, ConfigError> {
        let path = sotf_audio_player::config::get_gpui_state_path()
            .ok_or(ConfigError::NoConfigDirectory)?;
        Self::load_for_startup_from_path(&path)
    }

    /// Rename a corrupt config file to a timestamped `.bak-` sibling and
    /// verify the backup landed. Existing backups are never overwritten.
    fn quarantine_corrupt_file(path: &std::path::Path) -> Result<std::path::PathBuf, ConfigError> {
        let file_name = path
            .file_name()
            .ok_or_else(|| ConfigError::QuarantineError {
                path: path.to_path_buf(),
                backup_path: path.to_path_buf(),
                source: std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "config path has no file name",
                ),
            })?
            .to_string_lossy()
            .into_owned();
        let timestamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
        let mut backup_path = path.with_file_name(format!("{file_name}.bak-{timestamp}"));
        let mut counter = 2_u32;
        while backup_path.exists() {
            backup_path = path.with_file_name(format!("{file_name}.bak-{timestamp}-{counter}"));
            counter += 1;
        }
        let quarantine_error = |source| ConfigError::QuarantineError {
            path: path.to_path_buf(),
            backup_path: backup_path.clone(),
            source,
        };
        std::fs::rename(path, &backup_path).map_err(quarantine_error)?;
        if !backup_path.exists() {
            return Err(quarantine_error(std::io::Error::other(
                "backup missing after rename",
            )));
        }
        Ok(backup_path)
    }

    /// Saves .
    ///
    /// # Errors
    /// Returns an error if application settings cannot be read, validated, serialized, or written.
    pub fn save(&self) -> Result<(), ConfigError> {
        let path = sotf_audio_player::config::get_gpui_state_path()
            .ok_or(ConfigError::NoConfigDirectory)?;
        self.save_to_path(&path)
    }

    /// Replace a complete configuration without truncating the previous file.
    ///
    /// # Errors
    /// Returns an error if application settings cannot be read, validated, serialized, or written.
    pub fn save_to_path(&self, path: &std::path::Path) -> Result<(), ConfigError> {
        use std::io::Write;
        // Stamp the current schema version so legacy configs are migrated
        // persistently on their first save after load.
        let mut to_save = self.clone();
        if to_save.schema_version == LEGACY_SCHEMA_VERSION {
            to_save.schema_version = CURRENT_SCHEMA_VERSION;
        }
        to_save
            .validate()
            .map_err(|message| ConfigError::SerializeError {
                source: <serde_json::Error as serde::ser::Error>::custom(message),
            })?;
        let json = serde_json::to_vec_pretty(&to_save)
            .map_err(|source| ConfigError::SerializeError { source })?;
        let parent = path.parent().ok_or(ConfigError::NoConfigDirectory)?;
        let write_error = |source| ConfigError::WriteError {
            path: path.to_owned(),
            source,
        };
        let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(write_error)?;
        temporary.write_all(&json).map_err(write_error)?;
        temporary.as_file().sync_all().map_err(write_error)?;
        temporary
            .persist(path)
            .map_err(|error| write_error(error.error))?;
        Ok(())
    }
}
