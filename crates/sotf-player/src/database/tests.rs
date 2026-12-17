use super::misc::backup_existing_database;
use super::misc::prune_old_backups;
use super::misc::sha256_of_file;
use super::music_database::MusicDatabase;
use crate::federation_config::{FederationSourceEntry, SourceConnectionConfig};
use sotf_audio::decoder::AudioSource;
use sotf_federation::{ProviderAlbum, ProviderTrack};
use std::path::{Path, PathBuf};

#[test]
fn recent_album_history_uses_latest_listen_and_survives_reload() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = crate::library::MusicLibrary::with_custom_database_for_testing(
        dir.path().join("history.db"),
    )
    .unwrap();
    let albums = [
        ("Popular", 2026, vec!["popular.flac"]),
        ("Recent", 1980, vec!["recent-a.flac", "recent-b.flac"]),
        ("Unplayed", 2027, vec!["unplayed.flac"]),
    ]
    .into_iter()
    .map(|(title, year, paths)| crate::library::Album {
        title: title.into(),
        year: Some(year),
        tracks: paths
            .into_iter()
            .map(|path| crate::library::Track {
                path: PathBuf::from(path),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    })
    .collect::<Vec<_>>();
    let db = library.get_database_mut().unwrap();
    db.save_albums(&albums).unwrap();
    for (path, timestamp) in [
        ("popular.flac", 100),
        ("popular.flac", 110),
        ("popular.flac", 120),
        ("recent-a.flac", 90),
        ("recent-b.flac", 200),
    ] {
        db.conn.execute("INSERT INTO play_history (track_path, album_id, played_at, duration_played_secs) SELECT path, album_id, ?2, 30 FROM tracks WHERE path = ?1", rusqlite::params![path, timestamp]).unwrap();
    }
    library.load_from_database().unwrap();
    let titles = |library: &crate::library::MusicLibrary| {
        library
            .recently_played_albums()
            .iter()
            .map(|a| a.title.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(titles(&library), ["Recent", "Popular"]);
    assert!(!library.record_play(Path::new("unplayed.flac"), 29).unwrap());
    assert_eq!(titles(&library), ["Recent", "Popular"]);
    assert!(library.record_play(Path::new("unplayed.flac"), 30).unwrap());
    assert_eq!(titles(&library), ["Unplayed", "Recent", "Popular"]);
    assert_eq!(
        library
            .albums
            .iter()
            .find(|a| a.title == "Unplayed")
            .unwrap()
            .play_count,
        1
    );
    library.load_from_database().unwrap();
    assert_eq!(titles(&library), ["Unplayed", "Recent", "Popular"]);
    assert_eq!(
        library
            .get_database()
            .unwrap()
            .get_track_play_count(Path::new("unplayed.flac"))
            .unwrap(),
        1
    );
}

fn fresh_config_test_dir(name: &str) -> std::path::PathBuf {
    let test_dir = crate::config::test_config_dir().join(name);
    std::fs::remove_dir_all(&test_dir).ok();
    std::fs::create_dir_all(&test_dir).unwrap();
    test_dir
}

#[test]
fn test_backup_existing_database_creates_backup_file() {
    let test_dir = fresh_config_test_dir("test_backup");

    let db_path = test_dir.join("music.db");
    std::fs::write(&db_path, b"test").unwrap();

    backup_existing_database(&db_path).unwrap();

    let mut backups = Vec::new();
    for entry in std::fs::read_dir(&test_dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if name.starts_with("music-") && name.ends_with(".sqlite") {
            backups.push(name);
        }
    }

    assert_eq!(backups.len(), 1);

    // Cleanup
    std::fs::remove_dir_all(&test_dir).ok();
}

#[test]
fn test_prune_old_backups_keeps_at_least_three_versions() {
    let test_dir = fresh_config_test_dir("test_prune");

    // Create 5 backups with identical sizes and no age buckets.
    let ts = [
        "20250101-010000",
        "20250101-020000",
        "20250101-030000",
        "20250101-040000",
        "20250101-050000",
    ];

    for t in &ts {
        let path = test_dir.join(format!("music-{}.sqlite", t));
        std::fs::write(path, b"test").unwrap();
    }

    prune_old_backups(&test_dir).unwrap();

    let mut remaining = Vec::new();
    for entry in std::fs::read_dir(&test_dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if name.starts_with("music-") && name.ends_with(".sqlite") {
            remaining.push(name);
        }
    }

    // Only 3 backups for that day should remain
    assert_eq!(remaining.len(), 3);

    // Cleanup
    std::fs::remove_dir_all(&test_dir).ok();
}

#[test]
fn test_prune_old_backups_keeps_previous_weekly_and_monthly_distinct_sizes() {
    let test_dir = fresh_config_test_dir("test_prune_retention_slots");

    let backups = [
        ("20250201-010000", b"old".as_slice()),
        ("20250301-010000", b"monthly".as_slice()),
        ("20250324-010000", b"week-size".as_slice()),
        ("20250331-010000", b"latest".as_slice()),
        // Same size as the newest backup; this should be removed instead of
        // creating a fourth retained version.
        ("20250331-020000", b"other".as_slice()),
    ];

    for (timestamp, contents) in backups {
        std::fs::write(test_dir.join(format!("music-{timestamp}.sqlite")), contents).unwrap();
    }

    prune_old_backups(&test_dir).unwrap();

    let mut remaining: Vec<_> = std::fs::read_dir(&test_dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().into_string().unwrap())
        .filter(|name| name.starts_with("music-") && name.ends_with(".sqlite"))
        .collect();
    remaining.sort();

    assert_eq!(
        remaining,
        vec![
            "music-20250301-010000.sqlite",
            "music-20250324-010000.sqlite",
            "music-20250331-020000.sqlite",
        ]
    );

    std::fs::remove_dir_all(&test_dir).ok();
}

#[test]
fn test_sha256_of_file() {
    let dir = std::env::temp_dir().join("sotf_test_sha256");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test.bin");
    std::fs::write(&path, b"hello world").unwrap();

    let hash = sha256_of_file(&path).unwrap();
    // SHA-256 of "hello world" is
    // b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9
    assert_eq!(
        hash,
        [
            0xb9, 0x4d, 0x27, 0xb9, 0x93, 0x4d, 0x3e, 0x08, 0xa5, 0x2e, 0x52, 0xd7, 0xda, 0x7d,
            0xab, 0xfa, 0xc4, 0x84, 0xef, 0xe3, 0x7a, 0x53, 0x80, 0xee, 0x90, 0x88, 0xf7, 0xac,
            0xe2, 0xef, 0xcd, 0xe9
        ]
    );

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_backup_skips_duplicate() {
    let test_dir = fresh_config_test_dir("test_backup_dedup");

    let db_path = test_dir.join("music.db");
    std::fs::write(&db_path, b"unchanged content").unwrap();

    // First backup should create a file
    backup_existing_database(&db_path).unwrap();
    let count_after_first = count_backups(&test_dir);
    assert_eq!(count_after_first, 1);

    // Second backup with same content should NOT create another file
    // Sleep 1 second so timestamp would differ
    std::thread::sleep(std::time::Duration::from_secs(1));
    backup_existing_database(&db_path).unwrap();
    let count_after_second = count_backups(&test_dir);
    assert_eq!(count_after_second, 1, "duplicate backup should be skipped");

    // Modify the database — next backup SHOULD create a new file
    std::fs::write(&db_path, b"modified content").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(1));
    backup_existing_database(&db_path).unwrap();
    let count_after_third = count_backups(&test_dir);
    assert_eq!(
        count_after_third, 2,
        "changed database should produce a new backup"
    );

    // Cleanup
    std::fs::remove_dir_all(&test_dir).ok();
}

#[test]
fn test_remove_directory_cleans_up_albums() {
    let dir = std::env::temp_dir().join("sotf_test_remove_dir_cleanup");
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("test.sqlite");

    // Clean up any previous run
    let _ = std::fs::remove_file(&db_path);

    let mut db = MusicDatabase::open_for_testing(&db_path).unwrap();

    // Create an album with one track in /music/dir1
    let albums = vec![crate::library::Album {
        title: "Test Album".to_string(),
        tracks: vec![crate::library::Track {
            path: PathBuf::from("/music/dir1/track1.flac"),
            title: Some("Track 1".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    }];

    db.save_albums(&albums).unwrap();

    // Verify album exists
    let loaded = db.load_library().unwrap();
    assert_eq!(loaded.len(), 1, "should have 1 album after save");
    assert_eq!(loaded[0].tracks.len(), 1);

    // Remove the directory
    let removed = db
        .remove_tracks_from_directory(Path::new("/music/dir1"))
        .unwrap();
    assert_eq!(removed, 1, "should have removed 1 track");

    // Verify database is empty
    let loaded = db.load_library().unwrap();
    assert_eq!(
        loaded.len(),
        0,
        "should have 0 albums after removing the only directory"
    );

    // Cleanup
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn federation_merge_attaches_remote_source_to_matching_local_track_and_unmerges_cleanly() {
    let dir = std::env::temp_dir().join("sotf_test_federation_smart_merge");
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("test.sqlite");
    let mut db = MusicDatabase::open_for_testing(&db_path).unwrap();

    db.save_albums(&[crate::library::Album {
        title: "Kind of Blue".to_string(),
        tracks: vec![crate::library::Track {
            path: PathBuf::from("/music/kind-of-blue/01-so-what.flac"),
            title: Some("So What".to_string()),
            artist: Some("Miles Davis".to_string()),
            album_artist: Some("Miles Davis".to_string()),
            track_number: Some(1),
            disc_number: Some(1),
            ..Default::default()
        }],
        ..Default::default()
    }])
    .unwrap();

    let source = FederationSourceEntry {
        source_id: "peer:studio".to_string(),
        display_name: "Studio".to_string(),
        priority: 10,
        is_enabled: true,
        connection: SourceConnectionConfig::Peer {
            host: "studio.local".to_string(),
            port: 8732,
            accepted_fingerprint: None,
            auth_token: None,
        },
        is_available: Some(true),
    };
    db.save_federation_source(&source).unwrap();

    let remote_album = ProviderAlbum {
        external_id: "album-remote".to_string(),
        title: "Kind of Blue".to_string(),
        artist: "Miles Davis".to_string(),
        year: Some(1959),
        album_art_url: None,
        tracks: vec![ProviderTrack {
            external_id: "track-remote".to_string(),
            title: "So What".to_string(),
            artist: Some("Miles Davis".to_string()),
            album_artist: Some("Miles Davis".to_string()),
            track_number: Some(1),
            disc_number: Some(1),
            duration_secs: Some(545.0),
            genre: None,
            composer: None,
            channels: Some(2),
            sample_rate: Some(44_100),
            bit_depth: Some(16),
            audio_source: AudioSource::Url {
                url: "http://studio.local:8732/api/v1/media/track-remote?token=redacted"
                    .to_string(),
                format_hint: Some("flac".to_string()),
                seekable: true,
            },
        }],
    };

    let album_id = db
        .merge_federation_album(&source.source_id, &remote_album)
        .unwrap();
    db.merge_federation_track(&source.source_id, album_id, &remote_album.tracks[0])
        .unwrap();

    let loaded = db.load_library().unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].tracks.len(), 1);
    assert_eq!(
        loaded[0].tracks[0].path,
        PathBuf::from("/music/kind-of-blue/01-so-what.flac")
    );
    assert!(loaded[0].tracks[0].source.is_none());

    let (removed_tracks, removed_albums) = db.unmerge_federation_source(&source.source_id).unwrap();
    assert_eq!(removed_tracks, 0);
    assert_eq!(removed_albums, 0);

    let loaded = db.load_library().unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].tracks.len(), 1);
    assert_eq!(
        loaded[0].tracks[0].audio_source(),
        AudioSource::File(PathBuf::from("/music/kind-of-blue/01-so-what.flac"))
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// Build a database file whose schema is exactly at `upto`, using the real
/// migration definitions, and seed it with one album and one track that must
/// survive a later upgrade.
fn build_fixture_at_version(dir: &Path, name: &str, upto: i64) -> PathBuf {
    let path = dir.join(name);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute(
        "CREATE TABLE schema_version (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL,
            description TEXT NOT NULL
        )",
        [],
    )
    .unwrap();
    let db = MusicDatabase { conn };
    let migrations = super::schema::get_migrations(&db);
    for version in 1..=upto {
        let migration = migrations.get(&version).unwrap();
        (migration.apply)(&db).unwrap();
        db.update_schema_version(version, migration.description)
            .unwrap();
    }
    db.conn
        .execute(
            "INSERT INTO albums (artist, title, year, created_at, updated_at)
             VALUES ('Fixture Artist', 'Fixture Album', 2001, 100, 100)",
            [],
        )
        .unwrap();
    db.conn
        .execute(
            "INSERT INTO tracks (album_id, path, title, file_mtime, scanned_at, created_at, updated_at)
             VALUES (1, '/music/fixture/track1.flac', 'Fixture Track', 100, 100, 100, 100)",
            [],
        )
        .unwrap();
    path
}

fn assert_upgraded_to_latest(db: &MusicDatabase) {
    let history = db.get_migration_history().unwrap();
    assert_eq!(
        history.last().map(|(version, _, _)| *version),
        Some(24),
        "schema should be at latest version 24, history: {history:?}"
    );
    let loaded = db.load_library().unwrap();
    assert_eq!(loaded.len(), 1, "seeded album must survive upgrade");
    assert_eq!(loaded[0].title, "Fixture Album");
    assert_eq!(loaded[0].tracks.len(), 1);
    assert_eq!(
        loaded[0].tracks[0].path,
        PathBuf::from("/music/fixture/track1.flac")
    );
    // Columns and objects added by later migrations must exist after upgrade.
    db.conn
        .prepare("SELECT uuid, is_favorite, edition FROM albums LIMIT 0")
        .unwrap();
    db.conn
        .prepare("SELECT replay_gain_error, waveform_error, bliss_error FROM tracks LIMIT 0")
        .unwrap();
    db.conn
        .prepare("SELECT is_available FROM library_sources LIMIT 0")
        .unwrap();
    db.conn
        .prepare("SELECT channel_label FROM library_fts LIMIT 0")
        .unwrap();
}

#[test]
fn migration_upgrade_from_v1_preserves_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = build_fixture_at_version(dir.path(), "v1.db", 1);
    let db = MusicDatabase::open_for_testing(&path).unwrap();
    assert_upgraded_to_latest(&db);
    // Reopening an up-to-date database must be a no-op.
    drop(db);
    let reopened = MusicDatabase::open_for_testing(&path).unwrap();
    assert_upgraded_to_latest(&reopened);
}

#[test]
fn migration_upgrade_from_v12_preserves_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = build_fixture_at_version(dir.path(), "v12.db", 12);
    let db = MusicDatabase::open_for_testing(&path).unwrap();
    assert_upgraded_to_latest(&db);
}

#[test]
fn migration_upgrade_from_v23_preserves_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = build_fixture_at_version(dir.path(), "v23.db", 23);
    let db = MusicDatabase::open_for_testing(&path).unwrap();
    assert_upgraded_to_latest(&db);
}

#[test]
fn migration_future_version_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("future.db");
    {
        let db = MusicDatabase::open_for_testing(&path).unwrap();
        db.conn
            .execute(
                "INSERT INTO schema_version (version, applied_at, description)
                 VALUES (25, 100, 'from the future')",
                [],
            )
            .unwrap();
    };
    let result = MusicDatabase::open_for_testing(&path);
    assert!(
        result.is_err(),
        "a database newer than this build supports must be rejected, not silently accepted"
    );
    // The stored version must be untouched by the rejected open.
    let conn = rusqlite::Connection::open(&path).unwrap();
    let max_version: i64 = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(max_version, 25);
}

#[test]
fn migration_garbage_file_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("garbage.db");
    std::fs::write(
        &path,
        b"this is not a sqlite database file at all, just junk bytes........",
    )
    .unwrap();
    assert!(
        MusicDatabase::open_for_testing(&path).is_err(),
        "a corrupt/non-database file must error instead of being treated as fresh"
    );
}

#[test]
fn migration_truncated_file_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = build_fixture_at_version(dir.path(), "truncated.db", 24);
    let bytes = std::fs::read(&path).unwrap();
    assert!(
        bytes.len() > 200,
        "fixture should be larger than the cut point"
    );
    std::fs::write(&path, &bytes[..200]).unwrap();
    let _ = std::fs::remove_file(dir.path().join("truncated.db-wal"));
    let _ = std::fs::remove_file(dir.path().join("truncated.db-shm"));
    assert!(
        MusicDatabase::open_for_testing(&path).is_err(),
        "a truncated database must error instead of being treated as fresh"
    );
}

#[test]
fn migration_reapplying_problem_migrations_is_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idempotent.db");
    let mut db = MusicDatabase::open_for_testing(&path).unwrap();
    db.save_albums(&[crate::library::Album {
        title: "Idempotent Album".to_string(),
        tracks: vec![crate::library::Track {
            path: PathBuf::from("/music/idempotent/track1.flac"),
            title: Some("Idempotent Track".to_string()),
            ..Default::default()
        }],
        ..Default::default()
    }])
    .unwrap();
    db.sync_fts_index().unwrap();
    let fts_count = |db: &MusicDatabase| -> i64 {
        db.conn
            .query_row("SELECT COUNT(*) FROM library_fts", [], |row| row.get(0))
            .unwrap()
    };
    let before = fts_count(&db);
    assert_eq!(before, 1);

    let migrations = super::schema::get_migrations(&db);
    // v3 re-populates the FTS index; it must not duplicate rows on a re-run
    // (a crash after the DDL but before the version row used to re-run it).
    (migrations.get(&3).unwrap().apply)(&db).unwrap();
    assert_eq!(
        fts_count(&db),
        before,
        "v3 re-apply must not duplicate FTS rows"
    );
    // v17, v19, and v20 add columns unconditionally; re-applying must not fail.
    for version in [17, 19, 20] {
        (migrations.get(&version).unwrap().apply)(&db)
            .unwrap_or_else(|e| panic!("migration {version} must be idempotent: {e}"));
    }
}

#[test]
fn migration_failure_rolls_back_and_keeps_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = build_fixture_at_version(dir.path(), "rollback.db", 22);
    // Break migration 23 midway: it drops and recreates library_fts and its
    // triggers before creating a trigger on tracks, which no longer exists.
    // (Dropping tracks also drops its three triggers immediately; only
    // albums_au remains before the migration runs.)
    let triggers_before: i64 = {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute("DROP TABLE tracks", []).unwrap();
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND name IN ('tracks_ai', 'tracks_ad', 'tracks_au', 'albums_au')",
            [],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(
        triggers_before, 1,
        "only albums_au should remain after dropping tracks"
    );
    let result = MusicDatabase::open_for_testing(&path);
    assert!(
        result.is_err(),
        "migration 23 must fail without a tracks table"
    );

    let conn = rusqlite::Connection::open(&path).unwrap();
    let max_version: i64 = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(
        max_version, 22,
        "failed migration must not record version 23"
    );
    let fts_tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'library_fts'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(fts_tables, 1, "rollback must restore the dropped FTS table");
    let fts_triggers: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND name IN ('tracks_ai', 'tracks_ad', 'tracks_au', 'albums_au')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        fts_triggers, triggers_before,
        "rollback must restore the FTS triggers migration 23 dropped before failing"
    );
}

#[cfg(unix)]
#[test]
fn open_enforces_owner_only_permissions_on_database_file() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("music.db");
    let _db = MusicDatabase::open_for_testing(&path).unwrap();

    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(
        mode, 0o600,
        "music.db stores federation credentials and must be owner-only"
    );
}

fn count_backups(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().into_string().unwrap_or_default();
            name.starts_with("music-") && name.ends_with(".sqlite")
        })
        .count()
}
