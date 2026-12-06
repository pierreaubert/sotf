use super::consts::AUDIO_INTERRUPTION;
use super::consts::GLOBAL_PLAYER;
use super::misc::ffi_guard;
use super::pending::pending_dynamic_type_scales;
use super::pending::pending_imports;
use super::pending::pending_qr_payloads;
use super::pending::pending_queue;
use super::remote_command::push_remote_command;
use super::types::RemoteCommand;
use sotf_audio_player::Player;
use sotf_audio_player_gpui::app::player_handle::PlayerHandle;

#[cfg(any(target_os = "ios", target_os = "tvos"))]
use gpui::{AppContext, WindowOptions};
use std::ffi::{CStr, CString};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;

#[cfg(any(target_os = "ios", target_os = "tvos"))]
use super::assets::Assets;
#[cfg(any(target_os = "ios", target_os = "tvos"))]
use super::misc::get_ios_music_directory;
#[cfg(any(target_os = "ios", target_os = "tvos"))]
use sotf_audio_player_gpui::app::state::ui::LayoutState;
#[cfg(any(target_os = "ios", target_os = "tvos"))]
use sotf_audio_player_gpui::app::{App, AppState};
#[cfg(any(target_os = "ios", target_os = "tvos"))]
use sotf_audio_player_gpui::ui;

/// Pop one queued command for the iOS GPUI tick.
///
/// Return codes are intentionally scalar so `app-gpui` can consume remote
/// commands without depending on this crate and creating a cycle:
/// 0 = none, 1 = next track, 2 = previous track, 3 = imported files noticed,
/// 4 = QR payload scanned, 5 = Dynamic Type changed, 6 = memory warning,
/// 7 = Low Power Mode enabled, 8 = Low Power Mode disabled.
///
/// This is the sole drain of the remote-command queue: `app-gpui` observes one
/// code per tick iteration and pulls the matching payload through the
/// corresponding `take_*` accessor. For code 3 the payload carried by
/// `RemoteCommand::ImportFiles` is staged into `pending_imports()` here, so
/// each observed 3 corresponds to exactly one import batch and
/// `sotf_ios_take_imported_files_json` never needs to guess batch boundaries.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_pop_remote_command() -> i32 {
    ffi_guard(|| match pending_queue().pop() {
        None => 0,
        Some(RemoteCommand::NextTrack) => 1,
        Some(RemoteCommand::PrevTrack) => 2,
        Some(RemoteCommand::ImportFiles(paths)) => {
            log::info!(
                "[iOS] Imported files drain staging {} paths for GPUI import",
                paths.len()
            );
            for path in paths {
                pending_imports().push(path);
            }
            3
        }
        Some(RemoteCommand::QrPayloadScanned) => 4,
        Some(RemoteCommand::DynamicTypeChanged) => 5,
        Some(RemoteCommand::MemoryWarning) => 6,
        Some(RemoteCommand::LowPowerModeEnabled) => 7,
        Some(RemoteCommand::LowPowerModeDisabled) => 8,
    })
}

/// Return and clear staged imported file paths as a JSON string for GPUI.
///
/// Paths reach this queue only via `sotf_ios_pop_remote_command` staging the
/// `ImportFiles` payload when the GPUI tick observes code 3, so each call
/// drains exactly the batch announced by the preceding pop — never a coalesced
/// mix of several batches and never a duplicate.
///
/// The returned pointer must be released with `sotf_ios_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_take_imported_files_json() -> *mut std::ffi::c_char {
    ffi_guard(|| {
        // Drain the lock-free queue. Each path is converted to a `String` for
        // JSON serialization; the JSON output itself is the only allocation
        // passed back to Swift.
        let paths: Vec<String> = std::iter::from_fn(|| pending_imports().pop())
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let Ok(json) = serde_json::to_string(&paths) else {
            log::error!("[iOS] failed to serialize imported file paths");
            return std::ptr::null_mut();
        };
        match CString::new(json) {
            Ok(value) => value.into_raw(),
            Err(_) => {
                log::error!("[iOS] imported file JSON contained interior NUL");
                std::ptr::null_mut()
            }
        }
    })
}

/// Return the next scanned QR payload for GPUI to consume.
///
/// The returned pointer must be released with `sotf_ios_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_take_scanned_qr_payload() -> *mut std::ffi::c_char {
    ffi_guard(|| {
        let Some(payload) = pending_qr_payloads().pop() else {
            return std::ptr::null_mut();
        };
        match CString::new(payload) {
            Ok(value) => value.into_raw(),
            Err(_) => {
                log::error!("[iOS] scanned QR payload contained interior NUL");
                std::ptr::null_mut()
            }
        }
    })
}

/// Called from Swift when UIKit Dynamic Type changes.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_dynamic_type_scale_changed(scale: f64) {
    ffi_guard(|| {
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        pending_dynamic_type_scales().push(scale as f32);
        push_remote_command(RemoteCommand::DynamicTypeChanged);
    })
}

/// Return the next queued Dynamic Type scale for GPUI to consume.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_take_dynamic_type_scale() -> f32 {
    ffi_guard(|| pending_dynamic_type_scales().pop().unwrap_or(0.0))
}

/// Called from Swift when UIKit reports memory pressure.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_memory_warning() {
    ffi_guard(|| push_remote_command(RemoteCommand::MemoryWarning))
}

/// Called from Swift when ProcessInfo Low Power Mode changes.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_low_power_mode_changed(enabled: bool) {
    ffi_guard(|| {
        push_remote_command(if enabled {
            RemoteCommand::LowPowerModeEnabled
        } else {
            RemoteCommand::LowPowerModeDisabled
        })
    })
}

/// Free a string returned by an iOS Rust FFI function.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_string_free(value: *mut std::ffi::c_char) {
    ffi_guard(|| {
        if value.is_null() {
            return;
        }
        // SAFETY: callers may only pass pointers returned by `CString::into_raw`
        // from this crate, and each pointer is freed at most once.
        unsafe {
            let _ = CString::from_raw(value);
        }
    })
}

/// Called from Swift to start the GPUI application.
#[cfg(any(target_os = "ios", target_os = "tvos"))]
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_start() {
    ffi_guard(|| {
        // Set up logging to os_log
        if let Err(e) = oslog::OsLogger::new("org.spinorama.sotf")
            .level_filter(log::LevelFilter::Info)
            .init()
        {
            eprintln!("[iOS] oslog init failed: {e}");
        }

        log::info!("sotf_ios_start: registering app callback");

        // Register asset source so SVG icons, fonts, and brand images load correctly.
        gpui_ios::ios::ffi::set_asset_source(Assets);

        gpui_ios::ios::ffi::set_app_callback(Box::new(|cx: &mut gpui::App| {
            log::info!("GPUI app callback: setting up SotF player");

            // Load custom fonts
            let fonts = vec![
                "fonts/B612-Regular.ttf",
                "fonts/B612-Italic.ttf",
                "fonts/B612-Bold.ttf",
                "fonts/B612-BoldItalic.ttf",
            ];

            let mut font_data = Vec::new();
            for path in fonts {
                if let Some(file) = Assets::get(path) {
                    font_data.push(file.data);
                } else {
                    log::warn!("Failed to load font: {}", path);
                }
            }

            if !font_data.is_empty() {
                if let Err(e) = cx.text_system().add_fonts(font_data) {
                    log::error!("[iOS] add_fonts failed: {e}");
                }
            }

            // Open a fullscreen window with the player
            let open_result = cx.open_window(
                WindowOptions {
                    window_bounds: None,
                    ..Default::default()
                },
                |_, cx| {
                    // Load configuration before creating entities
                    let mut temp_app = App::new();
                    let layout_state = match temp_app.load_config() {
                        Ok(l) => l,
                        Err(e) => {
                            log::warn!("Could not load saved configuration: {}", e);
                            LayoutState::default()
                        }
                    };

                    let player = Player::new();
                    if let Err(e) = player.set_volume(temp_app.playback.volume) {
                        log::warn!("Failed to set initial volume: {}", e);
                    }

                    let layout = cx.new(|_| layout_state);
                    let player_handle = PlayerHandle::new(player);

                    // Store global handle for C FFI callbacks (interruptions, remote commands)
                    if GLOBAL_PLAYER.set(player_handle.clone()).is_err() {
                        log::error!(
                            "[iOS] GLOBAL_PLAYER already set — re-entry into sotf_ios_start"
                        );
                    }

                    let app_state = cx.new(|_cx| {
                        let mut app = temp_app;
                        app.load_audio_devices();

                        if let Some(music_dir) = get_ios_music_directory() {
                            app.configure_mobile_music_directory(music_dir);
                        }

                        app.start_remote_server_discovery();

                        AppState {
                            app,
                            layout,
                            player: player_handle,
                        }
                    });

                    let view = cx.new(|cx| ui::PlayerView::new(app_state.clone(), cx));
                    let mut now_playing = super::update::NowPlayingPublisher::default();
                    cx.observe(&view, move |_, cx| {
                        now_playing.sync(&app_state.read(cx).app);
                    })
                    .detach();
                    view
                },
            );

            if let Err(e) = open_result {
                log::error!("[iOS] Failed to open player window: {e}");
                return;
            }

            cx.activate(true);
        }));

        log::info!("sotf_ios_start: calling run_app");
        gpui_ios::ios::ffi::run_app();
    })
}

/// Called from Swift when the user imports files via the document picker.
///
/// The JSON payload is an array of absolute paths. Each entry that points to
/// an audio file is forwarded to the playback queue via `Player::queue_next`,
/// and the full list is also pushed onto the pending remote-command queue so
/// the GPUI side can register the containing folders for a library scan.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_files_imported(paths_json: *const std::ffi::c_char) {
    ffi_guard(AssertUnwindSafe(|| {
        if paths_json.is_null() {
            return;
        }

        // SAFETY: caller (Swift) guarantees `paths_json` is non-null (checked
        // above), points to a NUL-terminated UTF-8 buffer, and remains valid
        // for the duration of this call.
        let json_str = match unsafe { std::ffi::CStr::from_ptr(paths_json) }.to_str() {
            Ok(s) => s,
            Err(e) => {
                log::error!("[iOS] Invalid UTF-8 in imported paths: {}", e);
                return;
            }
        };

        let paths: Vec<String> = match serde_json::from_str(json_str) {
            Ok(p) => p,
            Err(e) => {
                log::error!("[iOS] Failed to parse imported paths JSON: {}", e);
                return;
            }
        };

        log::info!("[iOS] Files imported: {} files", paths.len());
        let path_bufs: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();

        // Minimum-viable wiring: queue each imported audio file for gapless
        // playback. `queue_next` is a no-op when no engine is running, so this
        // is safe even before the user has started playback.
        if let Some(player) = GLOBAL_PLAYER.get() {
            for path in &path_bufs {
                log::info!("[iOS]   {}", path.display());
                let res = player.queue_next(path.clone());
                if let Err(e) = res {
                    log::warn!("[iOS] queue_next({}) failed: {}", path.display(), e);
                }
            }
        } else {
            log::warn!(
                "[iOS] Imported files but GLOBAL_PLAYER not set yet ({} paths)",
                path_bufs.len()
            );
        }

        // Enqueue a single `ImportFiles` command carrying the full batch.
        // `sotf_ios_pop_remote_command` stages the payload into the pending
        // import queue when the command is popped, so the GPUI tick observes
        // exactly one code 3 per batch and drains exactly that batch — the
        // command (not a parallel queue push) is the single source of truth.
        push_remote_command(RemoteCommand::ImportFiles(path_bufs));
    }))
}

/// Called from Swift when the native QR scanner reads a SOTF connection code.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_qr_scanned(payload: *const std::ffi::c_char) {
    ffi_guard(AssertUnwindSafe(|| {
        if payload.is_null() {
            return;
        }

        // SAFETY: caller (Swift) keeps `payload` valid for the duration of
        // this call. We immediately copy it into an owned Rust string.
        let payload = match unsafe { CStr::from_ptr(payload) }.to_str() {
            Ok(value) => value.to_string(),
            Err(err) => {
                log::error!("[iOS] Invalid UTF-8 in scanned QR payload: {err}");
                return;
            }
        };
        if payload.trim().is_empty() {
            return;
        }

        pending_qr_payloads().push(payload);
        push_remote_command(RemoteCommand::QrPayloadScanned);
    }))
}

/// Called when an audio interruption begins or ends (phone call, alarm, Siri).
/// `may_resume` is true only after the audio session is reactivated.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_audio_interrupted(
    began: bool,
    may_resume: bool,
    activation_failed: bool,
) {
    ffi_guard(|| {
        let Some(player) = GLOBAL_PLAYER.get() else {
            return;
        };

        if activation_failed {
            player.report_failure(
                "audio session",
                "Could not activate audio. Try playing again.".into(),
            );
        }

        let mut interruption = AUDIO_INTERRUPTION.lock().unwrap_or_else(|e| e.into_inner());
        if began {
            if interruption.is_none() {
                match player.begin_interruption() {
                    Ok(pause) => *interruption = Some(pause),
                    Err(error) => log::warn!("[iOS] Failed to pause for interruption: {error}"),
                }
            }
        } else if let Some(pause) = interruption.take()
            && let Err(error) = player.end_interruption(pause, may_resume)
        {
            log::warn!("[iOS] Failed to finish interruption: {error}");
        }
    })
}

/// Called when the audio route changes (headphone unplug → pause).
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_audio_route_changed() {
    ffi_guard(|| {
        let Some(player) = GLOBAL_PLAYER.get() else {
            return;
        };

        log::info!("[iOS] Audio route changed — pausing");
        let _ = player.pause();
    })
}

/// Play from lock screen or Control Center.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_remote_play() {
    ffi_guard(|| {
        let Some(player) = GLOBAL_PLAYER.get() else {
            return;
        };
        log::info!("[iOS] Remote: play");
        let _ = player.resume();
    })
}

/// Pause from lock screen or Control Center.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_remote_pause() {
    ffi_guard(|| {
        let Some(player) = GLOBAL_PLAYER.get() else {
            return;
        };
        log::info!("[iOS] Remote: pause");
        let _ = player.pause();
    })
}

/// Toggle play/pause from lock screen or Control Center.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_remote_toggle_play_pause() {
    ffi_guard(|| {
        let Some(player) = GLOBAL_PLAYER.get() else {
            return;
        };

        log::info!("[iOS] Remote: toggle playback");
        let _ = player.toggle_playback();
    })
}

/// Next track from lock screen or Control Center.
///
/// Implementation note: track navigation lives on the AppState's
/// `QueueController`, not on the engine-level `Player`. We therefore push a
/// `RemoteCommand::NextTrack` onto the pending queue for the GPUI tick to
/// drain on the UI thread.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_remote_next_track() {
    ffi_guard(|| {
        log::info!("[iOS] Remote: next track");
        push_remote_command(RemoteCommand::NextTrack);
    })
}

/// Previous track from lock screen or Control Center. See `next_track`.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_remote_prev_track() {
    ffi_guard(|| {
        log::info!("[iOS] Remote: prev track");
        push_remote_command(RemoteCommand::PrevTrack);
    })
}

/// Seek to position from lock screen scrubber.
#[unsafe(no_mangle)]
pub extern "C" fn sotf_ios_remote_seek(position: f64) {
    ffi_guard(|| {
        let Some(player) = GLOBAL_PLAYER.get() else {
            return;
        };

        log::info!("[iOS] Remote: seek to {:.1}s", position);
        let _ = player.seek(position);
    })
}

#[cfg(test)]
mod tests {
    use super::super::consts::QUEUE_TEST_LOCK;
    use super::*;

    fn drain_all_queues() {
        while pending_queue().pop().is_some() {}
        while pending_imports().pop().is_some() {}
        while pending_qr_payloads().pop().is_some() {}
        while pending_dynamic_type_scales().pop().is_some() {}
    }

    #[test]
    fn pop_remote_command_returns_expected_codes() {
        let _guard = QUEUE_TEST_LOCK.lock();
        drain_all_queues();

        assert_eq!(sotf_ios_pop_remote_command(), 0);

        push_remote_command(RemoteCommand::NextTrack);
        push_remote_command(RemoteCommand::PrevTrack);
        push_remote_command(RemoteCommand::QrPayloadScanned);
        push_remote_command(RemoteCommand::ImportFiles(vec![PathBuf::from(
            "/tmp/x.mp3",
        )]));
        push_remote_command(RemoteCommand::DynamicTypeChanged);
        push_remote_command(RemoteCommand::MemoryWarning);
        push_remote_command(RemoteCommand::LowPowerModeEnabled);
        push_remote_command(RemoteCommand::LowPowerModeDisabled);

        assert_eq!(sotf_ios_pop_remote_command(), 1);
        assert_eq!(sotf_ios_pop_remote_command(), 2);
        assert_eq!(sotf_ios_pop_remote_command(), 4);
        assert_eq!(sotf_ios_pop_remote_command(), 3);
        assert_eq!(sotf_ios_pop_remote_command(), 5);
        assert_eq!(sotf_ios_pop_remote_command(), 6);
        assert_eq!(sotf_ios_pop_remote_command(), 7);
        assert_eq!(sotf_ios_pop_remote_command(), 8);
        assert_eq!(sotf_ios_pop_remote_command(), 0);

        // Popping the ImportFiles command stages its payload for the JSON
        // accessor: the code-3 / take_json pair stays in lockstep.
        let ptr = sotf_ios_take_imported_files_json();
        assert!(!ptr.is_null());
        let json = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        sotf_ios_string_free(ptr);
        assert_eq!(json, r#"["/tmp/x.mp3"]"#);
    }

    #[test]
    fn dynamic_type_scale_callback_roundtrips() {
        let _guard = QUEUE_TEST_LOCK.lock();
        drain_all_queues();

        sotf_ios_dynamic_type_scale_changed(1.25);
        assert_eq!(sotf_ios_pop_remote_command(), 5);
        assert_eq!(sotf_ios_take_dynamic_type_scale(), 1.25);
        assert_eq!(sotf_ios_take_dynamic_type_scale(), 0.0);

        sotf_ios_dynamic_type_scale_changed(-1.0);
        assert_eq!(sotf_ios_pop_remote_command(), 0);
    }

    #[test]
    fn platform_pressure_callbacks_enqueue_commands() {
        let _guard = QUEUE_TEST_LOCK.lock();
        drain_all_queues();

        sotf_ios_memory_warning();
        sotf_ios_low_power_mode_changed(true);
        sotf_ios_low_power_mode_changed(false);

        assert_eq!(sotf_ios_pop_remote_command(), 6);
        assert_eq!(sotf_ios_pop_remote_command(), 7);
        assert_eq!(sotf_ios_pop_remote_command(), 8);
        assert_eq!(sotf_ios_pop_remote_command(), 0);
    }

    #[test]
    fn take_imported_files_json_roundtrips() {
        let _guard = QUEUE_TEST_LOCK.lock();
        drain_all_queues();

        // An empty queue serializes as `[]`; the pointer must still be freed.
        let empty = sotf_ios_take_imported_files_json();
        assert!(!empty.is_null());
        assert_eq!(unsafe { CStr::from_ptr(empty) }.to_str().unwrap(), "[]");
        sotf_ios_string_free(empty);

        pending_imports().push(PathBuf::from("/music/a.mp3"));
        pending_imports().push(PathBuf::from("/music/b.flac"));

        let ptr = sotf_ios_take_imported_files_json();
        assert!(!ptr.is_null());
        let json = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap();
        assert_eq!(json, r#"["/music/a.mp3","/music/b.flac"]"#);
        sotf_ios_string_free(ptr);

        let empty2 = sotf_ios_take_imported_files_json();
        assert!(!empty2.is_null());
        assert_eq!(unsafe { CStr::from_ptr(empty2) }.to_str().unwrap(), "[]");
        sotf_ios_string_free(empty2);
    }

    #[test]
    fn files_imported_delivers_each_batch_exactly_once() {
        let _guard = QUEUE_TEST_LOCK.lock();
        drain_all_queues();

        fn import_json(paths: &[&str]) {
            let json = serde_json::to_string(paths).unwrap();
            let c_string = CString::new(json).unwrap();
            sotf_ios_files_imported(c_string.as_ptr());
        }

        fn take_json() -> String {
            let ptr = sotf_ios_take_imported_files_json();
            assert!(!ptr.is_null());
            let json = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
            sotf_ios_string_free(ptr);
            json
        }

        import_json(&["/music/a.mp3", "/music/b.flac"]);
        import_json(&["/music/c.ogg"]);

        // Batch 1: exactly one code 3 carrying exactly batch 1, and a repeat
        // take without an intervening pop must be empty (no doubling).
        assert_eq!(sotf_ios_pop_remote_command(), 3);
        assert_eq!(take_json(), r#"["/music/a.mp3","/music/b.flac"]"#);
        assert_eq!(take_json(), "[]");

        // Batch 2: the second code 3 still carries its own batch — the first
        // drain must not have coalesced both batches (no loss, no reordering).
        assert_eq!(sotf_ios_pop_remote_command(), 3);
        assert_eq!(take_json(), r#"["/music/c.ogg"]"#);

        assert_eq!(sotf_ios_pop_remote_command(), 0);
        assert_eq!(take_json(), "[]");
    }

    #[test]
    fn take_scanned_qr_payload_roundtrips() {
        let _guard = QUEUE_TEST_LOCK.lock();
        drain_all_queues();

        assert!(sotf_ios_take_scanned_qr_payload().is_null());

        pending_qr_payloads().push("qr-payload-1".to_string());

        let ptr = sotf_ios_take_scanned_qr_payload();
        assert!(!ptr.is_null());
        let payload = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap();
        assert_eq!(payload, "qr-payload-1");
        sotf_ios_string_free(ptr);

        assert!(sotf_ios_take_scanned_qr_payload().is_null());
    }
}
