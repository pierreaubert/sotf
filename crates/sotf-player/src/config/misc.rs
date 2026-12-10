use std::path::PathBuf;
use std::sync::OnceLock;

pub const APP_BUNDLE_ID: &str = "org.spinorama.sotf";

/// Global override for the app config directory (set via `--qa` flag).
pub(super) static CONFIG_DIR_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

/// Set a custom config directory, overriding the platform default.
/// Must be called before any `get_app_config_dir()` usage.
/// Creates the directory if it doesn't exist.
///
/// # Panics
/// Panics if the directory cannot be created or an override was already installed.
pub fn set_config_dir_override(path: PathBuf) {
    std::fs::create_dir_all(&path).expect("Failed to create config dir override");
    CONFIG_DIR_OVERRIDE
        .set(path)
        .expect("Config dir override already set");
}

#[cfg(test)]
pub(crate) fn test_config_dir() -> PathBuf {
    if let Some(dir) = CONFIG_DIR_OVERRIDE.get() {
        return dir.clone();
    }

    let dir = std::env::temp_dir()
        .join("sotf-player-test-config")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(&dir).expect("Failed to create test config dir");
    let _ = CONFIG_DIR_OVERRIDE.set(dir.clone());
    CONFIG_DIR_OVERRIDE.get().cloned().unwrap_or(dir)
}

/// Current `AppConfig` schema version. Bump only together with a real
/// migration in `validate_app_config_version` (see `app_config.rs`).
pub(super) const APP_CONFIG_VERSION: u32 = 1;

pub(super) fn default_app_config_version() -> u32 {
    APP_CONFIG_VERSION
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(super) fn dedupe_paths(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut deduped = Vec::new();
    for path in paths {
        if !deduped.contains(&path) {
            deduped.push(path);
        }
    }
    deduped
}
