//! Persistence for the Spotify Web API OAuth token pair.
//!
//! `login_with_oauth` receives an access token *and* a refresh token from the
//! token endpoint, but librespot only caches the session credentials it
//! negotiates — after a restart those are stored credentials, not the Web API
//! token. We therefore persist the token pair ourselves in
//! `web_api_token.json` under the librespot cache dir so
//! `login_with_cached_credentials` can restore (and, when expired, refresh)
//! Web API access without a new browser login.

use serde::{Deserialize, Serialize};
use sotf_services::{ServiceError, redact_secret};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// File (under the librespot cache dir) holding the Web API token pair.
pub(crate) const TOKEN_FILE_NAME: &str = "web_api_token.json";

/// Tokens expiring within this window are treated as already expired, so we
/// never hand out an access token that dies mid-request.
pub(crate) const EXPIRY_SKEW: Duration = Duration::from_secs(60);

/// The persisted Web API token pair. Never logged unredacted.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct WebApiToken {
    pub(crate) access_token: String,
    /// Empty when the token cannot be refreshed (e.g. it came from
    /// `authenticate(AccessToken)` rather than the OAuth flow).
    #[serde(default)]
    pub(crate) refresh_token: String,
    /// Unix epoch seconds at which the access token stops being accepted.
    pub(crate) expires_at: u64,
}

impl std::fmt::Debug for WebApiToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebApiToken")
            .field("access_token", &redact_secret(&self.access_token))
            .field("refresh_token", &redact_secret(&self.refresh_token))
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl WebApiToken {
    /// Build a token whose access token expires `expires_in` from now.
    pub(crate) fn new(access_token: String, refresh_token: String, expires_in: Duration) -> Self {
        Self {
            access_token,
            refresh_token,
            expires_at: now_unix() + expires_in.as_secs(),
        }
    }

    /// True when the access token is expired or within [`EXPIRY_SKEW`] of it.
    pub(crate) fn is_expired(&self) -> bool {
        now_unix() + EXPIRY_SKEW.as_secs() >= self.expires_at
    }

    pub(crate) fn path(cache_dir: &Path) -> PathBuf {
        cache_dir.join(TOKEN_FILE_NAME)
    }

    /// Load the persisted token, if any. A missing file is `None`; a
    /// malformed or symlinked one is warned about and treated as missing.
    pub(crate) fn load(cache_dir: &Path) -> Option<Self> {
        use std::io::Read as _;
        const MAX_TOKEN_FILE_BYTES: u64 = 64 * 1024;

        let path = Self::path(cache_dir);
        #[cfg(unix)]
        {
            match std::fs::symlink_metadata(&path) {
                Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
                    log::warn!(
                        "[Spotify] Refusing non-regular token file {}",
                        path.display()
                    );
                    return None;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
                Err(e) => {
                    log::warn!("[Spotify] Cannot stat {}: {e}", path.display());
                    return None;
                }
                Ok(_) => {}
            }
        }
        let file = match std::fs::File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => {
                log::warn!("[Spotify] Cannot read {}: {e}", path.display());
                return None;
            }
        };
        let mut data = Vec::new();
        if let Err(e) = file.take(MAX_TOKEN_FILE_BYTES + 1).read_to_end(&mut data) {
            log::warn!("[Spotify] Cannot read {}: {e}", path.display());
            return None;
        }
        if data.len() as u64 > MAX_TOKEN_FILE_BYTES {
            log::warn!("[Spotify] Ignoring oversized token file {}", path.display());
            return None;
        }
        match serde_json::from_slice(&data) {
            Ok(token) => Some(token),
            Err(e) => {
                log::warn!("[Spotify] Ignoring malformed {}: {e}", path.display());
                None
            }
        }
    }

    /// Persist the token atomically with owner-only permissions (`0600` on Unix).
    ///
    /// Creates a fresh `0600` temporary file in `cache_dir`, verifies/enforces
    /// owner-only permissions (failing closed on error), syncs, and atomically
    /// renames it over `web_api_token.json`. This prevents both write-window
    /// exposure on pre-existing permissive files and symlink following.
    pub(crate) fn save(&self, cache_dir: &Path) -> Result<(), ServiceError> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

        let path = Self::path(cache_dir);
        let json = serde_json::to_vec(self)
            .map_err(|e| ServiceError::Other(format!("Failed to encode Web API token: {e}")))?;

        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let unique_suffix = format!(
            "{}-{}-{seq}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        );
        let tmp_path = cache_dir.join(format!(".web_api_token.{unique_suffix}.tmp"));

        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600)
        };

        let mut file = opts.open(&tmp_path).map_err(|e| {
            ServiceError::Other(format!("Failed to create {}: {e}", tmp_path.display()))
        })?;

        let write_result: Result<(), ServiceError> = (|| {
            #[cfg(unix)]
            restrict_token_file_permissions(&file, &tmp_path)?;
            file.write_all(&json).map_err(|e| {
                ServiceError::Other(format!("Failed to write {}: {e}", tmp_path.display()))
            })?;
            file.sync_all().map_err(|e| {
                ServiceError::Other(format!("Failed to sync {}: {e}", tmp_path.display()))
            })?;
            Ok(())
        })();

        if let Err(err) = write_result {
            drop(file);
            let _ = std::fs::remove_file(&tmp_path);
            return Err(err);
        }
        drop(file);

        if let Err(e) = std::fs::rename(&tmp_path, &path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(ServiceError::Other(format!(
                "Failed to replace {}: {e}",
                path.display()
            )));
        }
        Ok(())
    }
}

#[cfg(unix)]
fn restrict_token_file_permissions(file: &std::fs::File, path: &Path) -> Result<(), ServiceError> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))
        .map_err(|e| {
            ServiceError::Other(format!(
                "Failed to set 0600 permissions on {}: {e}",
                path.display()
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sotf-spotify-tokenstore-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn save_load_roundtrip_with_restrictive_permissions() {
        let dir = temp_dir("roundtrip");
        let token = WebApiToken::new(
            "access-1".to_string(),
            "refresh-1".to_string(),
            Duration::from_secs(3600),
        );
        token.save(&dir).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(WebApiToken::path(&dir))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600, "token file must be owner-only");
        }

        let loaded = WebApiToken::load(&dir).unwrap();
        assert_eq!(loaded.access_token, "access-1");
        assert_eq!(loaded.refresh_token, "refresh-1");
        assert!(!loaded.is_expired(), "fresh token must not be expired");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn expired_within_skew_window() {
        let just_expiring = WebApiToken {
            access_token: "a".to_string(),
            refresh_token: "r".to_string(),
            expires_at: now_unix() + EXPIRY_SKEW.as_secs() - 1,
        };
        assert!(just_expiring.is_expired());

        let comfortable = WebApiToken {
            access_token: "a".to_string(),
            refresh_token: "r".to_string(),
            expires_at: now_unix() + EXPIRY_SKEW.as_secs() + 3600,
        };
        assert!(!comfortable.is_expired());
    }

    #[test]
    fn load_missing_or_malformed_is_none() {
        let dir = temp_dir("missing");
        assert!(WebApiToken::load(&dir).is_none());
        std::fs::write(WebApiToken::path(&dir), b"not json").unwrap();
        assert!(WebApiToken::load(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn debug_redacts_tokens() {
        let token = WebApiToken::new(
            "xyzzy-access-secret".to_string(),
            "qwerty-refresh-secret".to_string(),
            Duration::from_secs(3600),
        );
        let debug = format!("{token:?}");
        assert!(!debug.contains("xyzzy-access-secret"), "got: {debug}");
        assert!(!debug.contains("qwerty-refresh-secret"), "got: {debug}");
        assert!(!debug.contains("xyzz"), "prefix leaked: {debug}");
        assert!(!debug.contains("qwer"), "prefix leaked: {debug}");
        assert!(debug.contains("[REDACTED]"), "got: {debug}");
    }

    #[cfg(unix)]
    #[test]
    fn save_replaces_existing_permissive_file_and_symlink_atomically() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("atomic-unix");
        let path = WebApiToken::path(&dir);

        // Pre-create a world-readable file.
        std::fs::write(&path, b"old").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

        let token = WebApiToken::new(
            "secret-access".to_string(),
            "secret-refresh".to_string(),
            Duration::from_secs(3600),
        );
        token.save(&dir).unwrap();
        let mode = std::fs::symlink_metadata(&path)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);

        // Pre-create a symlink to an outside file; atomic rename must replace
        // the symlink without modifying the outside target.
        let outside = dir.join("outside.txt");
        std::fs::write(&outside, b"untouched").unwrap();
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(&outside, &path).unwrap();

        // Loading through a symlink must refuse.
        assert!(WebApiToken::load(&dir).is_none());

        token.save(&dir).unwrap();
        assert!(
            !std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&outside).unwrap(), b"untouched");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
