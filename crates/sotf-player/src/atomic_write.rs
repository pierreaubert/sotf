//! Atomic whole-file replacement for persisted configuration.
//!
//! Writes go to a temporary file in the destination directory, are
//! synced, and are then persisted over the destination. A failed or
//! interrupted write therefore leaves the previous file intact instead
//! of truncating it in place. This mirrors the pattern used by the
//! GPUI app configuration save.

use std::io::Write;
use std::path::{Path, PathBuf};

/// Replace `path` with `contents` atomically.
///
/// The temporary file is created in the same directory as `path` (same
/// filesystem, so the final rename cannot cross devices), and the
/// destination's parent directory is created if missing.
///
/// # Errors
/// Returns an error if the parent directory cannot be created, the
/// temporary file cannot be created or written, the contents cannot be
/// synced, or the temporary file cannot be persisted over `path`.
pub(crate) fn write_atomically(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    write_atomically_inner(path, contents, None)
}

/// Replace `path` with `contents` atomically, applying `mode` to the
/// replacement file on Unix before it becomes the destination.
///
/// Non-Unix platforms have no mode bits to apply; `mode` is ignored
/// there, as it was by the previous truncate-in-place writers.
///
/// # Errors
/// Returns an error under the same conditions as [`write_atomically`],
/// or if the requested permissions cannot be applied.
pub(crate) fn write_atomically_with_mode(
    path: &Path,
    contents: &[u8],
    mode: u32,
) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        write_atomically_inner(path, contents, Some(mode))
    }
    #[cfg(not(unix))]
    {
        // Mode bits do not exist on this platform; the previous
        // truncate-in-place writer applied none there either.
        let _ = mode;
        write_atomically_inner(path, contents, None)
    }
}

fn write_atomically_inner(path: &Path, contents: &[u8], mode: Option<u32>) -> std::io::Result<()> {
    #[cfg(not(unix))]
    let _ = mode;
    let parent: PathBuf = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    std::fs::create_dir_all(&parent)?;

    let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
    temporary.write_all(contents)?;
    #[cfg(unix)]
    if let Some(mode) = mode {
        use std::os::unix::fs::PermissionsExt;
        temporary
            .as_file()
            .set_permissions(std::fs::Permissions::from_mode(mode))?;
    }
    temporary.as_file().sync_all()?;
    // `persist` replaces an existing destination on every platform
    // (tempfile handles the Windows rename-over-existing case).
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::write_atomically;

    #[test]
    fn overwrites_existing_file_and_leaks_no_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.json");

        write_atomically(&path, b"first").unwrap();
        write_atomically(&path, b"second").unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"second");
        let parent = path.parent().unwrap();
        let entries: Vec<_> = std::fs::read_dir(parent)
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(entries, [std::ffi::OsString::from("config.json")]);
    }

    #[cfg(unix)]
    #[test]
    fn failed_write_leaves_previous_file_intact() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        write_atomically(&path, b"original").unwrap();

        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
        let result = write_atomically(&path, b"replacement");
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();

        assert!(
            result.is_err(),
            "write into a read-only directory must fail"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
    }
}
