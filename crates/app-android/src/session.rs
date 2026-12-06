use std::mem;
use std::sync::{Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use sotf_audio_player::controllers::eq_audition::EqAudition;
use sotf_audio_player_gpui::android_playback::{focus_held, set_foreground_ready};
use sotf_audio_player_gpui::app::player_handle::{PlayerHandle, PlayerSnapshotRequest};
use sotf_audio_player_gpui::app::state::app::TrackTrackingState;
use sotf_audio_player_gpui::app::state::playback_events::PlaybackEventStore;
use sotf_audio_player_gpui::app::state::{
    AudioDeviceState, LibraryState, PlaybackState, PluginState, QueueState,
};
use sotf_audio_player_gpui::app::{App, Screen};
use sotf_audio_player_gpui::ui::PlayerView;

struct PlaybackSession {
    queue: QueueState,
    playback: PlaybackState,
    plugins: PluginState,
    device: AudioDeviceState,
    library: LibraryState,
    events: PlaybackEventStore,
    tracking: TrackTrackingState,
    audition: Option<EqAudition>,
    screen: Screen,
    repeat: bool,
    shuffle: bool,
}

impl PlaybackSession {
    fn take(app: &mut App) -> Self {
        let mut plugins = mem::take(&mut app.plugin_state);
        // Canvas entities belong to the window generation that created them.
        plugins.graph_state.workflow_canvas = None;
        plugins.listening_test_state.path_a_canvas = None;
        plugins.listening_test_state.path_b_canvas = None;
        Self {
            queue: mem::take(&mut app.queue_state),
            playback: mem::take(&mut app.playback),
            plugins,
            device: mem::take(&mut app.audio_device_state),
            library: mem::take(&mut app.library_state),
            events: mem::take(&mut app.playback_events),
            tracking: mem::take(&mut app.track_tracking),
            audition: app.measurement_state.headphone_eq_state.audition.take(),
            screen: app.ui_state.current_screen,
            repeat: app.ui_state.phone_repeat_enabled,
            shuffle: app.ui_state.phone_shuffle_enabled,
        }
    }

    fn restore(self, app: &mut App) {
        app.queue_state = self.queue;
        app.playback = self.playback;
        app.plugin_state = self.plugins;
        app.audio_device_state = self.device;
        app.library_state = self.library;
        app.playback_events = self.events;
        app.track_tracking = self.tracking;
        app.measurement_state.headphone_eq_state.audition = self.audition;
        app.ui_state.current_screen = self.screen;
        app.ui_state.phone_repeat_enabled = self.repeat;
        app.ui_state.phone_shuffle_enabled = self.shuffle;
    }
}

struct BackgroundPlayback {
    stop: mpsc::Sender<()>,
    thread: JoinHandle<()>,
}

static SESSION: Mutex<Option<PlaybackSession>> = Mutex::new(None);
static BACKGROUND: Mutex<Option<BackgroundPlayback>> = Mutex::new(None);

/// Returns true when transport has finished and the service can release its focus.
fn tick(app: &mut App, player: &PlayerHandle) -> bool {
    if let Some(submission) = &app.audio_device_state.audio_apply.last_submission
        && player
            .last_transport_receipt()
            .is_some_and(|last| last.is_same_command(submission))
    {
        match submission.poll() {
            None => return false,
            Some(Err(failure)) => {
                app.playback.is_playing = false;
                app.record_playback_error(failure.error);
                return true;
            }
            Some(Ok(())) => {}
        }
    }
    if player
        .request_snapshot(PlayerSnapshotRequest::default())
        .is_err()
    {
        return true;
    }
    let Some(snapshot) = player.read_snapshot() else {
        return false;
    };
    let state = snapshot.playback_state;
    let was_playing = app.playback.is_playing;
    app.playback.is_playing = state.is_playing;
    app.playback.position_secs = state.position_secs;
    app.playback.duration_secs = app.get_current_track_duration();
    if state.is_playing {
        app.check_and_record_play();
    }
    PlayerView::handle_engine_state_for_app(app, player, &state, was_playing);
    PlayerView::handle_gapless_prequeue_for_app(app, player, &state);
    sotf_audio_player_gpui::android_playback::publish_media_state(app);
    !app.playback.is_playing
        && (state.track_ended || state.engine_fatal || state.last_error.is_some())
}

fn run(player: &PlayerHandle, stop: &mpsc::Receiver<()>) {
    let mut app = App::new();
    let Some(session) = SESSION.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        return;
    };
    session.restore(&mut app);
    let mut finished = false;
    while focus_held() && matches!(stop.try_recv(), Err(mpsc::TryRecvError::Empty)) {
        finished = finished || tick(&mut app, player);
        let interval = if finished {
            player.release_idle_audio_focus();
            Duration::from_secs(1)
        } else {
            Duration::from_millis(100)
        };
        if !matches!(
            stop.recv_timeout(interval),
            Err(mpsc::RecvTimeoutError::Timeout)
        ) {
            break;
        }
    }
    *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = Some(PlaybackSession::take(&mut app));
}

/// The window stops polling when its GPUI application quits. Its successor joins the
/// worker before reading the actor, so each playback event has exactly one consumer.
pub(super) fn retain(app: &mut App, player: &PlayerHandle) {
    set_foreground_ready(false);
    log::info!("Retaining Android playback session for Activity recreation");
    *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = Some(PlaybackSession::take(app));
    if focus_held() {
        let (stop, receiver) = mpsc::channel();
        let player = player.clone();
        match thread::Builder::new()
            .name("sotf-android-queue".into())
            .spawn(move || run(&player, &receiver))
        {
            Ok(thread) => {
                *BACKGROUND.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(BackgroundPlayback { stop, thread })
            }
            Err(error) => log::error!("Could not start background queue playback: {error}"),
        }
    }
}

pub(super) fn restore(app: &mut App) {
    if let Some(worker) = BACKGROUND.lock().unwrap_or_else(|e| e.into_inner()).take() {
        drop(worker.stop);
        if worker.thread.join().is_err() {
            log::error!("Android background queue worker failed");
        }
    }
    if let Some(session) = SESSION.lock().unwrap_or_else(|e| e.into_inner()).take() {
        log::info!("Restoring Android playback session after Activity recreation");
        session.restore(app);
    }
}
