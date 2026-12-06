use gpui::*;
use std::ffi::CStr;
use std::panic::UnwindSafe;
use std::path::PathBuf;

unsafe extern "C" {
    pub(super) fn sotf_ios_show_document_picker();
    pub(super) fn sotf_ios_get_music_directory() -> *const std::ffi::c_char;
    pub(super) fn sotf_ios_update_now_playing(
        title: *const std::ffi::c_char,
        artist: *const std::ffi::c_char,
        album: *const std::ffi::c_char,
        duration: f64,
        position: f64,
        is_playing: bool,
    );
    pub(super) fn sotf_ios_update_now_playing_position(position: f64, is_playing: bool);
    pub(super) fn sotf_ios_clear_now_playing();
    #[allow(dead_code)]
    pub(super) fn sotf_ios_keychain_save(
        key: *const std::ffi::c_char,
        token: *const std::ffi::c_char,
    ) -> bool;
    #[allow(dead_code)]
    pub(super) fn sotf_ios_keychain_load(key: *const std::ffi::c_char) -> *const std::ffi::c_char;
    #[allow(dead_code)]
    pub(super) fn sotf_ios_keychain_delete(key: *const std::ffi::c_char) -> bool;
}

/// FFI panic guard. Wrap every `extern "C"` body in this so a Rust panic does
/// not unwind across the C ABI (which is UB under the workspace's
/// `panic = "unwind"` strategy).
pub(super) fn ffi_guard<F, R>(f: F) -> R
where
    F: FnOnce() -> R + UnwindSafe,
    R: Default,
{
    match std::panic::catch_unwind(f) {
        Ok(r) => r,
        Err(_) => {
            log::error!("[iOS] FFI call panicked; returning default");
            R::default()
        }
    }
}

/// Get the iOS sandbox music directory path from Swift.
pub(super) fn get_ios_music_directory() -> Option<PathBuf> {
    // SAFETY: `sotf_ios_get_music_directory` is implemented on the Swift side
    // and is documented to return either NULL or a pointer to a NUL-terminated
    // UTF-8 C string whose storage outlives this call (it is held by Swift in
    // an autoreleased NSString backing buffer). We check NULL below, then
    // immediately copy the bytes into an owned `PathBuf` so the Swift-owned
    // pointer is not retained past this function.
    let c_str = unsafe { sotf_ios_get_music_directory() };
    if c_str.is_null() {
        return None;
    }
    // SAFETY: see the comment above — `c_str` is non-null and points to a
    // NUL-terminated UTF-8 buffer valid for the duration of this call.
    let path_str = unsafe { std::ffi::CStr::from_ptr(c_str) }.to_str().ok()?;
    Some(PathBuf::from(path_str))
}
