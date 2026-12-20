//! Security utilities for path validation
//!
//! This module provides functions to ensure that file operations
//! stay within allowed directories to prevent path traversal attacks.

use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

/// Error type for security violations
#[derive(Debug)]
pub struct SecurityError {
    pub message: String,
    pub path: PathBuf,
    pub allowed_dirs: Vec<PathBuf>,
}

impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Security violation: {} - path '{}' is not within allowed directories",
            self.message,
            self.path.display()
        )
    }
}

impl std::error::Error for SecurityError {}

impl From<SecurityError> for std::io::Error {
    fn from(e: SecurityError) -> Self {
        Error::new(ErrorKind::PermissionDenied, e.to_string())
    }
}

/// Canonicalize a path, resolving symlinks and removing ".." components.
/// Returns None if the path doesn't exist or can't be canonicalized.
fn safe_canonicalize(path: &Path) -> Option<PathBuf> {
    // First try to canonicalize the path directly
    if let Ok(canonical) = path.canonicalize() {
        return Some(canonical);
    }

    // Fail closed when the final component is a symlink that could not be
    // resolved (dangling, loop, ...). Without this, `canonical_parent.join(file_name)`
    // below would report an in-dir path while `fs::write` follows the link
    // outside of it (symlink escape: `config_dir/evil -> /outside`).
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return None;
        }
    }

    // If that fails (e.g., file doesn't exist yet), canonicalize the parent
    // and append the file name
    if let Some(parent) = path.parent() {
        if let Ok(canonical_parent) = parent.canonicalize() {
            if let Some(file_name) = path.file_name() {
                return Some(canonical_parent.join(file_name));
            }
        }
    }

    None
}

/// Check if a path is within an allowed directory.
/// This function canonicalizes both paths to prevent path traversal attacks.
fn is_path_within_dir(path: &Path, allowed_dir: &Path) -> bool {
    // Canonicalize both paths
    let Some(canonical_path) = safe_canonicalize(path) else {
        return false;
    };

    let Ok(canonical_allowed) = allowed_dir.canonicalize() else {
        return false;
    };

    // Check if the path starts with the allowed directory
    canonical_path.starts_with(&canonical_allowed)
}

/// Validate that a path is within the configuration directory.
/// This should be used for all write operations.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_write_path(path: &Path) -> Result<PathBuf, SecurityError> {
    let Some(config_dir) = crate::config::get_app_config_dir() else {
        return Err(SecurityError {
            message: "Could not determine config directory".to_string(),
            path: path.to_path_buf(),
            allowed_dirs: vec![],
        });
    };

    if is_path_within_dir(path, &config_dir) {
        // Return the canonicalized path
        Ok(safe_canonicalize(path).unwrap_or_else(|| path.to_path_buf()))
    } else {
        Err(SecurityError {
            message: "Write operation not allowed outside config directory".to_string(),
            path: path.to_path_buf(),
            allowed_dirs: vec![config_dir],
        })
    }
}

/// Validate that a path is within allowed read directories.
/// Allowed directories include:
/// - The configuration directory (for config files, database, presets)
/// - Any registered music directories
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_read_path(
    path: &Path,
    music_directories: &[PathBuf],
) -> Result<PathBuf, SecurityError> {
    let config_dir = crate::config::get_app_config_dir();

    // Build list of allowed directories
    let mut allowed_dirs: Vec<PathBuf> = music_directories.to_vec();
    if let Some(ref config) = config_dir {
        allowed_dirs.push(config.clone());
    }

    // Check if path is within any allowed directory
    for allowed_dir in &allowed_dirs {
        if is_path_within_dir(path, allowed_dir) {
            return Ok(safe_canonicalize(path).unwrap_or_else(|| path.to_path_buf()));
        }
    }

    Err(SecurityError {
        message: "Read operation not allowed outside music or config directories".to_string(),
        path: path.to_path_buf(),
        allowed_dirs,
    })
}

/// Validate that a path is within the configuration directory for reading.
/// Use this for reading config files, database, presets, etc.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_config_read_path(path: &Path) -> Result<PathBuf, SecurityError> {
    let Some(config_dir) = crate::config::get_app_config_dir() else {
        return Err(SecurityError {
            message: "Could not determine config directory".to_string(),
            path: path.to_path_buf(),
            allowed_dirs: vec![],
        });
    };

    if is_path_within_dir(path, &config_dir) {
        Ok(safe_canonicalize(path).unwrap_or_else(|| path.to_path_buf()))
    } else {
        Err(SecurityError {
            message: "Read operation not allowed outside config directory".to_string(),
            path: path.to_path_buf(),
            allowed_dirs: vec![config_dir],
        })
    }
}

/// Default allowed root directories for plugin asset files (SOFA, IR, APO).
///
/// Includes the application config directory and standard user media/import
/// subdirectories (`Music`, `Documents`, `Downloads`, `Audio`), never `$HOME`
/// itself or system directories (`/etc`, `/tmp`, `~/.ssh`, etc.).
fn default_plugin_file_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(config_dir) = crate::config::get_app_config_dir() {
        roots.push(config_dir);
    }

    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(home) = home {
        for sub in ["Music", "Documents", "Downloads", "Audio"] {
            let candidate = home.join(sub);
            if candidate.is_dir() {
                roots.push(candidate);
            }
        }
        #[cfg(target_os = "macos")]
        {
            let audio_lib = home.join("Library").join("Audio");
            if audio_lib.is_dir() {
                roots.push(audio_lib);
            }
        }
        #[cfg(target_os = "linux")]
        {
            let xdg_data = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local").join("share"))
                .join("sotf");
            if xdg_data.is_dir() {
                roots.push(xdg_data);
            }
        }
    }

    roots
}

/// Validate a user-supplied file path for plugin use (SOFA, IR, APO files)
/// against an explicit list of allowed root directories.
///
/// Rejects empty paths, traversal components (`..`), inaccessible targets,
/// and any canonical path (including symlink targets) falling outside
/// `allowed_roots`. Returns the canonicalized path so callers can open or store
/// the exact path that was validated.
///
/// # Errors
/// Returns an error if the path is inaccessible or resolves outside `allowed_roots`.
pub fn validate_plugin_file_path_in_roots(
    path: &Path,
    allowed_roots: &[PathBuf],
) -> Result<PathBuf, SecurityError> {
    // Reject empty paths
    if path.as_os_str().is_empty() {
        return Err(SecurityError {
            message: "Empty file path".to_string(),
            path: path.to_path_buf(),
            allowed_dirs: allowed_roots.to_vec(),
        });
    }

    // Reject paths with traversal components
    for component in path.components() {
        if matches!(component, std::path::Component::ParentDir) {
            return Err(SecurityError {
                message: "Path traversal (\"..\" component) is not allowed".to_string(),
                path: path.to_path_buf(),
                allowed_dirs: allowed_roots.to_vec(),
            });
        }
    }

    // Canonicalize once (resolving symlinks) and check containment against the
    // canonicalized allowed roots.
    let canonical = path.canonicalize().map_err(|_io_err| SecurityError {
        message: "File does not exist or is not accessible".to_string(),
        path: path.to_path_buf(),
        allowed_dirs: allowed_roots.to_vec(),
    })?;

    for root in allowed_roots {
        if let Ok(canonical_root) = root.canonicalize()
            && canonical.starts_with(&canonical_root)
        {
            return Ok(canonical);
        }
    }

    Err(SecurityError {
        message: "Plugin file path is outside allowed config and media directories".to_string(),
        path: path.to_path_buf(),
        allowed_dirs: allowed_roots.to_vec(),
    })
}

/// Validate a user-supplied file path for plugin use (SOFA, IR, APO files).
///
/// Rejects paths with `..` components, resolves symlinks via `canonicalize()`,
/// and requires the resolved path to stay within allowed config or user media
/// directories (`Music`, `Documents`, `Downloads`, `Audio`).
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_plugin_file_path(path: &Path) -> Result<PathBuf, SecurityError> {
    let allowed_roots = default_plugin_file_roots();
    validate_plugin_file_path_in_roots(path, &allowed_roots)
}

/// Validate a plugin file path and require an expected extension.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_plugin_file_path_with_extensions(
    path: &Path,
    allowed_extensions: &[&str],
    file_kind: &str,
) -> Result<PathBuf, SecurityError> {
    let canonical = validate_plugin_file_path(path)?;
    let extension = canonical
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);

    let Some(extension) = extension else {
        return Err(SecurityError {
            message: format!("{file_kind} file must have an allowed extension"),
            path: path.to_path_buf(),
            allowed_dirs: vec![],
        });
    };

    if allowed_extensions
        .iter()
        .any(|allowed| extension == allowed.trim_start_matches('.').to_ascii_lowercase())
    {
        Ok(canonical)
    } else {
        Err(SecurityError {
            message: format!(
                "{file_kind} file extension '.{extension}' is not allowed; expected one of: {}",
                allowed_extensions.join(", ")
            ),
            path: path.to_path_buf(),
            allowed_dirs: vec![],
        })
    }
}

/// Validate a SOFA/HRTF file path supplied to spatial plugins.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_plugin_sofa_file_path(path: &Path) -> Result<PathBuf, SecurityError> {
    validate_plugin_file_path_with_extensions(path, &["sofa"], "SOFA")
}

/// Validate an impulse-response audio file path supplied to convolution plugins.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_plugin_ir_file_path(path: &Path) -> Result<PathBuf, SecurityError> {
    validate_plugin_file_path_with_extensions(
        path,
        &["wav", "wave", "aif", "aiff", "flac"],
        "impulse response",
    )
}

/// Validate an EqualizerAPO-style filter file path.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_plugin_apo_file_path(path: &Path) -> Result<PathBuf, SecurityError> {
    validate_plugin_file_path_with_extensions(path, &["txt", "apo"], "EqualizerAPO")
}

/// Validate that a path is within a music directory for reading audio files.
///
/// # Errors
/// Returns an error if the path is inaccessible, has a disallowed extension, or falls outside permitted directories.
pub fn validate_music_read_path(
    path: &Path,
    music_directories: &[PathBuf],
) -> Result<PathBuf, SecurityError> {
    if music_directories.is_empty() {
        return Err(SecurityError {
            message: "No music directories configured".to_string(),
            path: path.to_path_buf(),
            allowed_dirs: vec![],
        });
    }

    for music_dir in music_directories {
        if is_path_within_dir(path, music_dir) {
            return Ok(safe_canonicalize(path).unwrap_or_else(|| path.to_path_buf()));
        }
    }

    Err(SecurityError {
        message: "Read operation not allowed outside music directories".to_string(),
        path: path.to_path_buf(),
        allowed_dirs: music_directories.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_validate_write_path_within_config() {
        if let Some(config_dir) = crate::config::get_app_config_dir() {
            let valid_path = config_dir.join("test_file.json");
            assert!(validate_write_path(&valid_path).is_ok());
        }
    }

    #[test]
    fn test_validate_write_path_outside_config() {
        let invalid_path = PathBuf::from("/tmp/malicious_file.txt");
        assert!(validate_write_path(&invalid_path).is_err());
    }

    #[test]
    fn test_validate_write_path_traversal_attack() {
        if let Some(config_dir) = crate::config::get_app_config_dir() {
            // Try path traversal
            let malicious_path = config_dir.join("..").join("..").join("etc").join("passwd");
            assert!(validate_write_path(&malicious_path).is_err());
        }
    }

    #[test]
    fn test_validate_read_path_within_music_dir() {
        let temp_dir = env::temp_dir().join("test_music");
        std::fs::create_dir_all(&temp_dir).ok();

        let music_dirs = vec![temp_dir.clone()];
        let valid_path = temp_dir.join("song.flac");

        // Create the file so canonicalization works
        std::fs::write(&valid_path, b"test").ok();

        let result = validate_music_read_path(&valid_path, &music_dirs);
        assert!(result.is_ok());

        // Cleanup
        std::fs::remove_file(&valid_path).ok();
        std::fs::remove_dir(&temp_dir).ok();
    }

    #[test]
    fn test_validate_read_path_traversal_attack() {
        let temp_dir = env::temp_dir().join("test_music2");
        std::fs::create_dir_all(&temp_dir).ok();

        let music_dirs = vec![temp_dir.clone()];
        let malicious_path = temp_dir.join("..").join("..").join("etc").join("passwd");

        let result = validate_music_read_path(&malicious_path, &music_dirs);
        assert!(result.is_err());

        // Cleanup
        std::fs::remove_dir(&temp_dir).ok();
    }

    #[test]
    fn test_validate_plugin_file_path_rejects_traversal() {
        let path = PathBuf::from("/music/presets/../../.ssh/id_rsa");
        assert!(validate_plugin_file_path(&path).is_err());
    }

    #[test]
    fn test_validate_plugin_file_path_rejects_empty() {
        let path = PathBuf::from("");
        assert!(validate_plugin_file_path(&path).is_err());
    }

    #[test]
    fn test_validate_plugin_file_path_rejects_nonexistent() {
        let path = PathBuf::from("/nonexistent/file.sofa");
        assert!(validate_plugin_file_path(&path).is_err());
    }

    #[test]
    fn test_validate_plugin_file_path_accepts_valid() {
        let config_dir = crate::config::test_config_dir();
        let path = config_dir.join(format!("valid_plugin_asset_{}.sofa", std::process::id()));
        std::fs::write(&path, b"sofa").unwrap();
        let canonical = validate_plugin_file_path(&path).unwrap();
        assert_eq!(canonical, path.canonicalize().unwrap());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn test_validate_plugin_file_path_rejects_outside_allowed_roots() {
        let outside_dir =
            env::temp_dir().join(format!("sotf_plugin_outside_root_{}", std::process::id()));
        std::fs::create_dir_all(&outside_dir).unwrap();
        let outside = outside_dir.join("room.sofa");
        std::fs::write(&outside, b"sofa").unwrap();

        assert!(
            validate_plugin_sofa_file_path(&outside).is_err(),
            "file outside allowed roots must be rejected"
        );

        // Symlink inside config dir pointing to an outside file must also be rejected.
        let config_dir = crate::config::test_config_dir();
        let link = config_dir.join(format!("symlink_escape_{}.sofa", std::process::id()));
        let _ = std::fs::remove_file(&link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&outside, &link).unwrap();

        assert!(
            validate_plugin_sofa_file_path(&link).is_err(),
            "symlink escaping allowed roots must be rejected"
        );

        std::fs::remove_file(&link).ok();
        std::fs::remove_file(&outside).ok();
        std::fs::remove_dir(&outside_dir).ok();
    }

    #[test]
    fn test_validate_plugin_file_path_with_extensions_rejects_wrong_extension() {
        let config_dir = crate::config::test_config_dir();
        let path = config_dir.join(format!("impulse_{}.txt", std::process::id()));
        std::fs::write(&path, b"not an impulse response").unwrap();

        let result = validate_plugin_ir_file_path(&path);
        assert!(result.is_err());

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn test_validate_plugin_file_path_with_extensions_accepts_case_insensitive_extension() {
        let config_dir = crate::config::test_config_dir();
        let path = config_dir.join(format!("room_{}.SOFA", std::process::id()));
        std::fs::write(&path, b"placeholder").unwrap();

        let result = validate_plugin_sofa_file_path(&path);
        assert!(result.is_ok());

        std::fs::remove_file(&path).ok();
    }

    /// Regression guard: a dangling symlink at the final component must not
    /// pass containment. `path.canonicalize()` fails for dangling links, so
    /// without the `symlink_metadata` fail-closed check the parent-join
    /// fallback would report an in-dir path while `fs::write` follows the
    /// link outside of it.
    #[test]
    fn test_safe_canonicalize_rejects_dangling_symlink_escape() {
        let base = env::temp_dir().join(format!("sotf_symlink_escape_{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let link = base.join("evil");
        // Dangling target outside `base`.
        let outside =
            env::temp_dir().join(format!("sotf_symlink_escape_target_{}", std::process::id()));
        let _ = std::fs::remove_file(&outside);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&outside, &link).unwrap();

        assert!(
            !is_path_within_dir(&link, &base),
            "dangling symlink pointing outside must fail containment"
        );

        std::fs::remove_file(&link).ok();
        std::fs::remove_dir(&base).ok();
    }

    /// A live symlink at the final component pointing outside must fail
    /// validation end-to-end through `validate_write_path`.
    #[test]
    fn test_validate_write_path_rejects_final_component_symlink_escape() {
        let config_dir = crate::config::test_config_dir();
        let outside_dir =
            env::temp_dir().join(format!("sotf_symlink_outside_{}", std::process::id()));
        std::fs::create_dir_all(&outside_dir).unwrap();
        let outside_file = outside_dir.join("secret.txt");
        std::fs::write(&outside_file, b"secret").unwrap();

        let link = config_dir.join(format!("evil_{}", std::process::id()));
        let _ = std::fs::remove_file(&link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside_file, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&outside_file, &link).unwrap();

        let result = validate_write_path(&link);
        assert!(
            result.is_err(),
            "symlink inside config dir pointing outside must fail validation"
        );

        std::fs::remove_file(&link).ok();
        std::fs::remove_file(&outside_file).ok();
        std::fs::remove_dir(&outside_dir).ok();
    }

    /// A dangling symlink inside the config dir must also fail `validate_write_path`
    /// (this is the fallback-path hole: `canonicalize` fails, parent-join succeeds).
    #[test]
    fn test_validate_write_path_rejects_dangling_symlink() {
        let config_dir = crate::config::test_config_dir();
        let link = config_dir.join(format!("dangling_{}", std::process::id()));
        let _ = std::fs::remove_file(&link);
        let missing = config_dir
            .join(format!("missing_{}", std::process::id()))
            .join("target.txt");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&missing, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&missing, &link).unwrap();

        assert!(
            validate_write_path(&link).is_err(),
            "dangling symlink must fail validation"
        );

        std::fs::remove_file(&link).ok();
    }

    /// Guard against over-blocking: a not-yet-existing regular path inside
    /// the config dir must still validate (fallback path for new files).
    #[test]
    fn test_validate_write_path_accepts_new_regular_file() {
        let config_dir = crate::config::test_config_dir();
        let path = config_dir.join(format!("new_file_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(validate_write_path(&path).is_ok());
    }
}
