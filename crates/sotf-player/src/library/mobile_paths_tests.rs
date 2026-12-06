use super::MusicLibrary;
use rusqlite::{Connection, params};
use std::path::PathBuf;

const OLD: &str =
    "/var/mobile/Containers/Data/Application/11111111-1111-1111-1111-111111111111/Documents/Music";
const CURRENT: &str = "/private/var/mobile/Containers/Data/Application/22222222-2222-2222-2222-222222222222/Documents/Music";

fn setup() -> (tempfile::TempDir, MusicLibrary) {
    let temp = tempfile::tempdir().unwrap();
    let library =
        MusicLibrary::with_custom_database_for_testing(temp.path().join("music.sqlite")).unwrap();
    (temp, library)
}

fn insert_album_and_track(conn: &Connection, id: i64, path: &str) {
    conn.execute("INSERT INTO albums (id, artist, title, album_art_path, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 1, 1)", params![id, format!("artist{id}"), format!("album{id}"), format!("{OLD}/cover.jpg")]).unwrap();
    conn.execute("INSERT INTO tracks (id, album_id, path, title, file_mtime, scanned_at, created_at, updated_at) VALUES (?1, ?1, ?2, 'track', 1, 1, 1, 1)", params![id, path]).unwrap();
    conn.execute(
        "UPDATE tracks SET uuid = ?1 WHERE id = ?2",
        params![format!("stable-{id}"), id],
    )
    .unwrap();
}

#[test]
fn mobile_relocation_rebases_database_and_loaded_library_atomically() {
    let (_temp, mut library) = setup();
    let old_track = format!("{OLD}/album/song.flac");
    let new_track = format!("{CURRENT}/album/song.flac");
    let db = library.get_database().unwrap();
    let conn = &db.conn;
    insert_album_and_track(conn, 7, &old_track);
    conn.execute("INSERT INTO scan_history (directory, scanned_at, tracks_found, albums_found) VALUES (?1, 100, 1, 1)", [OLD]).unwrap();
    conn.execute("INSERT INTO scan_history (directory, scanned_at, tracks_found, albums_found) VALUES (?1, 200, 1, 1)", [CURRENT]).unwrap();
    conn.execute("INSERT INTO play_history (track_path, album_id, played_at, duration_played_secs) VALUES (?1, 7, 300, 60)", [&old_track]).unwrap();
    conn.execute(
        "INSERT INTO playlists (id, name, created_at, updated_at) VALUES (3, 'list', 1, 1)",
        [],
    )
    .unwrap();
    conn.execute("INSERT INTO playlist_tracks (id, playlist_id, track_path, position, added_at) VALUES (9, 3, ?1, 0, 1)", [&old_track]).unwrap();
    let source = serde_json::to_string(&sotf_audio::decoder::AudioSource::File(
        old_track.clone().into(),
    ))
    .unwrap();
    conn.execute("INSERT INTO track_sources (id, track_id, source_id, external_id, source_path, audio_source_json) VALUES (5, 7, (SELECT id FROM library_sources WHERE source_id='local'), ?1, ?1, ?2)", params![old_track, source]).unwrap();
    library.add_directory(OLD.into()).unwrap();
    library.add_directory(CURRENT.into()).unwrap();
    library.add_directory("/outside/music".into()).unwrap();
    library.load_from_database().unwrap();
    library.albums[0].tracks[0].source = Some(sotf_audio::decoder::AudioSource::File(
        old_track.clone().into(),
    ));
    assert!(library.set_mobile_music_directory(CURRENT.into()).unwrap());
    assert_eq!(
        library
            .directories
            .iter()
            .filter(|dir| dir.path == PathBuf::from(CURRENT))
            .count(),
        1
    );
    assert!(
        library
            .directories
            .iter()
            .any(|dir| dir.path == PathBuf::from("/outside/music"))
    );
    assert_eq!(library.albums[0].id, Some(7));
    assert_eq!(
        library.albums[0].tracks[0].uuid.as_deref(),
        Some("stable-7")
    );
    assert_eq!(library.albums[0].tracks[0].path, PathBuf::from(&new_track));
    assert_eq!(
        library.albums[0].tracks[0].source,
        Some(sotf_audio::decoder::AudioSource::File(
            new_track.clone().into()
        ))
    );
    assert_eq!(
        library.albums[0].album_art_path,
        Some(PathBuf::from(format!("{CURRENT}/cover.jpg")))
    );
    let conn = &library.get_database().unwrap().conn;
    for (table, column, id) in [
        ("tracks", "path", 7),
        ("play_history", "track_path", 1),
        ("playlist_tracks", "track_path", 9),
        ("track_sources", "source_path", 5),
        ("track_sources", "external_id", 5),
    ] {
        let value: String = conn
            .query_row(
                &format!("SELECT {column} FROM {table} WHERE id = ?1"),
                [id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(value, new_track, "{table}.{column}");
    }
    let scanned: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM scan_history WHERE directory = ?1",
            [CURRENT],
            |row| row.get(0),
        )
        .unwrap();
    let scan_rows: Vec<(i64, String)> = conn
        .prepare("SELECT id, directory FROM scan_history ORDER BY id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(scanned, 2, "{scan_rows:?}");
    let indexed: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM library_fts WHERE track_path = ?1",
            [&new_track],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(indexed, 1);
    assert!(!library.set_mobile_music_directory(CURRENT.into()).unwrap());
    assert_eq!(
        library
            .directories
            .iter()
            .filter(|dir| dir.path == PathBuf::from(CURRENT))
            .count(),
        1
    );
    library.load_from_database().unwrap();
    assert_eq!(library.albums[0].tracks[0].path, PathBuf::from(new_track));
}

#[test]
fn mobile_relocation_conflict_rolls_back_everything() {
    let (_temp, mut library) = setup();
    let old_track = format!("{OLD}/song.flac");
    let new_track = format!("{CURRENT}/song.flac");
    let conn = &library.get_database().unwrap().conn;
    insert_album_and_track(conn, 1, &old_track);
    insert_album_and_track(conn, 2, &new_track);
    conn.execute("INSERT INTO scan_history (directory, scanned_at, tracks_found, albums_found) VALUES (?1, 100, 1, 1)", [OLD]).unwrap();
    library.add_directory(OLD.into()).unwrap();
    library.load_from_database().unwrap();
    assert!(library.set_mobile_music_directory(CURRENT.into()).is_err());
    assert_eq!(library.directories[0].path, PathBuf::from(OLD));
    let conn = &library.get_database().unwrap().conn;
    let paths: Vec<String> = conn
        .prepare("SELECT path FROM tracks ORDER BY id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(paths, [old_track, new_track]);
    let directory: String = conn
        .query_row("SELECT directory FROM scan_history", [], |row| row.get(0))
        .unwrap();
    assert_eq!(directory, OLD);
}

#[test]
fn playlist_conflict_rolls_back_prior_track_and_art_updates() {
    let (_temp, mut library) = setup();
    let old_track = format!("{OLD}/song.flac");
    let new_track = format!("{CURRENT}/song.flac");
    let conn = &library.get_database().unwrap().conn;
    insert_album_and_track(conn, 1, &old_track);
    conn.execute(
        "INSERT INTO playlists (id, name, created_at, updated_at) VALUES (3, 'list', 1, 1)",
        [],
    )
    .unwrap();
    conn.execute("INSERT INTO playlist_tracks (id, playlist_id, track_path, position, added_at) VALUES (8, 3, ?1, 0, 1)", [&old_track]).unwrap();
    conn.execute("INSERT INTO playlist_tracks (id, playlist_id, track_path, position, added_at) VALUES (9, 3, ?1, 1, 1)", [&new_track]).unwrap();
    library.add_directory(OLD.into()).unwrap();
    assert!(library.set_mobile_music_directory(CURRENT.into()).is_err());
    let conn = &library.get_database().unwrap().conn;
    let track: String = conn
        .query_row("SELECT path FROM tracks WHERE id = 1", [], |row| row.get(0))
        .unwrap();
    let art: String = conn
        .query_row(
            "SELECT album_art_path FROM albums WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(track, old_track);
    assert_eq!(art, format!("{OLD}/cover.jpg"));
    assert_eq!(library.directories[0].path, PathBuf::from(OLD));
}

#[test]
fn mobile_relocation_rejects_ambiguous_roots_and_preserves_unrelated_paths() {
    let (_temp, mut library) = setup();
    library
        .add_directory("/Volumes/Other/Music".into())
        .unwrap();
    assert!(
        library
            .set_mobile_music_directory("/Volumes/Other/Music".into())
            .is_err()
    );
    assert_eq!(
        library.directories[0].path,
        PathBuf::from("/Volumes/Other/Music")
    );
    library.set_mobile_music_directory(CURRENT.into()).unwrap();
    assert!(
        library
            .directories
            .iter()
            .any(|directory| directory.path == PathBuf::from("/Volumes/Other/Music"))
    );
}

#[test]
fn simulator_roots_require_a_real_container_shape() {
    let old = "/Users/pierre/Library/Developer/CoreSimulator/Devices/AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA/data/Containers/Data/Application/11111111-1111-1111-1111-111111111111/Documents/Music";
    let new = "/Users/pierre/Library/Developer/CoreSimulator/Devices/AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA/data/Containers/Data/Application/22222222-2222-2222-2222-222222222222/Documents/Music";
    let mut library = MusicLibrary::new();
    library.add_directory(old.into()).unwrap();
    library.set_mobile_music_directory(new.into()).unwrap();
    assert_eq!(library.directories.len(), 1);
    assert_eq!(library.directories[0].path, PathBuf::from(new));
    assert!(library.set_mobile_music_directory("/tmp/Containers/Data/Application/22222222-2222-2222-2222-222222222222/Documents/Music".into()).is_err());
    let unrelated = "/Users/pierre/Library/Developer/CoreSimulator/Devices/BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB/data/Containers/Data/Application/11111111-1111-1111-1111-111111111111/Documents/Music";
    let mut other = MusicLibrary::new();
    other.add_directory(unrelated.into()).unwrap();
    other.set_mobile_music_directory(new.into()).unwrap();
    assert!(
        other
            .directories
            .iter()
            .any(|directory| directory.path == PathBuf::from(unrelated))
    );
}

#[test]
fn stale_simulator_root_can_scan_the_current_music_directory() {
    let temp = tempfile::tempdir().unwrap();
    let parent = temp.path().join("Library/Developer/CoreSimulator/Devices/AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA/data/Containers/Data/Application");
    let old = parent.join("11111111-1111-1111-1111-111111111111/Documents/Music");
    let current = parent.join("22222222-2222-2222-2222-222222222222/Documents/Music");
    std::fs::create_dir_all(&current).unwrap();
    let mut library =
        MusicLibrary::with_custom_database_for_testing(temp.path().join("scan.sqlite")).unwrap();
    library.add_directory(old).unwrap();
    assert!(library.set_mobile_music_directory(current.clone()).unwrap());
    library.scan_incremental(false).unwrap();
    assert_eq!(library.directories.len(), 1);
    assert_eq!(library.directories[0].path, current);
}
