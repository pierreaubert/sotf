use super::app_config::AppConfig;
use super::get::get_metadata_services_config_path;
use super::get::get_microphone_presets_path;
use super::get::get_plugin_sandbox_grants_path;
use super::get::get_remote_server_tokens_path;
use super::get::get_remote_servers_path;
use super::get::get_server_config_path;
use super::get::get_tui_state_path;

/// Save microphone presets to disk
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the configuration cannot be encoded or saved.
pub fn save_microphone_presets(
    config: &crate::recording_types::MicrophonePresetsConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_microphone_presets_path() {
        crate::security::validate_write_path(&path)?;
        let json = serde_json::to_string_pretty(config)?;
        crate::atomic_write::write_atomically(&path, json.as_bytes())?;
        Ok(())
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Save external plugin sandbox grants to disk.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the configuration cannot be encoded or saved.
pub fn save_plugin_sandbox_grants(
    grants: &sotf_plugins::PluginSandboxGrantStore,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_plugin_sandbox_grants_path() {
        crate::security::validate_write_path(&path)?;
        let json = serde_json::to_string_pretty(grants)?;
        crate::atomic_write::write_atomically(&path, json.as_bytes())?;
        Ok(())
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Save server configuration to disk.
///
/// # Errors
/// Returns an error if the config directory cannot be determined or the file cannot be written.
pub fn save_server_config(
    config: &crate::federation_config::ServerConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_server_config_path() {
        crate::security::validate_write_path(&path)?;
        let json = serde_json::to_string_pretty(config)?;
        // Server configuration holds the SOTF API bearer token and MPD password;
        // restrict to owner-only permissions on Unix.
        crate::atomic_write::write_atomically_with_mode(&path, json.as_bytes(), 0o600)?;
        Ok(())
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Save metadata provider configuration to disk.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the configuration cannot be encoded or saved.
pub fn save_metadata_services_config(
    config: &crate::metadata::MetadataServicesConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_metadata_services_config_path() {
        crate::security::validate_write_path(&path)?;
        let json = serde_json::to_string_pretty(config)?;
        crate::atomic_write::write_atomically(&path, json.as_bytes())?;
        Ok(())
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Save native remote server records to disk.
///
/// Bearer tokens are intentionally not stored in this file. Use the
/// credential store keyed by `SotfRemoteServer::token_secret_key`.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the configuration cannot be encoded or saved.
pub fn save_remote_server_store(
    store: &crate::sotf_remote::SotfRemoteServerStore,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_remote_servers_path() {
        crate::security::validate_write_path(&path)?;
        Ok(store.save_to_path(&path)?)
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Save a bearer token to the internal native remote token store.
///
/// This fallback is used on platforms without a system credential store.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the configuration cannot be encoded or saved.
pub fn save_remote_server_token(key: &str, token: &str) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_remote_server_tokens_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
        }
        crate::security::validate_write_path(&path)?;
        let mut store = crate::sotf_remote::SotfRemoteTokenStore::load_from_path(&path)?;
        store.set(key, token);
        Ok(store.save_to_path(&path)?)
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Save TUI app configuration to disk
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the configuration cannot be encoded or saved.
pub fn save_app_config(config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = get_tui_state_path() {
        // Validate that we're writing within the config directory
        crate::security::validate_write_path(&path)?;

        let json = serde_json::to_string_pretty(config)?;
        crate::atomic_write::write_atomically(&path, json.as_bytes())?;
        Ok(())
    } else {
        Err("Could not determine config directory".into())
    }
}
