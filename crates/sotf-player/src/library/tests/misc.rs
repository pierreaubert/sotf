use super::super::album::Album;
use super::super::album::extract_metadata;
use super::super::album::group_and_merge_albums;
use super::super::music_library::MusicLibrary;
use super::super::track::Track;
use std::io::Write;
use std::path::{Path, PathBuf};

fn write_minimal_wavpack_10ch(path: &Path) {
    const WAVPACK_MIN_CK_SIZE: u32 = 24;
    const FLOAT_DATA: u32 = 0x80;
    const INITIAL_BLOCK: u32 = 0x800;
    const FINAL_BLOCK: u32 = 0x1000;
    const SRATE_LSB: u32 = 23;
    const ID_CHANNEL_INFO: u8 = 0x0d;
    const ID_ODD_SIZE: u8 = 0x40;

    let body = [ID_CHANNEL_INFO | ID_ODD_SIZE, 3, 10, 0xff, 0x03, 0, 0, 0];
    let ck_size = WAVPACK_MIN_CK_SIZE + body.len() as u32;
    let flags = FLOAT_DATA | 3 | INITIAL_BLOCK | FINAL_BLOCK | (10 << SRATE_LSB);

    let mut file = std::fs::File::create(path).expect("create wavpack fixture");
    file.write_all(b"wvpk").unwrap();
    file.write_all(&ck_size.to_le_bytes()).unwrap();
    file.write_all(&0x410u16.to_le_bytes()).unwrap();
    file.write_all(&[0, 0]).unwrap();
    file.write_all(&1u32.to_le_bytes()).unwrap();
    file.write_all(&0u32.to_le_bytes()).unwrap();
    file.write_all(&1u32.to_le_bytes()).unwrap();
    file.write_all(&flags.to_le_bytes()).unwrap();
    file.write_all(&0u32.to_le_bytes()).unwrap();
    file.write_all(&body).unwrap();
}

#[test]
fn test_extract_wavpack_metadata_reports_multichannel_layout() {
    let temp = tempfile::NamedTempFile::with_suffix(".wv").unwrap();
    write_minimal_wavpack_10ch(temp.path());

    let metadata = extract_metadata(temp.path()).unwrap();

    assert_eq!(metadata.channels, Some(10));
    assert_eq!(metadata.sample_rate, Some(48_000));
    assert_eq!(metadata.bit_depth, Some(32));
}

#[test]
fn single_audio_file_preserves_format_metadata_without_scanning() {
    let file = tempfile::NamedTempFile::with_suffix(".wv").unwrap();
    write_minimal_wavpack_10ch(file.path());
    let album = Album::from_audio_file(file.path()).unwrap();
    assert_eq!(album.tracks.len(), 1);
    assert_eq!(album.tracks[0].path, file.path().canonicalize().unwrap());
    assert_eq!(album.tracks[0].channels, Some(10));
    assert_eq!(album.tracks[0].sample_rate, Some(48_000));
    assert_eq!(album.tracks[0].bit_depth, Some(32));
    let invalid = tempfile::NamedTempFile::with_suffix(".wav").unwrap();
    assert!(Album::from_audio_file(invalid.path()).is_err());
    assert!(Album::from_audio_file(file.path().parent().unwrap()).is_err());
}

#[cfg(feature = "iamf")]
#[test]
fn iamf_import_reports_unsupported_opus_and_accepts_pcm() {
    assert!(super::super::is::is_supported_audio_path(Path::new(
        "track.IAMF"
    )));
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../sotf-daw/crates/sotf-iamf/tests/data");
    let error = Album::from_audio_file(&fixtures.join("noise_3s_stereo_opus.iamf"))
        .expect_err("Opus must be rejected");
    assert!(
        error.contains("Opus") && error.contains("Convert"),
        "{error}"
    );
    let album = Album::from_audio_file(&fixtures.join("isolated_5p1_pcm.iamf"))
        .expect("LPCM IAMF should be imported");
    assert_eq!(album.tracks.len(), 1);
    assert!(album.tracks[0].channels.is_some());
    assert!(album.tracks[0].sample_rate.is_some());
}

/// Helper function to create a test track with just an artist
fn test_track_with_artist(artist: &str) -> Track {
    Track {
        path: PathBuf::from("/test/track.flac"),
        title: Some("Test Track".to_string()),
        artist: Some(artist.to_string()),
        track_number: Some(1),
        duration_secs: None,
        channels: None,
        sample_rate: None,
        bit_depth: None,
        replay_gain: None,
        replay_peak: None,
        album_gain: None,
        album_peak: None,
        waveform: None,
        genre: None,
        composer: None,
        disc_number: None,
        conductor: None,
        performer: None,
        isrc: None,
        album_artist: None,
        ensemble: None,
        edition: None,
        is_favorite: false,
        play_count: 0,
        source: None,
        uuid: None,
    }
}

#[test]
fn test_search_albums_in_memory() {
    let mut lib = MusicLibrary::new();

    // Add some test albums with tracks containing artist info
    lib.albums.push(Album {
        id: None,
        title: "The Dark Side of the Moon".to_string(),
        year: Some(1973),
        tracks: vec![test_track_with_artist("Pink Floyd")],
        album_art_path: None,
        album_art_thumbnail: None,
        play_count: 0,
        edition: None,
        dynamic_range: None,
        is_favorite: false,
        uuid: None,
    });

    lib.albums.push(Album {
        id: None,
        title: "Abbey Road".to_string(),
        year: Some(1969),
        tracks: vec![test_track_with_artist("The Beatles")],
        album_art_path: None,
        album_art_thumbnail: None,
        play_count: 0,
        edition: None,
        dynamic_range: None,
        is_favorite: false,
        uuid: None,
    });

    lib.albums.push(Album {
        id: None,
        title: "IV".to_string(),
        year: Some(1971),
        tracks: vec![test_track_with_artist("Led Zeppelin")],
        album_art_path: None,
        album_art_thumbnail: None,
        play_count: 0,
        edition: None,
        dynamic_range: None,
        is_favorite: false,
        uuid: None,
    });

    // Search by artist (case insensitive)
    let results = lib.search_albums("pink");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].artist(), "Pink Floyd");

    // Search by album title
    let results = lib.search_albums("abbey");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Abbey Road");

    // Search by partial match
    let results = lib.search_albums("ze");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].artist(), "Led Zeppelin");

    // Search with no results
    let results = lib.search_albums("nonexistent");
    assert_eq!(results.len(), 0);

    // Empty search should return all albums
    let results = lib.search_albums("");
    assert_eq!(results.len(), 3);
}

#[test]
fn test_search_albums_case_insensitive() {
    let mut lib = MusicLibrary::new();

    lib.albums.push(Album {
        id: None,
        title: "Master of Puppets".to_string(),
        year: Some(1986),
        tracks: vec![test_track_with_artist("Metallica")],
        album_art_path: None,
        album_art_thumbnail: None,
        play_count: 0,
        edition: None,
        dynamic_range: None,
        is_favorite: false,
        uuid: None,
    });

    // Test various case combinations
    assert_eq!(lib.search_albums("metallica").len(), 1);
    assert_eq!(lib.search_albums("METALLICA").len(), 1);
    assert_eq!(lib.search_albums("MeTaLLiCa").len(), 1);
    assert_eq!(lib.search_albums("master").len(), 1);
    assert_eq!(lib.search_albums("MASTER").len(), 1);
}

fn create_test_album(title: &str, artist: &str, disc: u32) -> Album {
    Album {
        id: Some(1),
        title: title.to_string(),
        year: Some(2024),
        tracks: vec![Track {
            path: std::path::PathBuf::from("test"),
            title: Some("Test Track".to_string()),
            artist: Some(artist.to_string()),
            album_artist: Some(artist.to_string()),
            track_number: Some(1),
            disc_number: Some(disc),
            duration_secs: Some(180),
            channels: Some(2),
            sample_rate: Some(44100),
            bit_depth: Some(16),
            genre: None,
            replay_gain: None,
            replay_peak: None,
            album_gain: None,
            album_peak: None,
            waveform: None,
            composer: None,
            conductor: None,
            performer: None,
            isrc: None,
            ensemble: None,
            edition: None,
            is_favorite: false,
            play_count: 0,
            source: None,
            uuid: None,
        }],
        album_art_path: None,
        album_art_thumbnail: None,
        play_count: 0,
        edition: None,
        dynamic_range: None,
        is_favorite: false,
        uuid: None,
    }
}

#[test]
fn test_album_grouping_regression() {
    // Test multi-disc album scenario: different disc numbers should merge
    let albums = [
        create_test_album("A Night On The Town", "Rod Stewart", 1),
        create_test_album("A Night On The Town (CD 1)", "Rod Stewart", 1),
        create_test_album("A Night On The Town (CD 2)", "Rod Stewart", 2),
    ];

    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(merged.len(), 1, "Should have grouped into 1 album");
    assert_eq!(merged[0].title, "A Night On The Town");
    // Tracks with same title+disc+track_number get deduplicated
    // So disc 1 tracks from album 1 and 2 merge, plus disc 2 track = 2 unique tracks
    assert_eq!(merged[0].tracks.len(), 2);
}

#[test]
fn test_album_grouping_multi_disc() {
    // Test proper multi-disc album where each disc has unique tracks
    let mut album_cd1 = create_test_album("The Wall (CD 1)", "Pink Floyd", 1);
    album_cd1.tracks[0].title = Some("In The Flesh?".to_string());
    album_cd1.tracks[0].track_number = Some(1);

    let mut album_cd2 = create_test_album("The Wall (CD 2)", "Pink Floyd", 2);
    album_cd2.tracks[0].title = Some("Hey You".to_string());
    album_cd2.tracks[0].track_number = Some(1);

    let albums = [album_cd1, album_cd2];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(merged.len(), 1, "Should have grouped into 1 album");
    assert_eq!(merged[0].title, "The Wall");
    // Both tracks should be preserved since they have different titles
    assert_eq!(merged[0].tracks.len(), 2);
}

#[test]
fn test_album_grouping_uses_highest_dr() {
    // Test that highest DR album is selected for metadata
    // Both albums have the same base title but different disc markers
    let mut album_low_dr = create_test_album("Dark Side (CD 1)", "Pink Floyd", 1);
    album_low_dr.dynamic_range = Some(8.0);
    album_low_dr.year = Some(1973);

    let mut album_high_dr = create_test_album("Dark Side (CD 2)", "Pink Floyd", 2);
    album_high_dr.dynamic_range = Some(12.0);
    album_high_dr.year = Some(2011);

    let albums = [album_low_dr, album_high_dr];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(merged.len(), 1, "Should have grouped into 1 album");
    // Should use metadata from the higher DR album
    assert_eq!(merged[0].year, Some(2011));
}

#[test]
fn test_standalone_tracks_not_merged() {
    // Standalone tracks (no album tag) with different titles should stay separate
    let make_standalone = |title: &str, path: &str| -> Album {
        let mut album = create_test_album(title, "Artist X", 1);
        album.tracks[0].path = PathBuf::from(path);
        album.tracks[0].title = Some(title.to_string());
        album
    };
    let album_a = make_standalone("MyFolder - Song A", "/music/MyFolder/song_a.flac");
    let album_b = make_standalone("MyFolder - Song B", "/music/MyFolder/song_b.flac");

    let albums = [album_a, album_b];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(
        merged.len(),
        2,
        "Standalone tracks with different titles must not merge"
    );
}

#[test]
fn test_untagged_tracks_without_titles_deduplicate_by_path() {
    let mut album = create_test_album("Folder Album", "Unknown Artist", 1);
    album.id = None;
    let track_template = album.tracks[0].clone();
    album.tracks = (1..=3)
        .map(|idx| {
            let mut track = track_template.clone();
            track.path = PathBuf::from(format!("/music/folder/track-{idx}.wav"));
            track.title = None;
            track.track_number = None;
            track.disc_number = None;
            track
        })
        .collect();

    let albums = [album];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(merged.len(), 1);
    assert_eq!(
        merged[0].tracks.len(),
        3,
        "untagged tracks must not collapse to one UI/queue track"
    );
}

#[test]
fn test_tracks_with_same_title_without_track_numbers_deduplicate_by_path() {
    let mut album = create_test_album("Tagged Folder Album", "Unknown Artist", 1);
    album.id = None;
    let track_template = album.tracks[0].clone();
    album.tracks = (1..=3)
        .map(|idx| {
            let mut track = track_template.clone();
            track.path = PathBuf::from(format!("/music/folder/upmixed-{idx}.flac"));
            track.title = Some("Upmixed to 5.0".to_string());
            track.track_number = None;
            track.disc_number = Some(1);
            track.channels = Some(5);
            track
        })
        .collect();

    let albums = [album];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(merged.len(), 1);
    assert_eq!(
        merged[0].tracks.len(),
        3,
        "tracks with repeated titles but no track numbers must not collapse"
    );
}

#[test]
fn test_different_artists_same_title_not_merged() {
    // Bug: "Greatest Hits" by Queen and "Greatest Hits" by Fleetwood Mac
    // were merged into one album because grouping key was title-only.
    let album_a = create_test_album("Greatest Hits", "Queen", 1);
    let album_b = create_test_album("Greatest Hits", "Fleetwood Mac", 1);

    let albums = [album_a, album_b];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(
        merged.len(),
        2,
        "Albums with same title but different artists must not merge"
    );
}

#[test]
fn test_unknown_artist_merges_with_known_artist() {
    // "2CELLOS" with "Unknown Artist" should merge with "2Cellos" by "2Cellos"
    let album_a = create_test_album("2Cellos", "Unknown Artist", 1);
    let mut album_b = create_test_album("2Cellos", "2Cellos", 1);
    album_b.tracks[0].title = Some("Smooth Criminal".to_string());

    let albums = [album_a, album_b];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(
        merged.len(),
        1,
        "Unknown artist album should merge with known artist album of same title"
    );
    // Should pick the known artist
    assert_eq!(merged[0].artist(), "2Cellos");
}

#[test]
fn test_bracket_catalog_numbers_merge() {
    // Bug: albums with catalog numbers in brackets like [RWCD 1] and [RWCD 2]
    // were not merged because clean_album_title didn't strip bracket catalogs.
    let mut album1 = create_test_album("Passion [RWCD 1]", "Unknown Artist", 1);
    album1.tracks[0].title = Some("Track A".to_string());
    let mut album2 = create_test_album("Passion [RWCD 2]", "Unknown Artist", 2);
    album2.tracks[0].title = Some("Track B".to_string());
    let mut album3 = create_test_album("Passion [RWCD 3]", "Unknown Artist", 3);
    album3.tracks[0].title = Some("Track C".to_string());

    let albums = [album1, album2, album3];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(
        merged.len(),
        1,
        "Albums with same title but different bracket catalog numbers should merge"
    );
    assert_eq!(merged[0].title, "Passion");
    assert_eq!(merged[0].tracks.len(), 3);
}

#[test]
fn test_real_albums_still_merge() {
    // Tracks that DO have a real album tag should still merge normally
    let album1 = create_test_album("Abbey Road (CD 1)", "The Beatles", 1);
    let mut album2 = create_test_album("Abbey Road (CD 2)", "The Beatles", 2);
    album2.tracks[0].title = Some("Here Comes The Sun".to_string());

    let albums = [album1, album2];
    let album_refs: Vec<&Album> = albums.iter().collect();
    let merged = group_and_merge_albums(album_refs);

    assert_eq!(merged.len(), 1, "Real albums with same title should merge");
    assert_eq!(merged[0].tracks.len(), 2);
}
