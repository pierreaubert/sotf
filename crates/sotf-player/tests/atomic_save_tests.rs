//! Atomic-save behavior for persisted stores (H9).
//!
//! A failed replacement must leave the previously saved file intact
//! instead of truncating it in place.

use sotf_audio_player::sotf_remote::SotfRemoteTokenStore;

#[cfg(unix)]
#[test]
fn failed_token_store_save_leaves_previous_file_intact() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("remote_server_tokens.json");
    let mut store = SotfRemoteTokenStore::default();
    store.set("remote-key", "original-token");
    store.save_to_path(&path).unwrap();
    let original = std::fs::read(&path).unwrap();

    // A read-only directory prevents creating the replacement temp file.
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
    let mut replacement = SotfRemoteTokenStore::default();
    replacement.set("remote-key", "replacement-token");
    let result = replacement.save_to_path(&path);
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();

    assert!(result.is_err(), "save into a read-only directory must fail");
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let loaded = SotfRemoteTokenStore::load_from_path(&path).unwrap();
    assert_eq!(loaded.get("remote-key"), Some("original-token"));
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(
        leftovers,
        [std::ffi::OsString::from("remote_server_tokens.json")]
    );
}

#[test]
fn token_store_save_load_round_trips_and_leaks_no_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("remote_server_tokens.json");
    let mut store = SotfRemoteTokenStore::default();
    store.set("remote-key", "round-trip-token");
    store.save_to_path(&path).unwrap();

    let mut replacement = SotfRemoteTokenStore::default();
    replacement.set("remote-key", "second-token");
    replacement.save_to_path(&path).unwrap();

    let loaded = SotfRemoteTokenStore::load_from_path(&path).unwrap();
    assert_eq!(loaded.get("remote-key"), Some("second-token"));
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(
        leftovers,
        [std::ffi::OsString::from("remote_server_tokens.json")]
    );
}
