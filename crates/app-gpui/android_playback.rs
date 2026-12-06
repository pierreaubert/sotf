use crate::app::player_handle::{PlaybackInterruption, PlayerHandle};
use jni::objects::{Global, JClass};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

struct FocusTarget {
    player: PlayerHandle,
    interruption: Mutex<Option<PlaybackInterruption>>,
}

static ACTIVE: Mutex<Option<Arc<FocusTarget>>> = Mutex::new(None);
static ACTIVITY_CLASS: OnceLock<Global<JClass<'static>>> = OnceLock::new();
static FOCUS_HELD: AtomicBool = AtomicBool::new(false);
static FOREGROUND_READY: AtomicBool = AtomicBool::new(false);

/// Route Android focus changes to the process-owned player actor.
pub fn bind(player: &PlayerHandle) {
    if ACTIVITY_CLASS.get().is_none() {
        let result = gpui_android::android::jni::with_env(|env| {
            let activity = gpui_android::android::jni::activity(env)?;
            let class = env
                .get_object_class(&activity)
                .map_err(|error| error.to_string())?;
            let class = env
                .new_global_ref(class)
                .map_err(|error| error.to_string())?;
            let _ = ACTIVITY_CLASS.set(class);
            Ok(())
        });
        if let Err(error) = result {
            log::error!("Could not retain Android playback service class: {error}");
        }
    }
    let mut active = ACTIVE.lock();
    if active.is_none() {
        *active = Some(Arc::new(FocusTarget {
            player: player.clone(),
            interruption: Mutex::new(None),
        }));
    }
    set_foreground_ready(true);
}

/// Control whether newly submitted transport commands may request new focus.
pub fn set_foreground_ready(ready: bool) {
    FOREGROUND_READY.store(ready, Ordering::Release);
}

pub(crate) fn foreground_ready() -> bool {
    FOREGROUND_READY.load(Ordering::Acquire)
}

pub(crate) fn request_focus(allow_new: bool) -> Result<(), String> {
    let class = ACTIVITY_CLASS
        .get()
        .ok_or_else(|| "Android playback service class is unavailable".to_owned())?;
    gpui_android::android::jni::with_env(|env| {
        let granted = env
            .call_static_method(
                class,
                jni::jni_str!("requestPlaybackFocusFromService"),
                jni::jni_sig!("(Z)Z"),
                &[jni::objects::JValue::Bool(allow_new)],
            )
            .and_then(|value| value.z())
            .map_err(|error| {
                env.exception_clear();
                error.to_string()
            })?;
        if granted {
            Ok(())
        } else {
            Err("Android audio focus is unavailable".into())
        }
    })
}

/// Whether the service still owns a playback focus request.
pub fn focus_held() -> bool {
    FOCUS_HELD.load(Ordering::Acquire)
}

/// Publish the track and transport position to Android's notification and lock screen.
pub fn publish_media_state(app: &crate::app::App) {
    use jni::objects::JValue;
    use std::time::{Duration, Instant};

    static LAST_UPDATE: Mutex<Option<Instant>> = Mutex::new(None);
    let Some(class) = ACTIVITY_CLASS.get().filter(|_| focus_held()) else {
        return;
    };
    let now = Instant::now();
    {
        let mut last = LAST_UPDATE.lock();
        if last.is_some_and(|time| now.duration_since(time) < Duration::from_secs(1)) {
            return;
        }
        *last = Some(now);
    }
    let item = app
        .playback
        .current_queue_index
        .and_then(|index| app.queue_state.get(index));
    let track = item.and_then(|item| item.current_track());
    let title = track.and_then(|track| {
        track
            .title
            .as_deref()
            .or_else(|| track.path.file_name()?.to_str())
    });
    let artist = track.and_then(|track| track.artist.as_deref());
    let album = item.map(|item| item.album.title.as_str());
    if let Err(error) = gpui_android::android::jni::with_env(|env| {
        let string = |result: jni::errors::Result<_>| result.map_err(|e| e.to_string());
        let title = string(env.new_string(title.unwrap_or_default()))?;
        let artist = string(env.new_string(artist.unwrap_or_default()))?;
        let album = string(env.new_string(album.unwrap_or_default()))?;
        env.call_static_method(
            class,
            jni::jni_str!("updatePlaybackSession"),
            jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;JJZ)V"),
            &[
                JValue::Object(&title),
                JValue::Object(&artist),
                JValue::Object(&album),
                JValue::Long((app.playback.duration_secs * 1000.0) as i64),
                JValue::Long((app.playback.position_secs * 1000.0) as i64),
                JValue::Bool(app.playback.is_playing),
            ],
        )
        .map_err(|error| {
            env.exception_clear();
            error.to_string()
        })?;
        Ok(())
    }) {
        log::warn!("Could not update Android media controls: {error}");
    }
}

pub(crate) fn abandon_focus() {
    if let Some(target) = ACTIVE.lock().clone() {
        target.interruption.lock().take();
    }
    let Some(class) = ACTIVITY_CLASS.get() else {
        log::warn!("Could not release Android audio focus: service class unavailable");
        return;
    };
    if let Err(error) = gpui_android::android::jni::with_env(|env| {
        let released = env
            .call_static_method(
                class,
                jni::jni_str!("abandonPlaybackFocusFromService"),
                jni::jni_sig!("()Z"),
                &[],
            )
            .and_then(|value| value.z())
            .map_err(|error| {
                env.exception_clear();
                error.to_string()
            })?;
        if released {
            FOCUS_HELD.store(false, Ordering::Release);
            Ok(())
        } else {
            Err("Android rejected the focus release".to_owned())
        }
    }) {
        log::warn!("Could not release Android audio focus: {error}");
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_spinorama_sotf_PlaybackService_nativeFocusChanged(
    _: *mut jni::sys::JNIEnv,
    _: jni::sys::jclass,
    change: jni::sys::jint,
) {
    let Some(target) = ACTIVE.lock().clone() else {
        return;
    };
    let mut interrupted = target.interruption.lock();
    match change {
        // AUDIOFOCUS_LOSS_TRANSIENT and AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK.
        -2 | -3 if interrupted.is_none() => match target.player.begin_interruption() {
            Ok(receipt) => *interrupted = Some(receipt),
            Err(error) => log::warn!("Could not pause for Android audio focus loss: {error}"),
        },
        // A permanent loss or disconnected output invalidates any pending resume.
        -1 => {
            FOCUS_HELD.store(false, Ordering::Release);
            *interrupted = None;
            if let Err(error) = target.player.begin_interruption() {
                log::warn!("Could not pause after losing Android audio output: {error}");
            }
        }
        1 => {
            FOCUS_HELD.store(true, Ordering::Release);
            if let Some(receipt) = interrupted.take()
                && let Err(error) = target.player.end_interruption(receipt, true)
            {
                log::warn!("Could not resume after Android audio focus gain: {error}");
            }
        }
        _ => {}
    }
}
