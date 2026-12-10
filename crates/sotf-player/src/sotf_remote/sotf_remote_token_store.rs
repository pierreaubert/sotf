use super::default::default_remote_token_store_version;
use super::misc::REMOTE_TOKEN_STORE_VERSION;
use crate::sotf_api_client::{SotfApiClientError, SotfApiResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SotfRemoteTokenStore {
    #[serde(default = "default_remote_token_store_version")]
    pub version: u32,
    #[serde(default)]
    pub(super) tokens: BTreeMap<String, String>,
}

impl Default for SotfRemoteTokenStore {
    fn default() -> Self {
        Self {
            version: REMOTE_TOKEN_STORE_VERSION,
            tokens: BTreeMap::new(),
        }
    }
}

impl fmt::Debug for SotfRemoteTokenStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SotfRemoteTokenStore")
            .field("version", &self.version)
            .field("tokens", &format_args!("<{} redacted>", self.tokens.len()))
            .finish()
    }
}

impl SotfRemoteTokenStore {
    /// Load from path.
    ///
    /// # Errors
    /// Returns an error if the token store cannot be read, decoded, encoded, or written.
    pub fn load_from_path(path: impl AsRef<Path>) -> SotfApiResult<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Ok(Self::default());
        }
        let json = std::fs::read_to_string(path)
            .map_err(|err| SotfApiClientError::InvalidConfig(err.to_string()))?;
        serde_json::from_str(&json).map_err(SotfApiClientError::Json)
    }

    /// Save to path.
    ///
    /// # Errors
    /// Returns an error if the token store cannot be read, decoded, encoded, or written.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> SotfApiResult<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| SotfApiClientError::InvalidConfig(err.to_string()))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(SotfApiClientError::Json)?;
        // Token material stays owner-only on Unix (0o600), applied to the
        // temp file before it replaces the destination.
        crate::atomic_write::write_atomically_with_mode(path, json.as_bytes(), 0o600)
            .map_err(|err| SotfApiClientError::InvalidConfig(err.to_string()))
    }

    pub fn set(&mut self, key: impl Into<String>, token: impl Into<String>) {
        let key = key.into();
        let token = token.into();
        let token = token.trim();
        if key.trim().is_empty() || token.is_empty() {
            return;
        }
        self.tokens.insert(key, token.to_string());
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.tokens.remove(key)
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.tokens.get(key).map(String::as_str)
    }
}
