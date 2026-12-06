use crate::database::MusicDatabase;
use sotf_federation::ProviderAlbum;
use std::sync::atomic::{AtomicBool, Ordering};

/// Result of a federation source scan.
#[derive(Debug, Clone)]
pub struct FederationScanResult {
    pub source_id: String,
    pub albums: usize,
    pub tracks: usize,
    pub error: Option<String>,
}

/// Progress callback invoked after each album is merged.
pub type ScanProgressFn = Box<dyn Fn(usize, usize) + Send>;

/// Merge fetched albums into the local database.
///
/// Opens a secondary DB connection, clears old data for this source,
/// then merges all albums and tracks. Calls `on_progress(albums_merged, tracks_merged)`
/// after each album. Checks `cancel` between albums.
pub fn merge_albums_to_db(
    source_id: &str,
    albums: &[ProviderAlbum],
    cancel: &AtomicBool,
    on_progress: Option<&ScanProgressFn>,
) -> FederationScanResult {
    let db = match MusicDatabase::default_path() {
        Some(path) => match MusicDatabase::open_secondary(&path) {
            Ok(db) => db,
            Err(e) => {
                return FederationScanResult {
                    source_id: source_id.to_string(),
                    albums: 0,
                    tracks: 0,
                    error: Some(format!("failed to open database: {e}")),
                };
            }
        },
        None => {
            return FederationScanResult {
                source_id: source_id.to_string(),
                albums: 0,
                tracks: 0,
                error: Some("no database path configured".to_string()),
            };
        }
    };

    merge_albums_into_db(&db, source_id, albums, cancel, on_progress)
}

/// Merge fetched albums into the provided database connection.
///
/// This is the core merge engine used by the sync scheduler and tests. It
/// atomically replaces the source snapshot while preserving other sources.
/// Cancellation or any database error leaves the previous snapshot intact.
pub fn merge_albums_into_db(
    db: &MusicDatabase,
    source_id: &str,
    albums: &[ProviderAlbum],
    cancel: &AtomicBool,
    on_progress: Option<&ScanProgressFn>,
) -> FederationScanResult {
    let failure = |error: String| FederationScanResult {
        source_id: source_id.to_string(),
        albums: 0,
        tracks: 0,
        error: Some(error),
    };
    if source_id == "local" {
        return failure("local library snapshots are owned by MusicLibrary".to_string());
    }
    if cancel.load(Ordering::Relaxed) {
        return failure("cancelled".to_string());
    }

    let transaction = match db.conn.unchecked_transaction() {
        Ok(transaction) => transaction,
        Err(error) => return failure(format!("begin federation refresh: {error}")),
    };
    match db.get_federation_source_db_id(source_id) {
        Ok(Some(_)) => {}
        Ok(None) => return failure(format!("source not found: {source_id}")),
        Err(error) => return failure(error),
    }
    if let Err(error) = db.unmerge_federation_source(source_id) {
        return failure(format!("unmerge previous source data: {error}"));
    }

    let mut album_count = 0;
    let mut track_count = 0;
    for album in albums {
        if cancel.load(Ordering::Relaxed) {
            return failure("cancelled".to_string());
        }
        let album_id = match db.merge_federation_album(source_id, album) {
            Ok(id) => id,
            Err(error) => return failure(format!("merge album '{}': {error}", album.title)),
        };
        album_count += 1;
        for track in &album.tracks {
            if cancel.load(Ordering::Relaxed) {
                return failure("cancelled".to_string());
            }
            if let Err(error) = db.merge_federation_track(source_id, album_id, track) {
                return failure(format!("merge track '{}': {error}", track.title));
            }
            track_count += 1;
        }
        if let Some(callback) = on_progress {
            callback(album_count, track_count);
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return failure("cancelled".to_string());
    }
    if let Err(error) = transaction.commit() {
        return failure(format!("commit federation refresh: {error}"));
    }
    FederationScanResult {
        source_id: source_id.to_string(),
        albums: album_count,
        tracks: track_count,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::federation_config::{FederationSourceEntry, SourceConnectionConfig};
    use sotf_audio::decoder::AudioSource;
    use sotf_federation::ProviderTrack;

    fn source() -> FederationSourceEntry {
        FederationSourceEntry {
            source_id: "peer:studio".to_string(),
            display_name: "Studio".to_string(),
            priority: 0,
            is_enabled: true,
            connection: SourceConnectionConfig::Peer {
                host: "studio.local".to_string(),
                port: 8732,
                accepted_fingerprint: None,
                auth_token: Some("secret".to_string()),
            },
            is_available: None,
        }
    }

    fn album(track_ids: &[&str]) -> ProviderAlbum {
        ProviderAlbum {
            external_id: "album-1".to_string(),
            title: "Remote Album".to_string(),
            artist: "Remote Artist".to_string(),
            year: Some(2026),
            album_art_url: None,
            tracks: track_ids
                .iter()
                .enumerate()
                .map(|(index, id)| ProviderTrack {
                    external_id: (*id).to_string(),
                    title: format!("Track {}", index + 1),
                    artist: Some("Remote Artist".to_string()),
                    album_artist: Some("Remote Artist".to_string()),
                    track_number: Some((index + 1) as u32),
                    disc_number: Some(1),
                    duration_secs: Some(60.0),
                    genre: None,
                    composer: None,
                    channels: Some(2),
                    sample_rate: Some(44_100),
                    bit_depth: Some(16),
                    audio_source: AudioSource::Url {
                        url: format!("https://studio.local/media/{id}"),
                        format_hint: Some("flac".to_string()),
                        seekable: true,
                    },
                })
                .collect(),
        }
    }

    #[test]
    fn merge_albums_into_db_full_refresh_removes_stale_synthetic_tracks() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&db_path).unwrap();
        let source = source();
        db.save_federation_source(&source).unwrap();
        let cancel = AtomicBool::new(false);

        let first =
            merge_albums_into_db(&db, &source.source_id, &[album(&["a", "b"])], &cancel, None);
        assert!(first.error.is_none(), "{first:?}");
        assert_eq!(first.tracks, 2);
        assert_eq!(db.load_library().unwrap()[0].tracks.len(), 2);

        let second = merge_albums_into_db(&db, &source.source_id, &[album(&["a"])], &cancel, None);
        assert!(second.error.is_none(), "{second:?}");
        assert_eq!(second.tracks, 1);
        let library = db.load_library().unwrap();
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].tracks.len(), 1);
        assert_eq!(library[0].tracks[0].title.as_deref(), Some("Track 1"));
    }

    #[test]
    fn merge_albums_into_db_cancelled_before_refresh_preserves_existing_tracks() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&db_path).unwrap();
        let source = source();
        db.save_federation_source(&source).unwrap();
        let cancel = AtomicBool::new(false);

        let first =
            merge_albums_into_db(&db, &source.source_id, &[album(&["a", "b"])], &cancel, None);
        assert!(first.error.is_none(), "{first:?}");
        assert_eq!(db.load_library().unwrap()[0].tracks.len(), 2);

        cancel.store(true, Ordering::Relaxed);
        let cancelled =
            merge_albums_into_db(&db, &source.source_id, &[album(&["a"])], &cancel, None);

        assert_eq!(cancelled.error.as_deref(), Some("cancelled"));
        let library = db.load_library().unwrap();
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].tracks.len(), 2);
    }

    #[test]
    fn merge_albums_into_db_merges_service_stream_tracks() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&db_path).unwrap();

        let source = FederationSourceEntry {
            source_id: "tidal:account".to_string(),
            display_name: "Tidal".to_string(),
            priority: 0,
            is_enabled: true,
            connection: SourceConnectionConfig::Tidal {
                access_token: "token".to_string(),
                client_id: "client".to_string(),
                refresh_token: "refresh".to_string(),
                quality: "LOSSLESS".to_string(),
                country_code: "US".to_string(),
            },
            is_available: None,
        };
        db.save_federation_source(&source).unwrap();
        let cancel = AtomicBool::new(false);

        let tidal_album = ProviderAlbum {
            external_id: "7".to_string(),
            title: "The Wall".to_string(),
            artist: "Pink Floyd".to_string(),
            year: Some(1979),
            album_art_url: Some("https://resources.tidal.com/images/ab/640x640.jpg".to_string()),
            tracks: vec![ProviderTrack {
                external_id: "101".to_string(),
                title: "In the Flesh?".to_string(),
                artist: Some("Pink Floyd".to_string()),
                album_artist: Some("Pink Floyd".to_string()),
                track_number: Some(1),
                disc_number: None,
                duration_secs: Some(200.0),
                genre: None,
                composer: None,
                channels: None,
                sample_rate: None,
                bit_depth: None,
                audio_source: AudioSource::ServiceStream {
                    service: sotf_audio::decoder::ServiceId::Tidal,
                    track_id: "101".to_string(),
                },
            }],
        };

        let result = merge_albums_into_db(&db, &source.source_id, &[tidal_album], &cancel, None);
        assert!(result.error.is_none(), "{result:?}");
        assert_eq!(result.albums, 1);
        assert_eq!(result.tracks, 1);
        let library = db.load_library().unwrap();
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].title, "The Wall");
        assert_eq!(library[0].tracks.len(), 1);
    }
    #[test]
    fn cancellation_during_refresh_preserves_persisted_snapshot() {
        use std::sync::Arc;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&path).unwrap();
        let source = source();
        db.save_federation_source(&source).unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let old = album(&["old-a", "old-b"]);
        assert!(
            merge_albums_into_db(&db, &source.source_id, &[old], &cancel, None)
                .error
                .is_none()
        );
        let mut next = album(&["new-b"]);
        next.external_id = "album-2".to_string();
        next.title = "Another Album".to_string();
        let flag = Arc::clone(&cancel);
        let progress: ScanProgressFn = Box::new(move |_, _| flag.store(true, Ordering::Relaxed));
        let result = merge_albums_into_db(
            &db,
            &source.source_id,
            &[album(&["new-a"]), next],
            &cancel,
            Some(&progress),
        );
        assert_eq!(result.error.as_deref(), Some("cancelled"));
        drop(db);
        let reopened = MusicDatabase::open_for_testing(&path).unwrap();
        let library = reopened.load_library().unwrap();
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].tracks.len(), 2);
    }

    #[test]
    fn deleting_source_removes_only_its_exclusive_tracks_and_readding_resyncs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&path).unwrap();
        let first = source();
        let mut second = source();
        second.source_id = "peer:other".into();
        db.save_federation_source(&first).unwrap();
        db.save_federation_source(&second).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(
            merge_albums_into_db(&db, &first.source_id, &[album(&["a", "b"])], &cancel, None)
                .error
                .is_none()
        );
        let mut other_album = album(&["c"]);
        other_album.external_id = "other-album".into();
        other_album.title = "Other Album".into();
        assert!(
            merge_albums_into_db(&db, &second.source_id, &[other_album], &cancel, None)
                .error
                .is_none()
        );
        assert!(db.delete_federation_source(&first.source_id).unwrap());
        drop(db);
        let reopened = MusicDatabase::open_for_testing(&path).unwrap();
        let library = reopened.load_library().unwrap();
        assert_eq!(library.len(), 1, "{library:?}");
        assert_eq!(library[0].title, "Other Album");
        reopened.save_federation_source(&first).unwrap();
        assert!(
            merge_albums_into_db(&reopened, &first.source_id, &[album(&["a"])], &cancel, None)
                .error
                .is_none()
        );
        assert_eq!(reopened.load_library().unwrap().len(), 2);
    }
    #[test]
    fn local_scan_preserves_remote_tracks_through_restart() {
        let dir = tempfile::tempdir().unwrap();
        let music = dir.path().join("music");
        std::fs::create_dir(&music).unwrap();
        let wav_path = music.join("local.wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&wav_path, spec).unwrap();
        for _ in 0..128 {
            writer.write_sample(0_i16).unwrap();
        }
        writer.finalize().unwrap();
        let db_path = dir.path().join("music.sqlite");
        let mut library =
            crate::library::MusicLibrary::with_custom_database_for_testing(&db_path).unwrap();
        library.add_directory(music).unwrap();
        library.scan_incremental(false).unwrap();
        let db = library.get_database().unwrap();
        let source = source();
        db.save_federation_source(&source).unwrap();
        assert!(
            merge_albums_into_db(
                db,
                &source.source_id,
                &[album(&["remote"])],
                &AtomicBool::new(false),
                None
            )
            .error
            .is_none()
        );
        assert_eq!(
            db.load_library()
                .unwrap()
                .iter()
                .map(|a| a.tracks.len())
                .sum::<usize>(),
            2
        );
        library.scan_incremental(false).unwrap();
        library
            .get_database_mut()
            .unwrap()
            .clean_missing_files()
            .unwrap();
        drop(library);
        let db = MusicDatabase::open_for_testing(&db_path).unwrap();
        let loaded = db.load_library().unwrap();
        assert_eq!(
            loaded.iter().map(|a| a.tracks.len()).sum::<usize>(),
            2,
            "{loaded:?}"
        );
        assert!(
            loaded
                .iter()
                .flat_map(|a| &a.tracks)
                .any(|t| t.path == wav_path)
        );
        assert!(loaded.iter().any(|a| a.title == "Remote Album"));
    }
    #[test]
    fn failed_track_write_rolls_back_full_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&path).unwrap();
        let source = source();
        db.save_federation_source(&source).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(
            merge_albums_into_db(
                &db,
                &source.source_id,
                &[album(&["old-a", "old-b"])],
                &cancel,
                None
            )
            .error
            .is_none()
        );
        db.conn.execute_batch("CREATE TRIGGER fail_track_insert BEFORE INSERT ON track_sources BEGIN SELECT RAISE(ABORT, 'injected write failure'); END;").unwrap();
        let result =
            merge_albums_into_db(&db, &source.source_id, &[album(&["new"])], &cancel, None);
        assert!(
            result
                .error
                .as_deref()
                .is_some_and(|e| e.contains("injected write failure")),
            "{result:?}"
        );
        drop(db);
        let reopened = MusicDatabase::open_for_testing(&path).unwrap();
        let library = reopened.load_library().unwrap();
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].tracks.len(), 2);
    }
    #[test]
    fn federation_refresh_rejects_local_source() {
        let dir = tempfile::tempdir().unwrap();
        let db = MusicDatabase::open_for_testing(dir.path().join("music.sqlite")).unwrap();
        let result = merge_albums_into_db(&db, "local", &[], &AtomicBool::new(false), None);
        assert!(
            result
                .error
                .as_deref()
                .is_some_and(|error| error.contains("owned by MusicLibrary"))
        );
    }
    #[test]
    fn deleting_one_source_preserves_shared_track_and_other_source() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("music.sqlite");
        let db = MusicDatabase::open_for_testing(&path).unwrap();
        let first = source();
        let mut second = source();
        second.source_id = "peer:other".into();
        db.save_federation_source(&first).unwrap();
        db.save_federation_source(&second).unwrap();
        let cancel = AtomicBool::new(false);
        for source in [&first, &second] {
            assert!(
                merge_albums_into_db(&db, &source.source_id, &[album(&["shared"])], &cancel, None)
                    .error
                    .is_none()
            );
        }
        db.delete_federation_source(&first.source_id).unwrap();
        drop(db);
        let reopened = MusicDatabase::open_for_testing(&path).unwrap();
        let library = reopened.load_library().unwrap();
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].tracks.len(), 1);
        assert!(library[0].tracks[0].source.is_some());
        reopened
            .delete_federation_source(&second.source_id)
            .unwrap();
        assert!(reopened.load_library().unwrap().is_empty());
    }
    #[test]
    fn removed_source_cannot_commit_an_empty_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let db = MusicDatabase::open_for_testing(dir.path().join("music.sqlite")).unwrap();
        let result = merge_albums_into_db(&db, "peer:removed", &[], &AtomicBool::new(false), None);
        assert!(
            result
                .error
                .as_deref()
                .is_some_and(|error| error.contains("source not found"))
        );
    }
}
