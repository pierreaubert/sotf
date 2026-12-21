const LATEST_VERSION: i64 = 25;
use super::misc::current_timestamp;
use crate::config;
use rusqlite::{Connection, Result as SqlResult, params};
use std::path::{Path, PathBuf};

/// Build an explicit error for an unusable stored schema version.
///
/// `SQLITE_CONSTRAINT` is used as the primary code because the stored
/// version violates the supported-version constraint; the message carries
/// the specific reason (future, negative, or missing migration).
fn schema_version_error(message: String) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT),
        Some(message),
    )
}

/// Database manager for persistent music library storage
#[derive(Debug)]
pub struct MusicDatabase {
    pub(in super::super) conn: Connection,
}

impl MusicDatabase {
    /// Backing file for a worker connection; absent for in-memory databases.
    pub fn backing_path(&self) -> Option<PathBuf> {
        self.conn
            .path()
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
    }
    /// Get the default database path
    /// Linux: ~/.config/sotf/music.db
    /// macOS: ~/Library/Application Support/org.spinorama.sotf/music.db
    /// Windows: ~/.config/sotf/music.db
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        config::get_music_db_path()
    }

    /// Open or create database at the given path
    ///
    /// # Security
    /// The database path must be within the application's config directory.
    ///
    /// # Errors
    /// Returns an error if SQLite cannot execute the operation or convert stored values.
    pub fn open<P: AsRef<Path>>(path: P) -> SqlResult<Self> {
        let path = path.as_ref();

        // Security validation: ensure we're opening the database within config directory,
        // and use the exact canonicalized path returned by validation.
        let canonical = crate::security::validate_write_path(path)
            .map_err(|e| rusqlite::Error::InvalidPath(std::path::PathBuf::from(format!("{e}"))))?;

        Self::open_internal(&canonical)
    }

    /// Open or create database at the given path without security validation.
    /// This is only available in test builds for unit testing.
    ///
    /// # Errors
    /// Returns an error if SQLite cannot open or initialize the database file.
    #[cfg(any(test, feature = "testing"))]
    pub fn open_for_testing<P: AsRef<Path>>(path: P) -> SqlResult<Self> {
        Self::open_internal(path.as_ref())
    }

    /// Open an existing database for a secondary (read-only-intent) instance.
    /// Uses normal open (not `SQLITE_OPEN_READ_ONLY`) because read-only connections
    /// can't access uncommitted WAL data from the writer's shared memory map.
    /// Skips WAL pragma (already set by the primary writer) and schema migration.
    ///
    /// # Security
    /// Applies the same config-directory containment validation and fail-closed
    /// Unix `0o600` permission hardening as [`Self::open`].
    ///
    /// # Errors
    /// Returns an error if path validation, permission hardening, or SQLite open fails.
    pub fn open_secondary<P: AsRef<Path>>(path: P) -> SqlResult<Self> {
        let path = path.as_ref();
        let canonical = crate::security::validate_write_path(path)
            .map_err(|e| rusqlite::Error::InvalidPath(std::path::PathBuf::from(format!("{e}"))))?;

        Self::open_secondary_internal(&canonical)
    }

    /// Open an existing database at an explicit operator-supplied path (such as
    /// `player-cli --db <PATH>`) for a secondary reader, without restricting it
    /// to the default application config directory.
    ///
    /// # Security
    /// Still rejects empty paths, symlinks/non-regular files (including WAL/SHM
    /// sidecars), and enforces Unix `0o600` database file permissions.
    ///
    /// # Errors
    /// Returns an error if the path is empty, symlinked, or SQLite/permission
    /// hardening fails.
    pub fn open_secondary_explicit<P: AsRef<Path>>(path: P) -> SqlResult<Self> {
        let path = path.as_ref();
        if path.as_os_str().is_empty() {
            return Err(rusqlite::Error::InvalidPath(PathBuf::from(
                "Empty database path",
            )));
        }

        Self::open_secondary_internal(path)
    }

    fn open_secondary_internal(path: &Path) -> SqlResult<Self> {
        #[cfg(unix)]
        prepare_database_permissions(path, false)?;

        let conn = Connection::open(path)?;

        #[cfg(unix)]
        restrict_database_permissions(path)?;

        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        Ok(Self { conn })
    }

    /// Internal database open that skips security validation.
    pub(super) fn open_internal(path: &Path) -> SqlResult<Self> {
        let t0 = std::time::Instant::now();

        // Pre-create / tighten the database file to 0o600 and reject symlinks
        // BEFORE SQLite opens or writes WAL data so credentials are never
        // exposed during an open/write window.
        #[cfg(unix)]
        prepare_database_permissions(path, true)?;

        let conn = Connection::open(path)?;

        // Enable WAL mode for better concurrency
        // This allows multiple readers and one writer simultaneously
        conn.pragma_update(None, "journal_mode", "WAL")?;

        // The database stores federation provider credentials (e.g. rotated
        // Tidal OAuth tokens and Subsonic passwords); fail closed if the
        // database file or its WAL/SHM sidecars cannot be locked to 0o600.
        #[cfg(unix)]
        restrict_database_permissions(path)?;

        let mode: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
        log::debug!("SQLite journal mode: {mode}");

        // Set a busy timeout to avoid "database is locked" errors during concurrent access
        // 5 seconds is a reasonable default for desktop applications
        conn.busy_timeout(std::time::Duration::from_secs(5))?;

        let db = Self { conn };
        db.initialize_schema()?;

        log::info!(
            "[startup] Database open + schema init: {:.1}ms",
            t0.elapsed().as_secs_f64() * 1000.0
        );
        Ok(db)
    }

    /// Initialize database schema and apply migrations
    pub(super) fn initialize_schema(&self) -> SqlResult<()> {
        let current_version = self.get_schema_version()?;
        log::info!("Current database schema version: {current_version}");

        if current_version < 0 {
            return Err(schema_version_error(format!(
                "Database schema version {current_version} is invalid (negative)"
            )));
        }
        if current_version > LATEST_VERSION {
            return Err(schema_version_error(format!(
                "Database schema version {current_version} is newer than the latest \
                 supported version {LATEST_VERSION}; refusing to open a database \
                 written by a newer build"
            )));
        }

        // Create schema_version table if it doesn't exist (fresh database).
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL,
                description TEXT NOT NULL
            )",
            [],
        )?;

        let migrations = super::schema::get_migrations(self);

        // Fail before applying anything if a needed migration is missing,
        // instead of logging the hole and advancing past it.
        for version in (current_version + 1)..=LATEST_VERSION {
            if !migrations.contains_key(&version) {
                return Err(schema_version_error(format!(
                    "Missing database migration for schema version {version} \
                     (current version {current_version}, latest supported {LATEST_VERSION})"
                )));
            }
        }

        // Apply each migration and its version row in ONE transaction, so a
        // crash or error mid-migration leaves the database at the previous
        // version with no partial DDL, and a re-run starts clean.
        for version in (current_version + 1)..=LATEST_VERSION {
            let migration = migrations.get(&version).ok_or_else(|| {
                schema_version_error(format!(
                    "Missing database migration for schema version {version}"
                ))
            })?;
            log::info!("Applying migration to version {version}...");
            self.conn.execute("BEGIN IMMEDIATE", [])?;
            let apply_result = (|| -> SqlResult<()> {
                (migration.apply)(self)?;
                self.update_schema_version(version, migration.description)
            })();
            match apply_result {
                Ok(()) => {
                    if let Err(commit_error) = self.conn.execute("COMMIT", []) {
                        log::error!(
                            "Failed to commit migration to version {version}: {commit_error}; rolling back"
                        );
                        let _ = self.conn.execute("ROLLBACK", []);
                        return Err(commit_error);
                    }
                }
                Err(error) => {
                    if let Err(rollback_error) = self.conn.execute("ROLLBACK", []) {
                        log::error!(
                            "Failed to roll back migration to version {version}: {rollback_error}"
                        );
                    }
                    return Err(error);
                }
            }
            log::info!("Successfully applied migration to version {version}");
        }

        if current_version < LATEST_VERSION {
            log::info!(
                "Database schema updated from version {current_version} to {LATEST_VERSION}"
            );
        }

        Ok(())
    }

    /// Get the current schema version.
    ///
    /// Returns `0` only for a genuinely fresh database (no `schema_version`
    /// table, or an empty one). Any SQLite failure while probing the file —
    /// corrupt, truncated, or not a database at all — is returned as an
    /// error instead of being masked as version `0`, which would re-run
    /// every migration against a damaged file.
    pub(super) fn get_schema_version(&self) -> SqlResult<i64> {
        let table_exists: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master \
             WHERE type = 'table' AND name = 'schema_version'",
            [],
            |row| row.get(0),
        )?;
        if table_exists == 0 {
            return Ok(0);
        }
        let version: Option<i64> =
            self.conn
                .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
                    row.get(0)
                })?;
        match version {
            Some(version) if version >= 0 => Ok(version),
            Some(version) => Err(schema_version_error(format!(
                "Database schema version {version} is invalid (negative)"
            ))),
            None => Ok(0),
        }
    }

    /// Update schema version after successful migration
    pub(super) fn update_schema_version(&self, version: i64, description: &str) -> SqlResult<()> {
        let now = current_timestamp();
        self.conn.execute(
            "INSERT INTO schema_version (version, applied_at, description) VALUES (?1, ?2, ?3)",
            params![version, now, description],
        )?;
        Ok(())
    }

    /// Get migration history for debugging/inspection
    #[allow(
        dead_code,
        reason = "Diagnostic and compatibility helpers are retained across platform and feature configurations"
    )]
    ///
    /// # Errors
    /// Returns an error if SQLite cannot execute the operation or convert stored values.
    pub fn get_migration_history(&self) -> SqlResult<Vec<(i64, u64, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT version, applied_at, description FROM schema_version ORDER BY version",
        )?;

        let history = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    crate::database::misc::row_unsigned::<u64>(row, 1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<SqlResult<Vec<_>>>()?;

        Ok(history)
    }

    // Library methods (load_library, save_albums, scan tracking, file cleanup)
    // are in library.rs
}

#[cfg(unix)]
fn database_and_sidecar_paths(path: &Path) -> Vec<PathBuf> {
    let mut sidecars = vec![path.to_path_buf()];
    let mut wal = path.as_os_str().to_os_string();
    wal.push("-wal");
    sidecars.push(PathBuf::from(wal));
    let mut shm = path.as_os_str().to_os_string();
    shm.push("-shm");
    sidecars.push(PathBuf::from(shm));
    sidecars
}

#[cfg(unix)]
fn permission_error(message: String) -> rusqlite::Error {
    rusqlite::Error::InvalidPath(PathBuf::from(message))
}

/// Reject symlinks on the database and WAL/SHM sidecars, pre-create a missing
/// database file with `0o600` mode when `create_if_missing` is true, and
/// tighten any existing files to `0o600` before SQLite opens them. Fails closed
/// on any symlink or permission error.
#[cfg(unix)]
fn prepare_database_permissions(path: &Path, create_if_missing: bool) -> SqlResult<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    if path == Path::new(":memory:") {
        return Ok(());
    }

    for file in database_and_sidecar_paths(path) {
        match std::fs::symlink_metadata(&file) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                    return Err(permission_error(format!(
                        "Refusing non-regular or symlinked database file {}",
                        file.display()
                    )));
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => {
                return Err(permission_error(format!(
                    "Failed to inspect database file {}: {err}",
                    file.display()
                )));
            }
        }
    }

    if create_if_missing {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true).mode(0o600);
        match opts.open(path) {
            Ok(file) => {
                file.set_permissions(std::fs::Permissions::from_mode(0o600))
                    .map_err(|err| {
                        permission_error(format!(
                            "Failed to set 0o600 permissions on database file {}: {err}",
                            path.display()
                        ))
                    })?;
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(err) => {
                return Err(permission_error(format!(
                    "Failed to create database file {} with 0o600 permissions: {err}",
                    path.display()
                )));
            }
        }
    }

    restrict_database_permissions(path)
}

/// Enforce `0o600` permissions on the database file and any existing WAL/SHM
/// sidecars. Fails closed on symlinks or `chmod` errors.
#[cfg(unix)]
fn restrict_database_permissions(path: &Path) -> SqlResult<()> {
    use std::os::unix::fs::PermissionsExt;

    if path == Path::new(":memory:") {
        return Ok(());
    }

    let mode = std::fs::Permissions::from_mode(0o600);
    for file in database_and_sidecar_paths(path) {
        match std::fs::symlink_metadata(&file) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                    return Err(permission_error(format!(
                        "Refusing non-regular or symlinked database file {}",
                        file.display()
                    )));
                }
                std::fs::set_permissions(&file, mode.clone()).map_err(|err| {
                    permission_error(format!(
                        "Failed to set 0o600 permissions on database file {}: {err}",
                        file.display()
                    ))
                })?;
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => {
                return Err(permission_error(format!(
                    "Failed to inspect database file {}: {err}",
                    file.display()
                )));
            }
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod permission_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn open_internal_tightens_existing_permissive_db_and_sidecars_to_0600() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("music.db");
        std::fs::write(&db_path, b"").unwrap();
        std::fs::set_permissions(&db_path, std::fs::Permissions::from_mode(0o644)).unwrap();

        let _db = MusicDatabase::open_for_testing(&db_path).unwrap();
        let mode = std::fs::symlink_metadata(&db_path)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        for sidecar in database_and_sidecar_paths(&db_path) {
            if let Ok(meta) = std::fs::symlink_metadata(&sidecar) {
                assert_eq!(
                    meta.permissions().mode() & 0o777,
                    0o600,
                    "sidecar {} must be 0600",
                    sidecar.display()
                );
            }
        }
    }

    #[test]
    fn open_internal_rejects_symlink_database_and_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("outside.db");
        std::fs::write(&target, b"").unwrap();
        let link = dir.path().join("link.db");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        assert!(
            MusicDatabase::open_for_testing(&link).is_err(),
            "symlinked database path must fail closed"
        );

        let real_db = dir.path().join("real.db");
        let wal_link = dir.path().join("real.db-wal");
        std::os::unix::fs::symlink(&target, &wal_link).unwrap();
        assert!(
            MusicDatabase::open_for_testing(&real_db).is_err(),
            "symlinked WAL sidecar must fail closed"
        );
    }

    #[test]
    fn open_secondary_enforces_config_dir_containment() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.db");
        let _ = MusicDatabase::open_for_testing(&outside).unwrap();
        assert!(
            MusicDatabase::open_secondary(&outside).is_err(),
            "open_secondary must reject paths outside config directory"
        );
    }

    #[cfg(unix)]
    #[test]
    fn open_secondary_explicit_allows_outside_path_but_rejects_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.db");
        let _ = MusicDatabase::open_for_testing(&outside).unwrap();
        assert!(
            MusicDatabase::open_secondary_explicit(&outside).is_ok(),
            "open_secondary_explicit should allow explicit existing paths outside config dir"
        );

        let link = dir.path().join("link.db");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        assert!(
            MusicDatabase::open_secondary_explicit(&link).is_err(),
            "open_secondary_explicit must reject symlinked database paths"
        );
    }
}
