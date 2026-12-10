use super::app_config::AppConfig;
use super::app_config::validate_app_config_version;
use super::get::get_metadata_services_config_path;
use super::get::get_microphone_presets_path;
use super::get::get_plugin_sandbox_grants_path;
use super::get::get_remote_server_tokens_path;
use super::get::get_remote_servers_path;
use super::get::get_server_config_path;
use super::get::get_tui_state_path;

/// Load microphone presets from disk
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the saved configuration cannot be read or decoded.
pub fn load_microphone_presets()
-> Result<crate::recording_types::MicrophonePresetsConfig, Box<dyn std::error::Error>> {
    if let Some(path) = get_microphone_presets_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
            let json = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(crate::recording_types::MicrophonePresetsConfig::default())
        }
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Load external plugin sandbox grants from disk.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the saved configuration cannot be read or decoded.
pub fn load_plugin_sandbox_grants()
-> Result<sotf_plugins::PluginSandboxGrantStore, Box<dyn std::error::Error>> {
    if let Some(path) = get_plugin_sandbox_grants_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
            let json = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(sotf_plugins::PluginSandboxGrantStore::default())
        }
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Load server configuration from disk.
///
/// # Errors
/// Returns an error if the file exists but cannot be read or parsed.
pub fn load_server_config()
-> Result<crate::federation_config::ServerConfig, Box<dyn std::error::Error>> {
    if let Some(path) = get_server_config_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
            let json = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(crate::federation_config::ServerConfig::default())
        }
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Load metadata provider configuration from disk.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the saved configuration cannot be read or decoded.
pub fn load_metadata_services_config()
-> Result<crate::metadata::MetadataServicesConfig, Box<dyn std::error::Error>> {
    if let Some(path) = get_metadata_services_config_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
            let json = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(crate::metadata::MetadataServicesConfig::default())
        }
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Load native remote server records from disk.
///
/// Bearer tokens are intentionally not stored in this file. Use the
/// credential store keyed by `SotfRemoteServer::token_secret_key`.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the saved configuration cannot be read or decoded.
pub fn load_remote_server_store()
-> Result<crate::sotf_remote::SotfRemoteServerStore, Box<dyn std::error::Error>> {
    if let Some(path) = get_remote_servers_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
        }
        Ok(crate::sotf_remote::SotfRemoteServerStore::load_from_path(
            &path,
        )?)
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Load a bearer token from the internal native remote token store.
///
/// This fallback is used on platforms without a system credential store.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable or the saved configuration cannot be read or decoded.
pub fn load_remote_server_token(key: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    if let Some(path) = get_remote_server_tokens_path() {
        if path.exists() {
            crate::security::validate_config_read_path(&path)?;
        }
        let store = crate::sotf_remote::SotfRemoteTokenStore::load_from_path(&path)?;
        Ok(store.get(key).map(ToString::to_string))
    } else {
        Err("Could not determine config directory".into())
    }
}

/// Load TUI app configuration from disk.
///
/// Files predating the `version` field deserialize as the current version
/// (see `validate_app_config_version`); any other explicit version errors.
///
/// # Errors
/// Returns an error if the configuration directory is unavailable, the saved
/// configuration cannot be read or decoded, or its version is unsupported.
pub fn load_app_config() -> Result<AppConfig, Box<dyn std::error::Error>> {
    if let Some(path) = get_tui_state_path() {
        if path.exists() {
            // Validate that we're reading from within the config directory
            crate::security::validate_config_read_path(&path)?;

            let json = std::fs::read_to_string(&path)?;
            let config: AppConfig = serde_json::from_str(&json)?;
            validate_app_config_version(&config)?;

            Ok(config)
        } else {
            Ok(AppConfig::default())
        }
    } else {
        Err("Could not determine config directory".into())
    }
}
