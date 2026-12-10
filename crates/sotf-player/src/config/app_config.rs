use super::misc::APP_CONFIG_VERSION;
use super::misc::default_app_config_version;
use serde::{Deserialize, Serialize};

/// Application state that persists between sessions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Configuration version for migration support
    #[serde(default = "default_app_config_version")]
    pub version: u32,

    /// Currently selected output device name
    #[serde(default)]
    pub output_device: Option<String>,
    /// Queue of albums (artist, title pairs)
    #[serde(default)]
    pub queue: Vec<(String, String)>,
    /// Current position in queue
    #[serde(default)]
    pub queue_index: Option<usize>,
    /// Current track index in the current album
    #[serde(default)]
    pub track_index: usize,
    /// Currently loaded plugin preset name
    #[serde(default)]
    pub plugin_preset: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: default_app_config_version(),
            output_device: None,
            queue: Vec::new(),
            queue_index: None,
            track_index: 0,
            plugin_preset: None,
        }
    }
}

/// Reject any config whose explicit `version` is not the current version.
///
/// History: before df5748e45 there was no `version` field; that commit added
/// `version: 1` with a serde default of 1, so genuine v0 files (version-less,
/// same five fields) already deserialize as v1 above. No shipped writer has
/// ever written an explicit `version: 0` or a version above
/// `APP_CONFIG_VERSION`, so both are unsupported here rather than silently
/// accepted or defaulted. Delete the config file to recreate it.
pub(super) fn validate_app_config_version(
    config: &AppConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    if config.version != APP_CONFIG_VERSION {
        return Err(format!(
            "Unsupported AppConfig version {} (supported: {})",
            config.version, APP_CONFIG_VERSION
        )
        .into());
    }
    Ok(())
}
