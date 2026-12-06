use super::PendingGeometrySave;
use super::TickSnapshot;
use super::consts::estimate_grid_dimensions;
pub use crate::app::actions::*;
use crate::app::keybindings::keybinding_conflict;
use crate::app::state::plugin::PluginUiView;
use crate::app::{AppState, Screen};
use crate::components::plugins::actions::{
    OpenAbConfigFile, OpenHrtfDatabase, OpenIrFile, OpenSofaFile, ResetPluginParam,
    SelectPluginParam, StartKnobDrag, UpdatePluginParam,
};
use crate::components::plugins::editing::PluginEditingManager;
use gpui::prelude::*;
use gpui::{
    Bounds, Entity, FocusHandle, KeyDownEvent, Pixels, Point, ScrollHandle, Task, WeakEntity,
    Window,
};
use sotf_audio_player::QueuePlaybackEffect;
use std::cell::RefCell;
use std::time::Duration;

#[cfg(target_os = "ios")]
use super::misc::{
    sotf_ios_pop_remote_command, sotf_ios_string_free, sotf_ios_take_dynamic_type_scale,
    sotf_ios_take_imported_files_json, sotf_ios_take_scanned_qr_payload,
};

#[cfg(target_os = "ios")]
fn ios_iamf_diagnostics() -> &'static (
    std::sync::mpsc::Sender<String>,
    std::sync::Mutex<std::sync::mpsc::Receiver<String>>,
) {
    static QUEUE: std::sync::OnceLock<(
        std::sync::mpsc::Sender<String>,
        std::sync::Mutex<std::sync::mpsc::Receiver<String>>,
    )> = std::sync::OnceLock::new();
    QUEUE.get_or_init(|| {
        let (sender, receiver) = std::sync::mpsc::channel();
        (sender, std::sync::Mutex::new(receiver))
    })
}

/// Transient command-palette state. This belongs to the view because its
/// query, highlight, and focus lifetime are all overlay-local UI concerns.
pub(crate) struct CommandPaletteState {
    pub(crate) query: String,
    pub(crate) selected_index: usize,
    pub(crate) focus_handle: FocusHandle,
}

pub(super) struct ViewWindowState {
    pub(super) needs_initial_focus: bool,
    /// Off-screen QA uses synthetic dimensions instead of native window bounds.
    pub(super) suppress_geometry_sync: bool,
    pub(super) navigation_focus: FocusHandle,
    pub(super) compact_navigation: Option<bool>,
    pub(super) interface_model_open: bool,
    pub(super) interface_model_highlight: Option<usize>,
}

pub(crate) struct ViewScrollHandles {
    pub(crate) library_grid: ScrollHandle,
    pub(crate) library_screen: ScrollHandle,
    pub(crate) home: ScrollHandle,
    pub(crate) playlists: ScrollHandle,
    pub(crate) spectrum: ScrollHandle,
    pub(crate) routing: ScrollHandle,
    pub(crate) studio_workspace: ScrollHandle,
    pub(crate) rack_modules: ScrollHandle,
    pub(crate) rack_detail: ScrollHandle,
    pub(crate) controller_grid: ScrollHandle,
    pub(crate) matrix_grid: ScrollHandle,
    pub(crate) graph_matrix_grid: ScrollHandle,
    graph_matrix_grid_owner: RefCell<Option<sotf_audio_player::GraphNodeId>>,
    rack_detail_owner: RefCell<Option<(sotf_audio_player::GraphNodeId, PluginUiView)>>,
    pub(crate) rack_config: ScrollHandle,
    pub(crate) rack_add_menu: ScrollHandle,
    pub(crate) listening_practice: ScrollHandle,
    pub(crate) listening_courses: ScrollHandle,
    pub(crate) listening_history: ScrollHandle,
    pub(crate) listening_comparison: ScrollHandle,
    pub(crate) preferences: ScrollHandle,
    pub(crate) recording: ScrollHandle,
    pub(crate) room_eq: ScrollHandle,
    pub(crate) headphone_eq: ScrollHandle,
    pub(crate) spinorama_eq: ScrollHandle,
}

impl ViewScrollHandles {
    /// Start each selected instance/editor at its primary controls.
    pub(crate) fn retain_rack_detail(
        &self,
        owner: Option<(sotf_audio_player::GraphNodeId, PluginUiView)>,
    ) {
        let mut current = self.rack_detail_owner.borrow_mut();
        if *current != owner {
            self.rack_detail.set_offset(Point::default());
            self.controller_grid.set_offset(Point::default());
            self.matrix_grid.set_offset(Point::default());
            *current = owner;
        }
    }

    /// Start a newly selected graph Matrix at its first column.
    pub(crate) fn retain_graph_matrix(&self, owner: Option<sotf_audio_player::GraphNodeId>) {
        let mut current = self.graph_matrix_grid_owner.borrow_mut();
        if *current != owner {
            self.graph_matrix_grid.set_offset(Point::default());
            *current = owner;
        }
    }

    /// Preserve visible positions without sharing layout measurements between windows.
    #[cfg(feature = "visual-qa")]
    pub(crate) fn detached_copy(&self) -> Self {
        fn copy(handle: &ScrollHandle) -> ScrollHandle {
            let result = ScrollHandle::new();
            result.set_offset(handle.offset());
            result
        }
        Self {
            library_grid: copy(&self.library_grid),
            library_screen: copy(&self.library_screen),
            home: copy(&self.home),
            playlists: copy(&self.playlists),
            spectrum: copy(&self.spectrum),
            routing: copy(&self.routing),
            studio_workspace: copy(&self.studio_workspace),
            rack_modules: copy(&self.rack_modules),
            rack_detail: copy(&self.rack_detail),
            controller_grid: copy(&self.controller_grid),
            matrix_grid: copy(&self.matrix_grid),
            graph_matrix_grid: copy(&self.graph_matrix_grid),
            graph_matrix_grid_owner: RefCell::new(*self.graph_matrix_grid_owner.borrow()),
            rack_detail_owner: RefCell::new(self.rack_detail_owner.borrow().clone()),
            rack_config: copy(&self.rack_config),
            rack_add_menu: copy(&self.rack_add_menu),
            listening_practice: copy(&self.listening_practice),
            listening_courses: copy(&self.listening_courses),
            listening_history: copy(&self.listening_history),
            listening_comparison: copy(&self.listening_comparison),
            preferences: copy(&self.preferences),
            recording: copy(&self.recording),
            room_eq: copy(&self.room_eq),
            headphone_eq: copy(&self.headphone_eq),
            spinorama_eq: copy(&self.spinorama_eq),
        }
    }
}

/// `PlayerView` is GPUI's view type. The code-review (`reviews/review-app-gpui.md`)
/// flags `impl PlayerView { … }` as a god-class spread across ~12 files (ui/mod.rs,
/// components/recording/capture.rs, `components/plugins/ui_rack.rs`,
/// `components/room_eq/step_3_configure.rs`, `components/spinorama_eq/mod.rs`, etc.).
/// The long-term fix is to extract `RoomEqController`, `SpinoramaEqController`,
/// `RecordingController`, and `PluginRackController` as `Entity<>` sub-views.
///
/// This hotfix moves the red-review tick/engine logic into `ui/tick.rs` so the
/// central file no longer owns every timer concern. The larger controller
/// extraction remains tracked alongside the existing Plugin Controller Phase-3
/// effort (see auto-memory: "Controller Consolidation — Phase 3").
pub struct PlayerView {
    pub state: Entity<AppState>,
    pub focus_handle: FocusHandle,
    pub(crate) command_palette: Option<CommandPaletteState>,
    pub(crate) volume_focus_handle: FocusHandle,
    pub(crate) eq_chart_focus_handle: FocusHandle,
    pub(crate) plugin_exact_entry_focus_handle: FocusHandle,
    pub(super) last_saved_window_bounds: Option<Bounds<Pixels>>,
    /// Transient screen positions, kept separate from persisted application data.
    pub(crate) scroll: ViewScrollHandles,
    /// Each window owns its measured plot geometry, including off-screen QA views.
    pub(crate) spectrum_plot_size: Option<(f32, f32)>,
    pub(super) window_state: ViewWindowState,
    /// Frame counter for throttling updates (increments every 100ms)
    pub(super) update_frame_count: u64,
    /// Task for debounced window geometry saving. Only one task is in
    /// flight at a time (gated by `geometry_save_pending`); the task drains
    /// `pending_geometry_save` right before writing so the latest known
    /// geometry is what gets persisted.
    pub(super) geometry_save_task: Option<Task<()>>,
    /// `true` while a `geometry_save_task` is in flight. Render skips
    /// spawning a new task while this is set — without this guard, every
    /// frame the window moved ≥1 px would schedule a fresh 1 s timer task.
    pub(super) geometry_save_pending: bool,
    /// Monotonic sequence for geometry changes. The debounce task saves
    /// only when this sequence has stayed stable for a full debounce period.
    pub(super) geometry_save_sequence: u64,
    /// Latest geometry the user moved to; the in-flight save task drains
    /// this when its timer fires.
    pub(super) pending_geometry_save:
        std::sync::Arc<parking_lot::Mutex<Option<PendingGeometrySave>>>,
    /// Cached engine index of the compressor plugin. Outer `Option` tracks
    /// cache validity; inner `Option<usize>` is the lookup result (`None`
    /// when the rack has no compressor). Invalidated on structural plugin
    /// graph changes.
    #[expect(
        clippy::option_option,
        reason = "The outer option distinguishes an uninitialized or unhandled value from an initialized absent value"
    )]
    pub(super) compressor_engine_idx_cache: Option<Option<usize>>,
    /// Memoized derived Evaluating series (group delay, RT60, clarity),
    /// keyed by a fingerprint of the borrowed result inputs so steady
    /// frames do not recompute Schroeder/FFT work. Cleared whenever the
    /// fingerprint changes.
    pub(crate) evaluating_derived_cache:
        std::cell::RefCell<crate::components::recording::evaluating::DerivedSeriesCache>,
    /// Snapshot of the last published tick state — used to suppress
    /// `cx.notify()` when nothing observable changed in the tick.
    pub(super) last_tick_snapshot: Option<TickSnapshot>,
    /// Deterministic QA clock owns root invalidation while performance capture
    /// is active, preventing the production poller from double-counting draws.
    #[cfg(feature = "dev-api")]
    pub(super) qa_performance_clock_active: bool,
    #[cfg(feature = "dev-api")]
    pub(super) qa_performance_position_secs: f64,
    /// OS media controls (MPRIS / `MediaPlayer`) — not available on iOS/tvOS
    #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
    pub(super) media_controls: Option<crate::media_controls::GpuiMediaControls>,
    /// Optional MIDI hardware bridge. Set when a supported controller was
    /// detected at startup; `None` when no device matched.
    pub(super) midi_input: Option<crate::app::midi_input::MidiInputService>,
    /// Plugin index the engine was last focused on, so we know when to
    /// rebuild the auto-map for a different plugin.
    pub(super) midi_focused_plugin: Option<usize>,
    /// Latest pointer position over the graph canvas during a palette drag,
    /// in canvas-element screen coordinates. The drop callback itself does
    /// not expose the target bounds, so `on_drag_move` records them while the
    /// drag is active.
    pub(crate) graph_canvas_drop_position: Option<(f32, f32)>,
}

#[cfg(feature = "dev-api")]
impl PlayerView {
    pub(crate) fn qa_update_frame_count(&self) -> u64 {
        self.update_frame_count
    }

    /// Advance the visible playback position on the normal GPUI executor
    /// while a QA performance capture is active. Rendered QA cannot rely on
    /// a physical audio device, so this deterministic clock exercises the
    /// same playback-state and root-view invalidation path at the production
    /// 100 ms cadence.
    pub(crate) fn qa_start_performance_playback_clock(
        &mut self,
        running: std::sync::Arc<std::sync::atomic::AtomicBool>,
        cx: &mut Context<Self>,
    ) {
        self.qa_performance_clock_active = true;
        self.qa_performance_position_secs = self.state.read(cx).app.playback.position_secs;
        self.state.update(cx, |state, _cx| {
            state.app.playback.is_playing = true;
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                if !running.load(std::sync::atomic::Ordering::Acquire) {
                    break;
                }
                let result = this.update(cx, |view, cx| {
                    let requested_position = view.qa_performance_position_secs + 0.1;
                    let applied_position = view.state.update(cx, |state, _cx| {
                        state.app.playback.is_playing = true;
                        let duration = state.app.playback.display_duration_secs();
                        state.app.playback.position_secs = if duration.is_finite() && duration > 0.0
                        {
                            requested_position.min(duration)
                        } else {
                            requested_position
                        };
                        state.app.playback.position_secs
                    });
                    view.qa_performance_position_secs = applied_position;
                    if view.tick_snapshot_changed(cx) {
                        cx.notify();
                    }
                });
                if result.is_err() {
                    break;
                }
            }
            let _ = this.update(cx, |view, cx| {
                view.qa_performance_clock_active = false;
                view.state.update(cx, |state, _cx| {
                    state.app.playback.is_playing = false;
                });
                #[cfg(feature = "dev-api")]
                let qa_clock_owns_invalidation = view.qa_performance_clock_active;
                #[cfg(not(feature = "dev-api"))]
                let qa_clock_owns_invalidation = false;
                if !qa_clock_owns_invalidation && view.tick_snapshot_changed(cx) {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl PlayerView {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self::new_with_runtime(state, cx, true)
    }

    pub(crate) fn interface_model_menu(&self) -> (bool, Option<usize>) {
        (
            self.window_state.interface_model_open,
            self.window_state.interface_model_highlight,
        )
    }

    pub(crate) fn set_interface_model_menu(&mut self, open: bool, highlight: Option<usize>) {
        self.window_state.interface_model_open = open;
        self.window_state.interface_model_highlight = highlight;
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "Display ratios, coordinates, and durations use approximate floating-point values"
    )]
    fn new_with_runtime(
        state: Entity<AppState>,
        cx: &mut Context<Self>,
        start_runtime: bool,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let volume_focus_handle = cx.focus_handle();
        let eq_chart_focus_handle = cx.focus_handle();
        let plugin_exact_entry_focus_handle = cx.focus_handle();

        // Keybinding capture must run before GPUI resolves an existing shortcut
        // into an action; element-level key handlers are too late for conflicts
        // such as F8 (Play/Pause). Hidden/runtime-free QA views deliberately do
        // not install interceptors because they share the application context.
        if start_runtime {
            let keybinding_state = state.clone();
            cx.intercept_keystrokes(move |event, _window, cx| {
                let (capturing, editing_action) = {
                    let state = keybinding_state.read(cx);
                    (
                        state.app.settings.keybindings.capturing,
                        state.app.settings.keybindings.editing_action.clone(),
                    )
                };
                if !capturing {
                    return;
                }
                let Some(editing_action) = editing_action else {
                    return;
                };

                let key = event.keystroke.key.as_str();
                if key == "tab" {
                    keybinding_state.update(cx, |state, _cx| {
                        state.app.settings.keybindings.capturing = false;
                    });
                    return;
                }
                if key == "escape" {
                    keybinding_state.update(cx, |state, cx| {
                        state.app.settings.keybindings.editing_action = None;
                        state.app.settings.keybindings.capturing = false;
                        state.app.settings.keybindings.pending_key_spec = None;
                        state.app.settings.keybindings.conflict = None;
                        cx.notify();
                    });
                    cx.stop_propagation();
                    return;
                }
                if matches!(key, "shift" | "control" | "alt" | "command" | "fn") {
                    cx.stop_propagation();
                    return;
                }

                let key_spec = event.keystroke.to_string();
                keybinding_state.update(cx, |state, cx| {
                    state.app.settings.keybindings.conflict = keybinding_conflict(
                        state.app.ui_state.keymap_preset,
                        &state.app.settings.keybindings.overrides,
                        &editing_action,
                        &key_spec,
                    )
                    .unwrap_or_else(|error| {
                        log::warn!("Could not capture keybinding: {error}");
                        None
                    });
                    state.app.settings.keybindings.pending_key_spec = Some(key_spec.clone());
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .detach();
        }

        // Initialize OS media controls (MPRIS on Linux, MediaPlayer on macOS/Windows)
        #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
        let media_controls = if start_runtime {
            match crate::media_controls::GpuiMediaControls::new() {
                Ok(mc) => {
                    log::info!("OS media controls initialized");
                    Some(mc)
                }
                Err(e) => {
                    log::warn!("Failed to initialize OS media controls: {e}");
                    None
                }
            }
        } else {
            None
        };

        // Subscribe to layout changes for granular re-renders
        let layout = state.read(cx).layout.clone();
        cx.subscribe(&layout, |_view, _, (), cx| {
            cx.notify();
        })
        .detach();

        // Note: We don't use cx.observe() + cx.notify() here because it can cause
        // re-entrant update issues when state is updated during effect processing.
        // The periodic timer below handles state updates and notify() calls.
        // Event handlers that update state should call cx.notify() directly.

        // Set up periodic update timer for playback position and loudness
        if start_runtime {
            cx.spawn(async move |this: WeakEntity<Self>, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    let result = this.update(cx, |view, cx| {
                        // Increment frame counter for throttling
                        view.update_frame_count = view.update_frame_count.wrapping_add(1);

                        // Collect data needed for infinite scroll check before state update
                        let scroll_check_data = (view.state.read(cx).app.ui_state.current_screen == Screen::Library).then(|| {
                            let scroll_y: f32 = view.scroll.library_grid.offset().y.into();
                            let state = view.state.read(cx);
                            let item_count = state.app.library_state.items_per_page;
                            let total_albums = state.app.filtered_albums().len();
                            let columns = state.app.library_state.library_columns.max(1);
                            let rows = item_count.div_ceil(columns);
                            let card_height = 220.0;
                            let estimated_height = rows as f32 * card_height;
                            let window_height = state.app.ui_state.window_height;
                            let scroll_position = scroll_y.abs();
                            let scrollable_distance = (estimated_height - window_height).max(0.0);
                            let remaining_scroll = scrollable_distance - scroll_position;
                            let needs_more_content = estimated_height < window_height * 2.0;
                            let near_bottom = remaining_scroll < 1000.0;

                            item_count < total_albums && (needs_more_content || near_bottom)
                        });

                        // Collect pending media control events (before state borrow)
                        #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
                        let media_events: Vec<
                            sotf_media_controls::MediaControlEvent,
                        > = view
                            .media_controls
                            .as_ref()
                            .map_or_default(|mc| std::iter::from_fn(|| mc.poll_event()).collect());
                        #[cfg(any(target_os = "ios", target_os = "tvos"))]
                        let media_events: Vec<()> = vec![];

                        // Drain any pending hardware MIDI messages before the
                        // main state update so resulting param changes ride
                        // through the same `pending_plugin_update` path as
                        // user-initiated edits.
                        if let Some(svc) = view.midi_input.as_ref() {
                            let messages = svc.drain();
                            if !messages.is_empty() {
                                let layout = svc.layout();
                                let last_focus = view.midi_focused_plugin;
                                let new_focus = view.state.update(cx, |state, _cx| {
                                    Self::dispatch_midi_messages(
                                        state, layout, last_focus, messages,
                                    )
                                });
                                view.midi_focused_plugin = new_focus;
                            }
                        }

                        // Consolidate all state updates into a single update call
                        // to avoid multiple observer triggers.
                        let frame_count = view.update_frame_count;
                        let compressor_cache = &mut view.compressor_engine_idx_cache;
                        let mut plugin_update_applied = false;
                        let mut capture_updated = false;
                        view.state.update(cx, |state, cx| {
                            let (playback_state, was_playing, has_snapshot) =
                                Self::sync_playback_data(state, frame_count, compressor_cache);

                            let ear_loop = &state.app.plugin_state.listening_test_state;
                            if state.app.ui_state.current_screen == Screen::ListeningTest
                                && ear_loop.eq_loop_enabled
                                && let Some((start, end)) = ear_loop.eq_loop_range
                                && state.app.playback.position_secs >= end
                                && let Err(error) = state.player.seek(start)
                            {
                                log::warn!("Failed to seek ear-training loop: {error}");
                            }

                            plugin_update_applied |=
                                Self::poll_plugin_update_acknowledgement(state);
                            // Input fingerprints include measurement curves. Rescan
                            // them at control cadence, while processing navigation
                            // cleanup and pending updates on every tick.
                            if let Err(error) =
                                state.app.synchronize_headphone_audition_with_input_check(
                                    frame_count.is_multiple_of(10),
                                )
                            {
                                state.app.ui_state.toast_message =
                                    Some(crate::app::ToastMessage::error(error));
                            }
                            if state.app.plugin_state.update_state.pending_ack.is_some()
                                && state
                                    .app
                                    .plugin_state
                                    .update_state
                                    .pending_plugin_update
                                    .is_some()
                            {
                                // Rebuild the latest desired graph after acknowledgement so edits
                                // to different parameters cannot be lost while the actor is busy.
                                state.app.plugin_state.update_state.pending_plugin_update =
                                    Some(crate::app::types::PluginUpdateType::Structural);
                            }
                            if state.app.plugin_state.update_state.pending_ack.is_none()
                                && let Some(update_type) = state
                                    .app
                                    .plugin_state
                                    .update_state
                                    .pending_plugin_update
                                    .take()
                            {
                                log::warn!(
                                    "[GPUI] Applying pending plugin update: {update_type:?}"
                                );
                                // Structural plugin graph changes invalidate
                                // the compressor index cache.
                                *compressor_cache = None;
                                Self::apply_plugin_update(state, update_type);
                                plugin_update_applied = true;
                            }
                            if state.app.plugin_state.update_state.pending_ack.is_none()
                                && state
                                    .app
                                    .plugin_state
                                    .update_state
                                    .pending_plugin_update
                                    .is_none()
                                && let Some(action) = state
                                    .app
                                    .plugin_state
                                    .update_state
                                    .pending_actions
                                    .pop_front()
                            {
                                if state.app.plugin_state.update_state.action_topology_unavailable {
                                    state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                                        "Profile action needs an active plugin graph. Apply the graph before trying again.".to_string(),
                                    ));
                                    #[cfg(feature = "dev-api")]
                                    {
                                        Self::record_action_rejection(
                                            state, &action, "plugin graph has no active engine",
                                        );
                                    }
                                } else {
                                    Self::apply_plugin_update(state, action);
                                }
                                plugin_update_applied = true;
                            }

                            #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
                            for event in &media_events {
                                Self::handle_media_control_event(state, event);
                            }

                            #[cfg(target_os = "ios")]
                            Self::drain_ios_remote_commands(state);

                            if state.app.playback.is_playing && playback_state.is_playing {
                                state.app.check_and_record_play();
                            }

                            Self::handle_engine_state(state, &playback_state, was_playing);
                            if has_snapshot {
                                Self::handle_gapless_prequeue(state, &playback_state);
                            }
                            Self::tick_background_tasks(state);
                            capture_updated = state.app.measurement_state.poll_capture();
                            if Self::finish_pending_audio_apply(state, cx) {
                                plugin_update_applied = true;
                            }
                            state.app.refresh_scheduled_theme();
                        });

                        // Acknowledgements change pending/disabled plugin and audition
                        // controls even when playback is idle. Capture progress and
                        // completion also change controls without playback activity.
                        // The compact tick snapshot
                        // does not include those editor states; invalidate it explicitly.
                        // The QA clock also consumes this gate on its next frame.
                        if plugin_update_applied || capture_updated {
                            view.last_tick_snapshot = None;
                        }

                        // Background stats computation (outside state update)
                        let (needs_stats, is_stats_computing) = {
                            let state = view.state.read(cx);
                            (
                                !state.app.library_view.stats.valid,
                                state.app.library_view.stats_computing,
                            )
                        };
                        if needs_stats && !is_stats_computing {
                            view.compute_library_stats_async(cx);
                        }

                        // Infinite scroll - load more albums if needed (outside state update)
                        if scroll_check_data == Some(true) {
                            view.load_more_albums(cx);
                        }

                        #[cfg(target_os = "android")]
                        crate::android_playback::publish_media_state(&view.state.read(cx).app);
                        // Update OS media controls metadata (outside state update)
                        #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
                        if let Some(mc) = view.media_controls.as_mut() {
                            let state = view.state.read(cx);
                            crate::media_controls::update_media_controls(
                                mc,
                                &state.app,
                                state.app.playback.position_secs,
                            );
                        }

                        // Only notify if observable state actually changed.
                        // `Render::render` re-runs the entire view tree on every
                        // notify, so idle screens at 100 ms tick rate would
                        // otherwise re-render 10×/s for nothing.
                        #[cfg(feature = "dev-api")]
                        let qa_clock_owns_invalidation = view.qa_performance_clock_active;
                        #[cfg(not(feature = "dev-api"))]
                        let qa_clock_owns_invalidation = false;
                        if !qa_clock_owns_invalidation && view.tick_snapshot_changed(cx) {
                            cx.notify();
                        }
                    });
                    // Exit the loop if the view is no longer valid
                    if result.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }

        // Best-effort hardware MIDI bridge. iOS/tvOS use the manager_stub
        // which always returns no devices, so this is harmless on those
        // targets.
        let midi_input = if start_runtime {
            crate::app::midi_input::try_start()
        } else {
            None
        };

        Self {
            state,
            focus_handle,
            command_palette: None,
            volume_focus_handle,
            eq_chart_focus_handle,
            plugin_exact_entry_focus_handle,
            last_saved_window_bounds: None,
            scroll: ViewScrollHandles {
                library_grid: ScrollHandle::new(),
                library_screen: ScrollHandle::new(),
                home: ScrollHandle::new(),
                playlists: ScrollHandle::new(),
                spectrum: ScrollHandle::new(),
                routing: ScrollHandle::new(),
                studio_workspace: ScrollHandle::new(),
                rack_modules: ScrollHandle::new(),
                rack_detail: ScrollHandle::new(),
                controller_grid: ScrollHandle::new(),
                matrix_grid: ScrollHandle::new(),
                graph_matrix_grid: ScrollHandle::new(),
                graph_matrix_grid_owner: RefCell::new(None),
                rack_detail_owner: RefCell::new(None),
                rack_config: ScrollHandle::new(),
                rack_add_menu: ScrollHandle::new(),
                listening_practice: ScrollHandle::new(),
                listening_courses: ScrollHandle::new(),
                listening_history: ScrollHandle::new(),
                listening_comparison: ScrollHandle::new(),
                preferences: ScrollHandle::new(),
                recording: ScrollHandle::new(),
                room_eq: ScrollHandle::new(),
                headphone_eq: ScrollHandle::new(),
                spinorama_eq: ScrollHandle::new(),
            },
            spectrum_plot_size: None,
            window_state: ViewWindowState {
                needs_initial_focus: start_runtime,
                suppress_geometry_sync: !start_runtime,
                navigation_focus: cx.focus_handle(),
                compact_navigation: None,
                interface_model_open: false,
                interface_model_highlight: None,
            },
            update_frame_count: 0,
            geometry_save_task: None,
            geometry_save_pending: false,
            geometry_save_sequence: 0,
            pending_geometry_save: std::sync::Arc::new(parking_lot::Mutex::new(None)),
            compressor_engine_idx_cache: None,
            evaluating_derived_cache: std::cell::RefCell::default(),
            last_tick_snapshot: None,
            #[cfg(feature = "dev-api")]
            qa_performance_clock_active: false,
            #[cfg(feature = "dev-api")]
            qa_performance_position_secs: 0.0,
            #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
            media_controls,
            midi_input,
            midi_focused_plugin: None,
            graph_canvas_drop_position: None,
        }
    }

    /// Builds the real player view without activating an off-screen QA window.
    #[cfg(feature = "visual-qa")]
    pub fn new_for_visual_qa(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self::new_with_runtime(state, cx, false)
    }

    /// Spawn a background task to compute library statistics
    pub(crate) fn compute_library_stats_async(&self, cx: &mut Context<Self>) {
        let (albums, pending_stats) = {
            let state = self.state.read(cx);
            (
                state.app.library_state.library.albums.clone(),
                std::sync::Arc::clone(&state.app.library_view.pending_stats),
            )
        };

        // Mark as computing
        self.state.update(cx, |state, _cx| {
            state.app.library_view.stats_computing = true;
        });

        // Spawn background task
        cx.background_executor()
            .spawn(async move {
                log::info!("[Stats] Starting background stats computation...");
                let start = std::time::Instant::now();

                // Run expensive O(N) computation
                let stats = crate::app::App::compute_library_stats_static(&albums);

                let duration = start.elapsed();
                log::info!("[Stats] Background stats computation complete in {duration:?}");

                // Store result for main loop to pick up
                *pending_stats.lock() = Some(stats);
            })
            .detach();
    }

    /// Drain MIDI messages from the hardware bridge into plugin parameter
    /// updates via `MidiMappingEngine`. Returns the plugin index the engine
    /// is now focused on (for cache-invalidation in the caller).
    ///
    /// Skips when no plugin is focused (engine has nothing to map onto)
    /// and silently drops messages when the focused plugin has no params.
    pub(super) fn dispatch_midi_messages(
        state: &mut AppState,
        layout: sotf_audio_player_midi::ControllerLayout,
        last_focus: Option<usize>,
        messages: Vec<sotf_audio_player_midi::MidiMessage>,
    ) -> Option<usize> {
        use sotf_audio_player_midi::MappingAction;

        // Install the layout exactly once. set_layout() is idempotent on
        // the inner Option but we avoid the clone on every tick.
        if state.app.plugin_state.midi_mapping.layout().is_none() {
            state.app.plugin_state.midi_mapping.set_layout(layout);
        }

        let focused = state.app.plugin_state.editing_plugin_index?;

        // Snapshot the focused plugin's params so we can release the borrow
        // on `plugin_state.graph` before mutably borrowing `midi_mapping`.
        let (plugin_type_name, params) = {
            let plugins = state.app.plugin_state.graph.plugins();
            let plugin = plugins.get(focused)?;
            (
                plugin.settings.plugin_type().name().to_string(),
                plugin.settings.param_specs().to_vec(),
            )
        };

        // Re-focus the engine when the plugin selection changed so the
        // auto-mapped bindings target the new param set.
        if last_focus != Some(focused) {
            state.app.plugin_state.midi_mapping.on_plugin_focus(
                &plugin_type_name,
                &params,
                focused,
            );
        }

        for msg in messages {
            let action = state
                .app
                .plugin_state
                .midi_mapping
                .handle_midi(&msg, &params);
            match action {
                MappingAction::SetParam {
                    plugin_index,
                    param_index,
                    value,
                } => {
                    state.app.set_plugin_param(plugin_index, param_index, value);
                }
                MappingAction::AdjustParam { .. } => {
                    // Relative encoders aren't auto-mapped on the supported
                    // controllers (Xone:K2 / LCXL pots and faders are
                    // absolute). Drop relative deltas with a debug log so
                    // we notice if a future controller surfaces them.
                    log::debug!("MIDI: AdjustParam dropped (relative encoders unsupported)");
                }
                MappingAction::PagePrev
                | MappingAction::PageNext
                | MappingAction::LearnComplete { .. }
                | MappingAction::Unmapped => {
                    // Engine has already mutated `mapping.current_page`.
                    // Re-render is implicit via cx.notify() in the tick.
                }
            }
        }

        Some(focused)
    }

    #[cfg(target_os = "ios")]
    pub(super) fn drain_ios_remote_commands(state: &mut AppState) {
        if let Ok(receiver) = ios_iamf_diagnostics().1.lock()
            && let Ok(message) = receiver.try_recv()
        {
            state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(message));
        }
        for _ in 0..32 {
            // SAFETY: implemented by the iOS crate in the final app binary.
            // It returns one small integer command and never hands out Rust
            // references across the FFI boundary.
            match unsafe { sotf_ios_pop_remote_command() } {
                0 => break,
                1 => Self::handle_ios_queue_navigation(state, true),
                2 => Self::handle_ios_queue_navigation(state, false),
                3 => {
                    Self::handle_ios_imported_files(state);
                }
                4 => {
                    Self::handle_ios_scanned_qr(state);
                }
                5 => {
                    Self::handle_ios_dynamic_type_change(state);
                }
                6 => {
                    Self::handle_ios_memory_warning(state);
                }
                7 => {
                    Self::handle_ios_low_power_mode_change(state, true);
                }
                8 => {
                    Self::handle_ios_low_power_mode_change(state, false);
                }
                other => {
                    log::warn!("[iOS] unknown remote command code: {other}");
                    break;
                }
            }
        }
        if state.app.scan.needs_rescan
            && !state.app.library_state.scan_in_progress
            && let Err(err) = state.app.scan_library()
        {
            state.app.scan.needs_rescan = false;
            state.app.ui_state.toast_message = Some(crate::app::ToastMessage::warning(format!(
                "Could not scan the imported music: {err}"
            )));
        }
    }

    #[cfg(target_os = "ios")]
    pub(super) fn handle_ios_dynamic_type_change(state: &mut AppState) {
        // SAFETY: implemented by app-ios and returns 0.0 when no payload is queued.
        let scale = unsafe { sotf_ios_take_dynamic_type_scale() };
        if scale > 0.0 {
            state.app.ui_state.font_scale = scale.clamp(0.5, 2.0);
            recalculate_pagination_for_state(state, true);
            state.app.ui_state.toast_message = Some(crate::app::ToastMessage::info(
                "Updated text size from iOS Dynamic Type.",
            ));
        }
    }

    #[cfg(target_os = "ios")]
    pub(super) fn handle_ios_memory_warning(state: &mut AppState) {
        state.app.library_state.invalidate_cache();
        state.app.remote.album_cache.invalidate_all();
        state.app.remote.clear_remote_album_page();
        state.app.ui_state.toast_message = Some(crate::app::ToastMessage::warning(
            "iOS memory warning received; released cached library artwork.",
        ));
    }

    #[cfg(target_os = "ios")]
    pub(super) fn handle_ios_low_power_mode_change(state: &mut AppState, enabled: bool) {
        state.app.ui_state.reduce_motion = enabled;
        state.app.ui_state.toast_message = Some(if enabled {
            crate::app::ToastMessage::info("Low Power Mode enabled; reduced motion is active.")
        } else {
            crate::app::ToastMessage::info("Low Power Mode disabled; restored motion setting.")
        });
    }

    #[cfg(target_os = "ios")]
    pub(super) fn handle_ios_imported_files(state: &mut AppState) {
        // SAFETY: implemented by app-ios in the final binary. It returns an
        // owned C string allocated by Rust, or NULL on serialization failure.
        let raw = unsafe { sotf_ios_take_imported_files_json() };
        if raw.is_null() {
            return;
        }
        let json = {
            // SAFETY: `raw` is non-null and points to a NUL-terminated string
            // until we release it below.
            unsafe { std::ffi::CStr::from_ptr(raw) }
                .to_string_lossy()
                .into_owned()
        };
        // SAFETY: release the string returned by `sotf_ios_take_imported_files_json`.
        unsafe {
            sotf_ios_string_free(raw);
        }

        let paths: Vec<String> = match serde_json::from_str(&json) {
            Ok(paths) => paths,
            Err(err) => {
                log::warn!("[iOS] failed to parse imported file paths: {err}");
                return;
            }
        };
        // DocumentPicker copies every selected item under the registered Music directory.
        // Even an existing directory needs a fresh scan after a copy.
        state.app.scan.needs_rescan |= !paths.is_empty();
        let iamf_paths: Vec<_> = paths
            .into_iter()
            .filter(|path| {
                std::path::Path::new(path)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("iamf"))
            })
            .collect();
        if !iamf_paths.is_empty() {
            let sender = ios_iamf_diagnostics().0.clone();
            std::thread::spawn(move || {
                for path in iamf_paths {
                    if let Err(error @ sotf_audio::AudioDecoderError::UnsupportedCodec(_)) =
                        sotf_audio::probe_file(path)
                    {
                        let _ = sender.send(error.to_string());
                    }
                }
            });
        }
    }

    #[cfg(target_os = "ios")]
    pub(super) fn handle_ios_scanned_qr(state: &mut AppState) {
        // SAFETY: implemented by app-ios in the final binary. It returns an
        // owned C string allocated by Rust, or NULL if no QR payload is queued.
        let raw = unsafe { sotf_ios_take_scanned_qr_payload() };
        if raw.is_null() {
            return;
        }
        let payload = {
            // SAFETY: `raw` is non-null and points to a NUL-terminated string
            // until we release it below.
            unsafe { std::ffi::CStr::from_ptr(raw) }
                .to_string_lossy()
                .into_owned()
        };
        // SAFETY: release the string returned by `sotf_ios_take_scanned_qr_payload`.
        unsafe {
            sotf_ios_string_free(raw);
        }

        match state.app.add_remote_server_from_qr_payload(&payload) {
            Ok(server_id) => {
                log::info!("[iOS] Added SOTF remote server from QR code: {server_id}");
            }
            Err(err) => {
                log::warn!("[iOS] Failed to add SOTF server from QR code: {err}");
                state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(err));
            }
        }
    }

    #[cfg(target_os = "ios")]
    pub(super) fn handle_ios_queue_navigation(state: &mut AppState, next: bool) {
        if let Err(e) = state.player.cancel_next() {
            log::warn!("Player cancel_next failed: {e}");
        }

        let from_index = state.app.playback.current_queue_index;
        let source = if next {
            state.app.next_track()
        } else {
            state.app.previous_track()
        };

        if let Some(source) = source {
            Self::play_track(state, source);
            if let Some(to_index) = state.app.playback.current_queue_index {
                let trigger = if next {
                    crate::app::state::TrackChangeTrigger::NextTrack
                } else {
                    crate::app::state::TrackChangeTrigger::PrevTrack
                };
                state
                    .app
                    .record_track_changed(from_index, to_index, trigger);
            }
        } else if next {
            state.app.playback.is_playing = false;
        }
    }

    pub(super) fn open_config(&mut self, _: &OpenConfig, _: &mut Window, cx: &mut Context<Self>) {
        self.switch_screen(Screen::Settings, cx);
    }

    pub(crate) fn quit_app(&mut self, _: &QuitApp, window: &mut Window, cx: &mut Context<Self>) {
        log::info!("Quit requested - saving config and stopping services...");

        // Save window geometry before quitting
        let window_bounds = window.bounds();
        let geometry = crate::config::WindowGeometry {
            x: window_bounds.origin.x.into(),
            y: window_bounds.origin.y.into(),
            width: window_bounds.size.width.into(),
            height: window_bounds.size.height.into(),
        };

        self.state.update(cx, |state, cx| {
            let layout = state.layout.read(cx);
            // Save configuration
            if let Err(e) = state.app.save_config_with_geometry(layout, Some(geometry)) {
                log::error!("Failed to save config on quit: {e}");
            }

            // Stop background managers
            state.app.scan.ctrl.stop_all();

            // Stop audio playback - this stops the audio engine threads
            if let Err(e) = state.player.stop() {
                log::error!("Failed to stop player on quit: {e}");
            }
        });

        // On iOS, apps don't quit — save state and let iOS manage lifecycle.
        // Audio continues in background via UIBackgroundModes=audio.
        #[cfg(any(target_os = "ios", target_os = "tvos"))]
        {
            log::info!("iOS/tvOS: state saved, returning to background");
            return;
        }

        #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
        {
            log::info!("Services stopped, requesting GPUI quit...");

            // Request GPUI to quit
            cx.quit();

            // Give GPUI and background threads a very short time to clean up
            // before forcing exit (to ensure we don't hang indefinitely)
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(500));
                log::info!("Cleanup timeout reached, forcing exit");
                std::process::exit(0);
            });
        }
    }

    pub(super) fn select_theme(
        &mut self,
        action: &SelectTheme,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, cx| {
            state.app.set_theme(action.theme_id);
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    pub(super) fn select_community_theme(
        &mut self,
        action: &SelectCommunityTheme,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, cx| {
            state.app.set_community_theme(action.theme_id);
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    pub(super) fn cycle_theme(&mut self, _: &CycleTheme, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            state.app.next_theme();
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    pub(super) fn select_design(
        &mut self,
        action: &SelectDesign,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let system = action.language.map_or_else(
            gpui_design::DesignSystem::platform_default,
            gpui_design::DesignSystem::for_language,
        );
        cx.set_global(gpui_design::DesignSystemState::with_system(
            crate::app::theme::platform_design_system(system),
        ));
        self.state.update(cx, |state, cx| {
            state.app.ui_state.design_language =
                action.language.map(|language| language.as_str().to_owned());
            let layout = state.layout.read(cx);
            if let Err(error) = state.app.save_config(layout) {
                log::error!("Failed to save config: {error}");
            }
            cx.notify();
        });
        cx.notify();
    }

    pub(super) fn set_design_system(
        &mut self,
        name: &str,
        system: gpui_design::DesignSystem,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.set_global(gpui_design::DesignSystemState::with_system(
            crate::app::theme::platform_design_system(system),
        ));
        self.state.update(cx, |state, cx| {
            state.app.ui_state.design_language = Some(name.to_string());
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    pub(super) fn set_design_neutral(
        &mut self,
        _: &SetDesignNeutral,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_design_system("neutral", gpui_design::DesignSystem::neutral(), window, cx);
    }

    pub(super) fn set_design_apple_hig(
        &mut self,
        _: &SetDesignAppleHig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_design_system(
            "apple_hig",
            gpui_design::DesignSystem::apple_hig(),
            window,
            cx,
        );
    }

    pub(super) fn set_design_material3(
        &mut self,
        _: &SetDesignMaterial3,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_design_system(
            "material3",
            gpui_design::DesignSystem::material3(),
            window,
            cx,
        );
    }

    pub(super) fn set_design_fluent(
        &mut self,
        _: &SetDesignFluent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_design_system("fluent", gpui_design::DesignSystem::fluent(), window, cx);
    }

    pub(super) fn cycle_language(
        &mut self,
        _: &CycleLanguage,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, cx| {
            state.app.next_language();
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    pub(super) fn increase_font_size(
        &mut self,
        _: &IncreaseFontSize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, cx| {
            // Increase by 10%, max 2.0 (200%)
            state.app.ui_state.font_scale = (state.app.ui_state.font_scale * 1.1).min(2.0);
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        self.recalculate_pagination(cx, true);
        cx.notify();
    }

    pub(super) fn decrease_font_size(
        &mut self,
        _: &DecreaseFontSize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, cx| {
            // Decrease by 10%, min 0.5 (50%)
            state.app.ui_state.font_scale = (state.app.ui_state.font_scale / 1.1).max(0.5);
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        self.recalculate_pagination(cx, true);
        cx.notify();
    }

    pub(super) fn reset_font_size(
        &mut self,
        _: &ResetFontSize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, cx| {
            state.app.ui_state.font_scale = 1.0;
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::error!("Failed to save config: {e}");
            }
        });
        self.recalculate_pagination(cx, true);
        cx.notify();
    }

    pub(super) fn toggle_search(
        &mut self,
        _: &ToggleSearch,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            if state.app.ui_state.input_mode == crate::app::InputMode::Search {
                log::info!("toggle_search: exiting search mode");
                state.app.ui_state.input_mode = crate::app::InputMode::Normal;
            } else {
                log::info!("toggle_search: entering search mode");
                state.app.ui_state.input_mode = crate::app::InputMode::Search;
                state.app.clear_library_search();
            }
        });

        if self.state.read(cx).app.ui_state.input_mode != crate::app::InputMode::Search {
            #[cfg(any(target_os = "ios", target_os = "tvos"))]
            gpui_ios::hide_keyboard();
        }
        cx.notify();
    }

    pub(super) fn toggle_command_palette(
        &mut self,
        _: &ToggleCommandPalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input_mode = self.state.read(cx).app.ui_state.input_mode;
        if input_mode == crate::app::InputMode::CommandPalette {
            self.close_command_palette(window, cx);
            return;
        }

        // Do not steal a chord from an active text or number editor. The
        // palette itself is a text-input mode once opened.
        if input_mode.is_text_input() || gpui_ui_kit::is_number_input_editing() {
            return;
        }

        let focus_handle = cx.focus_handle();
        self.command_palette = Some(CommandPaletteState {
            query: String::new(),
            selected_index: 0,
            focus_handle: focus_handle.clone(),
        });
        self.state.update(cx, |state, _| {
            state.app.ui_state.input_mode = crate::app::InputMode::CommandPalette;
            state.app.ui_state.context_menu = None;
            state.app.ui_state.active_menu = crate::app::ActiveMenu::None;
        });
        focus_handle.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn command_palette_commands(
        &self,
        cx: &Context<Self>,
    ) -> Vec<crate::app::keybindings::CommandPaletteCommand> {
        let state = self.state.read(cx);
        let preset = state.app.ui_state.keymap_preset;
        let language = state.app.ui_state.language;
        let query = self
            .command_palette
            .as_ref()
            .map_or_default(|palette| palette.query.as_str());
        let text = crate::app::i18n::KeybindingTranslations::for_language(language);
        crate::app::keybindings::search_command_palette_commands(
            preset,
            query,
            |action| text.action_description(action),
            |category| text.category_name(category),
        )
    }

    pub(crate) fn set_command_palette_selection(&mut self, selected_index: usize) {
        if let Some(palette) = self.command_palette.as_mut() {
            palette.selected_index = selected_index;
        }
    }

    pub(crate) fn close_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.command_palette = None;
        self.state.update(cx, |state, _| {
            if state.app.ui_state.input_mode == crate::app::InputMode::CommandPalette {
                state.app.ui_state.input_mode = crate::app::InputMode::Normal;
            }
        });
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn execute_command_palette_action(
        &mut self,
        action_name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let preset = self.state.read(cx).app.ui_state.keymap_preset;
        let Some(action) = crate::app::keybindings::command_palette_action(preset, action_name)
        else {
            return;
        };
        self.close_command_palette(window, cx);
        window.dispatch_action(action, cx);
    }

    pub(crate) fn handle_command_palette_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let command_count = self.command_palette_commands(cx).len();
        let key = event.keystroke.key.as_str();

        match key {
            "escape" => self.close_command_palette(window, cx),
            "backspace" => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.query.pop();
                    palette.selected_index = 0;
                }
                cx.notify();
            }
            "up" => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.selected_index = palette.selected_index.saturating_sub(1);
                }
                cx.notify();
            }
            "down" => {
                if let Some(palette) = self.command_palette.as_mut()
                    && command_count > 0
                {
                    palette.selected_index = (palette.selected_index + 1).min(command_count - 1);
                }
                cx.notify();
            }
            "home" => {
                self.set_command_palette_selection(0);
                cx.notify();
            }
            "end" => {
                self.set_command_palette_selection(command_count.saturating_sub(1));
                cx.notify();
            }
            "enter" => {
                let action_name = self.command_palette.as_ref().and_then(|palette| {
                    self.command_palette_commands(cx)
                        .get(palette.selected_index)
                        .map(|command| command.action_name)
                });
                if let Some(action_name) = action_name {
                    self.execute_command_palette_action(action_name, window, cx);
                }
            }
            _ => {
                let modifiers = event.keystroke.modifiers;
                if !modifiers.control
                    && !modifiers.platform
                    && !modifiers.alt
                    && let Some(text) = event.keystroke.key_char.as_ref()
                    && !text.chars().any(char::is_control)
                {
                    if let Some(palette) = self.command_palette.as_mut() {
                        palette.query.push_str(text);
                        palette.selected_index = 0;
                    }
                    cx.notify();
                }
            }
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    pub(super) fn cancel(&mut self, _: &Cancel, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.read(cx).app.ui_state.current_screen == Screen::Studio
            && self.state.read(cx).app.ui_state.input_mode == crate::app::InputMode::Normal
            && !self
                .state
                .read(cx)
                .app
                .ui_state
                .navigation
                .studio_picker_open
            && !self.state.read(cx).app.ui_state.show_studio_menu
            && self
                .state
                .read(cx)
                .app
                .plugin_state
                .plugin_ui_state
                .eq_band_popup_open
            && self.state.read(cx).app.plugin_state.editing_plugin_index
                == Some(self.state.read(cx).app.plugin_state.selected_plugin_index)
            && self
                .state
                .read(cx)
                .app
                .plugin_state
                .graph
                .plugins()
                .get(self.state.read(cx).app.plugin_state.selected_plugin_index)
                .is_some_and(|plugin| {
                    plugin.settings.plugin_type() == sotf_audio_player::PluginType::EQ
                })
        {
            self.state.update(cx, |state, _| {
                let ui = &mut state.app.plugin_state.plugin_ui_state;
                if ui.eq_filter_type_open {
                    ui.eq_filter_type_open = false;
                    ui.eq_filter_type_highlight = None;
                } else {
                    ui.eq_band_popup_open = false;
                }
            });
            let band = self.state.read(cx).app.plugin_state.selected_eq_band;
            let band_focus = gpui_ui_kit::Button::focus_handle_for(("eq-band-chip", band), cx);
            band_focus.focus(window, cx);
            cx.notify();
            return;
        }
        if self.state.read(cx).app.ui_state.current_screen == Screen::Library
            && self.state.read(cx).app.library_state.sort_menu_open
        {
            self.state.update(cx, |state, _| {
                state.app.library_state.sort_menu_open = false;
                state.app.library_state.sort_highlighted_index = None;
            });
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if self.state.read(cx).app.ui_state.current_screen == Screen::Streams
            && self.state.read(cx).app.ui_state.input_mode == crate::app::InputMode::Normal
            && self.state.read(cx).app.stream_state.editor_open
        {
            self.state
                .update(cx, |state, _| state.app.stream_state.clear_editor());
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if self.state.read(cx).app.ui_state.current_screen == Screen::Library
            && self.state.read(cx).app.ui_state.input_mode == crate::app::InputMode::Normal
            && self.state.read(cx).app.library_state.album_detail.is_some()
        {
            self.close_album_detail(window, cx);
            return;
        }

        if self.state.read(cx).app.ui_state.input_mode == crate::app::InputMode::CommandPalette {
            self.close_command_palette(window, cx);
            return;
        }
        if self
            .state
            .read(cx)
            .app
            .ui_state
            .navigation
            .studio_picker_open
        {
            self.state.update(cx, |state, _| {
                state.app.ui_state.navigation.studio_picker_open = false;
                state.app.ui_state.navigation.studio_picker_highlight = None;
            });
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if self
            .state
            .read(cx)
            .app
            .measurement_state
            .headphone_eq_state
            .dropdowns
            .target_open
        {
            self.state.update(cx, |state, _| {
                let dropdowns = &mut state.app.measurement_state.headphone_eq_state.dropdowns;
                dropdowns.target_open = false;
                dropdowns.target_highlight = None;
            });
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if self.state.read(cx).app.ui_state.show_studio_menu {
            self.state.update(cx, |state, _| {
                state.app.ui_state.show_studio_menu = false;
                state.app.ui_state.navigation.compact_highlight = None;
            });
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if self.state.read(cx).app.ui_state.current_screen == Screen::PluginGraph
            && self
                .state
                .read(cx)
                .app
                .plugin_state
                .graph_state
                .connection_form
                .open
                .is_some()
        {
            self.state.update(cx, |state, _| {
                state.app.plugin_state.graph_state.connection_form.open = None;
            });
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        if self.state.read(cx).app.ui_state.current_screen == Screen::Settings
            && self.state.read(cx).app.ui_state.input_mode == crate::app::InputMode::Normal
        {
            let root_focused = self.focus_handle.is_focused(window);
            self.state.update(cx, |state, _| {
                let navigation = &mut state.app.settings.navigation;
                let dropdowns = &state.app.audio_device_state.hal_dropdowns;
                if navigation.category_open {
                    navigation.category_open = false;
                } else if state.app.audio_device_state.output_ui.open {
                    state.app.audio_device_state.output_ui.open = false;
                    state.app.audio_device_state.output_ui.highlight = None;
                } else if dropdowns.sample_rate_open
                    || dropdowns.channel_count_open
                    || dropdowns.buffer_size_open
                {
                    state.app.audio_device_state.close_hal_dropdowns();
                } else if navigation.close_pending {
                    navigation.close_pending = false;
                } else if root_focused {
                    Self::request_preferences_close(&mut state.app);
                }
            });
            // Escape from a child first restores screen focus, preserving the
            // setting value and unrelated Library search. A second Escape
            // requests closing and goes through the same dirty-draft guard as Done.
            self.focus_handle.focus(window, cx);
            cx.notify();
            return;
        }
        let cancels_graph_connection = {
            let state = self.state.read(cx);
            state.app.ui_state.current_screen == Screen::PluginGraph
                && state
                    .app
                    .plugin_state
                    .graph_state
                    .keyboard_connect_source
                    .is_some()
        };
        if cancels_graph_connection {
            self.state.update(cx, |state, _| {
                state.app.plugin_state.graph_state.keyboard_connect_source = None;
                state.app.plugin_state.graph_state.keyboard_target_port = 0;
            });
            cx.notify();
            return;
        }
        let cancels_listening_preparation = {
            let state = self.state.read(cx);
            state.app.ui_state.current_screen == Screen::ListeningTest
                && state.app.ui_state.input_mode == crate::app::InputMode::Normal
                && state
                    .app
                    .plugin_state
                    .plugin_ui_state
                    .listening_workspace
                    .preparation_request
                    .is_some()
        };
        if cancels_listening_preparation {
            self.cancel_listening_preparation(cx);
            return;
        }
        let was_search =
            self.state.read(cx).app.ui_state.input_mode == crate::app::InputMode::Search;
        let mut keep_graph_modal_open = false;
        self.state.update(cx, |state, _cx| {
            if state.app.ui_state.input_mode == crate::app::InputMode::EditingPluginNode {
                let graph_state = &state.app.plugin_state.graph_state;
                let current_settings = graph_state
                    .editing_graph_node_uuid
                    .and_then(|uuid| {
                        state
                            .app
                            .plugin_state
                            .routing_controller()
                            .graph
                            .nodes
                            .get(&uuid)
                    })
                    .map(|node| &node.plugin.settings);
                let current_enabled = graph_state
                    .editing_graph_node_uuid
                    .and_then(|uuid| {
                        state
                            .app
                            .plugin_state
                            .routing_controller()
                            .graph
                            .nodes
                            .get(&uuid)
                    })
                    .map(|node| node.plugin.enabled);
                let settings_are_dirty =
                    graph_state.settings_are_dirty(current_settings, current_enabled);
                if graph_state.confirm_close_dirty {
                    state.app.plugin_state.graph_state.confirm_close_dirty = false;
                    keep_graph_modal_open = true;
                    return;
                }
                if settings_are_dirty {
                    state.app.plugin_state.graph_state.confirm_close_dirty = true;
                    keep_graph_modal_open = true;
                    return;
                }
                state.app.plugin_state.graph_state.clear_editing_context();
            }
            state.app.ui_state.input_mode = crate::app::InputMode::Normal;
            state.app.clear_library_search();
            state.app.input_state.directory_input.clear();
            state.app.input_state.apo_file_input.clear();
            state.app.input_state.sofa_file_input.clear();
            state.app.clear_autocomplete();
            state.app.dismiss_toast();
            state.app.ui_state.context_menu = None; // Close context menu
            state.app.ui_state.active_menu = crate::app::ActiveMenu::None; // Close dropdown menus
        });
        if keep_graph_modal_open {
            cx.notify();
            return;
        }
        if was_search {
            #[cfg(any(target_os = "ios", target_os = "tvos"))]
            gpui_ios::hide_keyboard();
        }
        cx.notify();
    }

    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    pub(super) fn toggle_library_view(
        &mut self,
        _: &ToggleLibraryView,
        _: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        // Grid view is the only view mode now, toggle is a no-op
    }

    pub(super) fn toggle_help(&mut self, _: &ToggleHelp, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            use crate::app::InputMode;
            if state.app.ui_state.input_mode == InputMode::Help {
                state.app.ui_state.input_mode = InputMode::Normal;
            } else {
                state.app.ui_state.input_mode = InputMode::Help;
            }
        });
        cx.notify();
    }

    pub(super) fn toggle_help_support(
        &mut self,
        _: &ToggleHelpSupport,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            use crate::app::InputMode;
            if state.app.ui_state.input_mode == InputMode::HelpSupport {
                state.app.ui_state.input_mode = InputMode::Normal;
            } else {
                state.app.ui_state.input_mode = InputMode::HelpSupport;
            }
        });
        cx.notify();
    }

    pub(super) fn toggle_screen_guide(
        &mut self,
        _: &ToggleScreenGuide,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            use crate::app::InputMode;
            if state.app.ui_state.input_mode == InputMode::ScreenGuide {
                state.app.ui_state.input_mode = InputMode::Normal;
            } else {
                state.app.ui_state.input_mode = InputMode::ScreenGuide;
            }
        });
        cx.notify();
    }

    pub(super) fn about(&mut self, _: &About, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            use crate::app::InputMode;
            if state.app.ui_state.input_mode == InputMode::About {
                state.app.ui_state.input_mode = InputMode::Normal;
            } else {
                state.app.ui_state.input_mode = InputMode::About;
            }
        });
        cx.notify();
    }

    pub(super) fn toggle_expand(
        &mut self,
        _: &ToggleExpand,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            if state.app.ui_state.current_screen == Screen::Queue {
                state.app.toggle_queue_item_expansion();
            }
        });
        cx.notify();
    }

    pub(super) fn previous_workflow_step(
        &mut self,
        _: &PreviousWorkflowStep,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _| {
            state.app.move_workflow_step(false);
        });
        cx.notify();
    }

    pub(super) fn next_workflow_step(
        &mut self,
        _: &NextWorkflowStep,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _| {
            state.app.move_workflow_step(true);
        });
        cx.notify();
    }

    pub(super) fn remove_item(&mut self, _: &RemoveItem, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            // Block if in text input mode
            if Self::is_text_input_mode(state.app.ui_state.input_mode) {
                return;
            }
            match state.app.ui_state.current_screen {
                Screen::Queue => {
                    let effect = state
                        .app
                        .remove_from_queue(state.app.queue_state.selected_index);
                    match effect {
                        QueuePlaybackEffect::Reload(source) | QueuePlaybackEffect::Play(source) => {
                            Self::play_track(state, source);
                        }
                        QueuePlaybackEffect::Stop => {
                            if let Err(e) = state.player.stop() {
                                log::warn!("[UI] Failed to stop player after queue removal: {e}");
                            }
                        }
                        QueuePlaybackEffect::None => {}
                    }
                }
                Screen::Studio => state
                    .app
                    .remove_plugin(state.app.plugin_state.selected_plugin_index),
                _ => {}
            }
        });
        cx.notify();
    }

    pub(super) fn clear_queue(&mut self, _: &ClearQueue, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.clear_queue();
        });
        cx.notify();
    }

    pub(super) fn fill_queue_magic(
        &mut self,
        _: &FillQueueMagic,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        log::info!("[UI] FillQueueMagic action handler triggered");
        self.state
            .update(cx, |state, _cx| match state.app.fill_queue_magic() {
                Ok(count) => {
                    log::info!("[UI] fill_queue_magic added {count} tracks");
                }
                Err(e) => {
                    log::error!("[UI] fill_queue_magic error: {e}");
                }
            });
        cx.notify();
    }

    pub(super) fn add_to_queue(&mut self, _: &AddToQueue, _: &mut Window, cx: &mut Context<Self>) {
        let screen = self.state.read(cx).app.ui_state.current_screen;
        if matches!(screen, Screen::Home | Screen::HomeShelf) {
            self.state.update(cx, |state, _| {
                crate::components::home::home_screen::queue_selected_home_album(state);
            });
            cx.notify();
            return;
        }
        if screen != Screen::Library {
            return;
        }
        let detail = self.state.read(cx).app.library_state.album_detail.clone();
        if let Some(album) = detail {
            self.state.update(cx, |state, _| {
                Self::apply_album_action(
                    state,
                    &album,
                    None,
                    crate::components::home::album_detail::AlbumAction::Append,
                );
            });
            cx.notify();
            return;
        }
        log::info!("[UI] AddToQueue action handler triggered");
        self.state
            .update(cx, |state, _cx| match state.app.add_album_to_queue() {
                Ok(Some(path)) => Self::play_track(state, path),
                Err(e) => {
                    log::warn!("[UI] Cannot add to queue: {e}");
                    state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(e));
                }
                _ => {}
            });
        cx.notify();
    }

    pub(super) fn play_now(&mut self, _: &PlayNow, _: &mut Window, cx: &mut Context<Self>) {
        log::info!("[UI] PlayNow action handler triggered");
        self.state
            .update(cx, |state, _cx| match state.app.play_album_now() {
                Ok(Some(path)) => Self::play_track(state, path),
                Err(e) => {
                    log::warn!("[UI] Cannot play album: {e}");
                    state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(e));
                }
                _ => {}
            });
        cx.notify();
    }

    pub(super) fn add_directory(
        &mut self,
        _: &AddDirectory,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // On iOS, present the native document picker instead of text input.
        // On tvOS, file import is not available (no document picker).
        #[cfg(target_os = "ios")]
        {
            unsafe extern "C" {
                fn sotf_ios_show_document_picker();
            }
            unsafe { sotf_ios_show_document_picker() };
            return;
        }

        #[cfg(target_os = "tvos")]
        {
            log::info!("tvOS: file import not available");
            return;
        }

        #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
        {
            self.state.update(cx, |state, _cx| {
                use crate::app::InputMode;
                // Enter add directory mode
                state.app.ui_state.input_mode = InputMode::AddDirectory;
                state.app.input_state.directory_input.clear();
                state.app.clear_autocomplete();
            });
            cx.notify();
        }
    }

    pub(super) fn scan_library(&mut self, _: &ScanLibrary, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            if Self::is_text_input_mode(state.app.ui_state.input_mode)
                || state.app.settings.library.picker_open
            {
                return;
            }
            // Start scan (this will be async in reality, but for now we do it synchronously)
            if let Err(e) = state.app.scan_library() {
                log::error!("Library scan failed: {e}");
                state.app.ui_state.toast_message =
                    Some(crate::app::ToastMessage::error(format!("Scan failed: {e}")));
            }
            // Save directories to config after successful scan
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::warn!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    /// Helper method to start library scan from settings screen
    pub(crate) fn start_library_scan(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            if let Err(e) = state.app.scan_library() {
                log::error!("Library scan failed: {e}");
                state.app.ui_state.toast_message =
                    Some(crate::app::ToastMessage::error(format!("Scan failed: {e}")));
            }
            // Save directories to config after successful scan
            let layout = state.layout.read(cx);
            if let Err(e) = state.app.save_config(layout) {
                log::warn!("Failed to save config: {e}");
            }
        });
        cx.notify();
    }

    pub(crate) fn play_track(state: &mut AppState, source: sotf_audio::decoder::AudioSource) {
        Self::play_track_at_with_mode(state, source, None, false);
    }

    pub(crate) fn play_track_smooth(
        state: &mut AppState,
        source: sotf_audio::decoder::AudioSource,
    ) {
        Self::play_track_at_with_mode(state, source, None, true);
    }

    /// Start the next queue entry, suspending incompatible plugins.
    pub(super) fn play_track_auto_advance_for_app(
        app: &mut crate::app::App,
        player: &crate::app::player_handle::PlayerHandle,
        source: sotf_audio::decoder::AudioSource,
    ) {
        let track_channels = app
            .playback
            .current_queue_index
            .and_then(|idx| app.queue_state.get(idx))
            .and_then(|item| item.current_track())
            .and_then(|track| track.channels)
            .unwrap_or(2) as usize;

        // Clear suspensions from previous track
        app.plugin_state.graph.clear_suspensions();
        app.plugin_state.graph.update_channel_dependent_plugins();

        let conflicts = app
            .plugin_state
            .graph
            .find_channel_conflicts(track_channels);
        if !conflicts.is_empty() {
            log::info!(
                "[GPUI] Auto-advance: suspending {} incompatible plugin(s) for {}ch track",
                conflicts.len(),
                track_channels
            );
            let indices: Vec<usize> = conflicts.iter().map(|c| c.index).collect();
            app.plugin_state.graph.suspend_plugins(&indices);
            app.plugin_state.graph.update_channel_dependent_plugins();
        }

        Self::play_track_at_inner_for_app(app, player, source, None, track_channels, false);
    }

    pub(crate) fn play_track_at(
        state: &mut AppState,
        source: sotf_audio::decoder::AudioSource,
        position: Option<f64>,
    ) {
        Self::play_track_at_with_mode(state, source, position, false);
    }

    pub(super) fn play_track_at_with_mode(
        state: &mut AppState,
        source: sotf_audio::decoder::AudioSource,
        position: Option<f64>,
        prefer_smooth_switch: bool,
    ) {
        let track_channels = state
            .app
            .playback
            .current_queue_index
            .and_then(|idx| state.app.queue_state.get(idx))
            .and_then(|item| item.current_track())
            .and_then(|track| track.channels)
            .unwrap_or(2) as usize;

        // Clear suspensions from previous track
        state.app.plugin_state.graph.clear_suspensions();
        state
            .app
            .plugin_state
            .graph
            .update_channel_dependent_plugins();

        // Check for channel conflicts with all fixed-channel plugins
        let conflicts = state
            .app
            .plugin_state
            .graph
            .find_channel_conflicts(track_channels);
        if !conflicts.is_empty() {
            log::info!(
                "[GPUI] Channel conflict: {}ch file with {} incompatible plugin(s)",
                track_channels,
                conflicts.len()
            );
            state.app.modal.channel_conflicts = conflicts;
            state.app.modal.channel_conflict_path = Some(source);
            state.app.modal.channel_conflict_track_channels = track_channels;
            state.app.ui_state.input_mode = crate::app::InputMode::ChannelConflict;
            return;
        }

        Self::play_track_at_inner(
            state,
            source,
            position,
            track_channels,
            prefer_smooth_switch,
        );
    }

    /// Inner play logic after conflict resolution. Called by both `play_track_at` and
    /// `play_track_auto_advance` after suspensions are handled.
    pub(super) fn play_track_at_inner(
        state: &mut AppState,
        source: sotf_audio::decoder::AudioSource,
        position: Option<f64>,
        track_channels: usize,
        prefer_smooth_switch: bool,
    ) {
        Self::play_track_at_inner_for_app(
            &mut state.app,
            &state.player,
            source,
            position,
            track_channels,
            prefer_smooth_switch,
        );
    }

    /// Prepare and play a source with the current queue entry's sample rate.
    fn play_track_at_inner_for_app(
        app: &mut crate::app::App,
        player: &crate::app::player_handle::PlayerHandle,
        source: sotf_audio::decoder::AudioSource,
        position: Option<f64>,
        track_channels: usize,
        prefer_smooth_switch: bool,
    ) {
        let track_sample_rate = app
            .playback
            .current_queue_index
            .and_then(|idx| app.queue_state.get(idx))
            .and_then(|item| item.current_track())
            .and_then(|track| track.sample_rate)
            .unwrap_or(48000);

        Self::play_track_at_inner_with_format_for_app(
            app,
            player,
            source,
            position,
            track_channels,
            track_sample_rate,
            prefer_smooth_switch,
            true,
        );
    }

    pub(crate) fn play_listening_source_at(
        state: &mut AppState,
        source: sotf_audio::decoder::AudioSource,
        position: f64,
        track_channels: usize,
        track_sample_rate: u32,
    ) -> bool {
        state.app.plugin_state.graph.clear_suspensions();
        state
            .app
            .plugin_state
            .graph
            .update_channel_dependent_plugins();

        let conflicts = state
            .app
            .plugin_state
            .graph
            .find_channel_conflicts(track_channels);
        if !conflicts.is_empty() {
            state.app.modal.channel_conflicts = conflicts;
            state.app.modal.channel_conflict_path = Some(source);
            state.app.modal.channel_conflict_track_channels = track_channels;
            state.app.ui_state.input_mode = crate::app::InputMode::ChannelConflict;
            return false;
        }

        Self::play_track_at_inner_with_format(
            state,
            source,
            Some(position),
            track_channels,
            track_sample_rate,
            false,
            false,
        );
        true
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "GPUI rendering and callback interfaces accept the complete UI context"
    )]
    fn play_track_at_inner_with_format(
        state: &mut AppState,
        source: sotf_audio::decoder::AudioSource,
        position: Option<f64>,
        track_channels: usize,
        track_sample_rate: u32,
        prefer_smooth_switch: bool,
        track_queue_playback: bool,
    ) {
        Self::play_track_at_inner_with_format_for_app(
            &mut state.app,
            &state.player,
            source,
            position,
            track_channels,
            track_sample_rate,
            prefer_smooth_switch,
            track_queue_playback,
        );
    }

    /// Prepare output, graph, and receipt for a source with an explicit format.
    #[allow(clippy::too_many_arguments)]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered playback workflow and state updates in one operation"
    )]
    #[expect(
        clippy::float_cmp,
        reason = "Sample rates are exact integer-valued configuration identities"
    )]
    fn play_track_at_inner_with_format_for_app(
        app: &mut crate::app::App,
        player: &crate::app::player_handle::PlayerHandle,
        source: sotf_audio::decoder::AudioSource,
        position: Option<f64>,
        track_channels: usize,
        track_sample_rate: u32,
        prefer_smooth_switch: bool,
        track_queue_playback: bool,
    ) {
        let devices = &app.audio_device_state;
        let device_name = if cfg!(target_os = "android") && devices.follow_system_default {
            None
        } else {
            devices.current_output_device_name.clone().or_else(|| {
                devices
                    .selected_output_device()
                    .map(|device| device.name.clone())
            })
        };

        // Determine target sample rate based on track's native rate and device capabilities
        let sample_rate = crate::app::state::audio_device::output_sample_rate_for_track(
            track_sample_rate,
            device_name.as_deref(),
        );

        let preview_rate_changed = app
            .measurement_state
            .headphone_eq_state
            .audition
            .as_ref()
            .is_some_and(|audition| audition.sample_rate_hz != sample_rate);
        if preview_rate_changed && let Err(error) = app.stop_headphone_audition() {
            app.ui_state.toast_message = Some(crate::app::ToastMessage::error(error));
            return;
        }
        app.plugin_state.graph.adapt_matrix_to_input(track_channels);
        let mut output_channels = app
            .plugin_state
            .graph
            .output_channels_for_input(track_channels);

        // Clamp output channels to device max — the playback thread will
        // downmix automatically when the processing chain outputs more
        // channels than the hardware supports.
        if let Some(max_ch) = app.get_device_max_channels()
            && output_channels > max_ch
        {
            log::info!(
                "[GPUI] Clamping output from {output_channels} to {max_ch} channels (device limit)"
            );
            output_channels = max_ch;
        }

        // Apply ReplayGain correction to the permanent Gain plugin
        let rg_gain = track_queue_playback
            .then(|| {
                app.playback
                    .current_queue_index
                    .and_then(|idx| app.queue_state.get(idx))
                    .and_then(|item| item.current_track())
                    .and_then(|track| app.playback.get_replay_gain_adjustment(track))
            })
            .flatten();
        app.plugin_state.graph.set_replay_gain(rg_gain);

        let plugins = app.plugin_state.graph.to_plugin_configs(sample_rate);

        let processing_graph = (!app.plugin_state.graph.is_linear())
            .then(|| app.plugin_state.graph.to_plugin_graph_config(sample_rate));

        // `AudioSource::ServiceStream` sources are resolved by the engine's
        // decoder thread through the service-stream resolver installed at
        // startup (`install_service_stream_resolver`); failures surface as
        // engine ServiceError playback errors.
        let play_result = player.load_or_switch_source_at_with_receipt(
            source,
            plugins,
            output_channels,
            device_name,
            position,
            prefer_smooth_switch,
            processing_graph,
        );

        app.audio_device_state.audio_apply.last_submission = play_result.as_ref().ok().cloned();

        Self::acknowledge_headphone_audition_for_app(app, player, play_result.is_ok());
        if let Err(e) = play_result {
            log::error!("Failed to play track: {e}");
            app.playback.is_playing = false;
            app.record_playback_error(format!("Play track failed: {e}"));
        } else {
            app.playback.is_playing = true;
            if app.plugin_state.update_state.action_topology_unavailable {
                app.plugin_state.update_state.pending_plugin_update =
                    Some(crate::app::types::PluginUpdateType::Structural);
            }
            app.audio_device_state.playback_source = crate::app::types::PlaybackSource::File;
            app.audio_device_state.pending_output_restart = None;
            if track_queue_playback {
                if let Some(queue_index) = app.playback.current_queue_index {
                    app.record_playback_started(queue_index, app.queue_state.current_track_path());
                }
                if let Some(path) = app.queue_state.current_track_path() {
                    app.start_track_tracking(path);
                }
            }
        }
    }
    // Plugin parameter handling
    pub(crate) fn on_update_plugin_param(
        &mut self,
        action: &UpdatePluginParam,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            state
                .app
                .set_plugin_param(action.plugin_idx, action.param_idx, action.value);
        });
        cx.notify();
    }

    pub(crate) fn on_select_plugin_param(
        &mut self,
        action: &SelectPluginParam,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.editing_plugin_index = Some(action.plugin_idx);
            state.app.plugin_state.plugin_param_selection = action.param_idx;
        });
        cx.notify();
    }

    pub(crate) fn on_reset_plugin_param(
        &mut self,
        action: &ResetPluginParam,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            state
                .app
                .reset_plugin_param(action.plugin_idx, action.param_idx);
        });
        cx.notify();
    }

    pub(crate) fn on_start_knob_drag(
        &mut self,
        action: &StartKnobDrag,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            state.app.drag.knob_drag = Some(crate::app::state::app::KnobDragState {
                plugin_idx: action.plugin_idx,
                param_idx: action.param_idx,
                start_y: action.start_y,
                start_value: action.start_value,
                min: action.min,
                max: action.max,
            });
        });
        cx.notify();
    }

    #[cfg(target_os = "android")]
    fn choose_android_plugin_resource(
        &mut self,
        plugin_idx: usize,
        param_idx: usize,
        folder: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self
            .state
            .read(cx)
            .app
            .plugin_state
            .resource_target(plugin_idx)
        else {
            return;
        };
        let state = self.state.downgrade();
        cx.spawn(async move |_, cx| {
            let result = if folder {
                crate::android_files::choose_folder().await
            } else {
                crate::android_files::choose_resource().await
            };
            let Some(state) = state.upgrade() else { return };
            state.update(cx, |state, cx| {
                match result {
                    Ok(Some(path)) if target.matches(&state.app.plugin_state) => {
                        if let Err(error) = state.app.set_plugin_param_string(
                            plugin_idx,
                            param_idx,
                            path.to_string_lossy().into_owned(),
                        ) {
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::error(error));
                        }
                    }
                    Ok(_) => {}
                    Err(error) => {
                        state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                            format!("Could not import plugin file: {error}"),
                        ))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn on_open_sofa_file(
        &mut self,
        action: &OpenSofaFile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(target_os = "android")]
        self.choose_android_plugin_resource(action.plugin_idx, action.param_idx, false, cx);
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let plugin_idx = action.plugin_idx;
            let param_idx = action.param_idx;
            let Some(graph_target) = self
                .state
                .read(cx)
                .app
                .plugin_state
                .resource_target(plugin_idx)
            else {
                return;
            };
            let weak_state = self.state.downgrade();
            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("SOFA Files", &["sofa"])
                    .set_title("Select SOFA File")
                    .pick_file()
                    .await;

                if let Some(file) = file {
                    let Some(state_entity) = weak_state.upgrade() else {
                        return;
                    };
                    let path = file.path().to_string_lossy().to_string();
                    state_entity.update(&mut cx.clone(), |state, cx| {
                        if !graph_target.matches(&state.app.plugin_state) {
                            return;
                        }

                        if let Err(e) = state
                            .app
                            .set_plugin_param_string(plugin_idx, param_idx, path)
                        {
                            log::error!("[GPUI] Invalid SOFA file path: {e}");
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::error(e));
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    pub(crate) fn on_open_hrtf_database(
        &mut self,
        action: &OpenHrtfDatabase,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(target_os = "android")]
        self.choose_android_plugin_resource(action.plugin_idx, action.param_idx, true, cx);
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let plugin_idx = action.plugin_idx;
            let param_idx = action.param_idx;
            let Some(graph_target) = self
                .state
                .read(cx)
                .app
                .plugin_state
                .resource_target(plugin_idx)
            else {
                return;
            };
            let weak_state = self.state.downgrade();
            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Select HRTF Database Directory")
                    .pick_folder()
                    .await;

                if let Some(file) = file {
                    let Some(state_entity) = weak_state.upgrade() else {
                        return;
                    };
                    let path = file.path().to_string_lossy().to_string();
                    state_entity.update(&mut cx.clone(), |state, cx| {
                        if !graph_target.matches(&state.app.plugin_state) {
                            return;
                        }

                        if let Err(e) = state
                            .app
                            .set_plugin_param_string(plugin_idx, param_idx, path)
                        {
                            log::error!("[GPUI] Invalid HRTF database directory: {e}");
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::error(e));
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    pub(crate) fn on_open_ir_file(
        &mut self,
        action: &OpenIrFile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(target_os = "android")]
        self.choose_android_plugin_resource(action.plugin_idx, action.param_idx, false, cx);
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let plugin_idx = action.plugin_idx;
            let param_idx = action.param_idx;
            let Some(graph_target) = self
                .state
                .read(cx)
                .app
                .plugin_state
                .resource_target(plugin_idx)
            else {
                return;
            };
            let weak_state = self.state.downgrade();
            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("Audio Files", &["wav", "flac", "aif", "aiff"])
                    .set_title("Select IR File")
                    .pick_file()
                    .await;

                if let Some(file) = file {
                    let Some(state_entity) = weak_state.upgrade() else {
                        return;
                    };
                    let path = file.path().to_string_lossy().to_string();
                    state_entity.update(&mut cx.clone(), |state, cx| {
                        if !graph_target.matches(&state.app.plugin_state) {
                            return;
                        }

                        if let Err(e) = state
                            .app
                            .set_plugin_param_string(plugin_idx, param_idx, path)
                        {
                            log::error!("[GPUI] Invalid IR file path: {e}");
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::error(e));
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    pub(crate) fn on_open_ab_config_file(
        &mut self,
        action: &OpenAbConfigFile,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(not(any(target_os = "ios", target_os = "tvos")))]
        {
            let plugin_idx = action.plugin_idx;
            let path_id = action.path_id.clone();
            let Some(resource_target) = self
                .state
                .read(cx)
                .app
                .plugin_state
                .resource_target(plugin_idx)
            else {
                return;
            };
            // Capture graph identity before the async dialog opens. Reading the
            // live modal context after await could redirect the result.
            let target_node_id = self
                .state
                .read(cx)
                .app
                .plugin_state
                .graph_state
                .editing_graph_node_uuid;
            #[cfg(feature = "dev-api")]
            log::info!(
                "AB Compare QA: file action entered plugin_idx={plugin_idx} path_id={path_id} graph_target={}",
                target_node_id.as_ref().is_some()
            );
            let weak_state = self.state.downgrade();
            cx.spawn(async move |_, cx| {
                #[cfg(feature = "dev-api")]
                let qa_fixture = std::env::var_os("SOTF_QA_DIR").map(|_| {
                    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                        .join(format!("tests/fixtures/ab-path-{path_id}.json"))
                });
                #[cfg(not(feature = "dev-api"))]
                let qa_fixture: Option<std::path::PathBuf> = None;
                let file_path = if let Some(path) = qa_fixture {
                    #[cfg(feature = "dev-api")]
                    log::info!("AB Compare QA: selected fixture {}", path.display());
                    path
                } else {
                    #[cfg(target_os = "android")]
                    {
                        match crate::android_files::choose_resource().await {
                            Ok(Some(path)) => path,
                            Ok(None) => return,
                            Err(error) => {
                                if let Some(entity) = weak_state.upgrade() {
                                    entity.update(cx, |state, cx| {
                                        state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                                            format!("Could not import config: {error}"),
                                        ));
                                        cx.notify();
                                    });
                                }
                                return;
                            }
                        }
                    }
                    #[cfg(not(target_os = "android"))]
                    {
                        let Some(file) = rfd::AsyncFileDialog::new()
                            .add_filter("JSON Config Files", &["json"])
                            .set_title("Select Config File")
                            .pick_file()
                            .await
                        else {
                            return;
                        };
                        file.path().to_path_buf()
                    }
                };

                {
                    let Some(state_entity) = weak_state.upgrade() else {
                        #[cfg(feature = "dev-api")]
                        log::warn!("AB Compare QA: state disappeared before fixture update");
                        return;
                    };
                    let file_path = file_path.to_string_lossy().to_string();
                    // Read the JSON content from file (blocking I/O is fine here —
                    // config files are tiny and we're already in a spawned task)
                    match std::fs::read_to_string(&file_path) {
                        Ok(content) => {
                            // Validate it is an AB Compare path config before applying it.
                            if serde_json::from_str::<
                                sotf_audio_player::controllers::ab_compare_path::PathConfig,
                            >(&content)
                            .is_ok()
                            {
                                #[cfg(feature = "dev-api")]
                                log::info!("AB Compare QA: fixture parsed for path_id={path_id}");
                                let param_key = if path_id == "a" {
                                    "path_a_config"
                                } else {
                                    "path_b_config"
                                };
                                let param_idx = sotf_plugins::param_specs::index_of(
                                    sotf_plugins::param_specs::ab_compare::PARAMS,
                                    param_key,
                                );
                                state_entity.update(&mut cx.clone(), |state, cx| {
                                    if !resource_target.matches(&state.app.plugin_state) {
                                        return;
                                    }
                                    let effect = if let Some(node_id) = target_node_id {
                                        state.app.plugin_state.routing_controller_mut().set_ab_compare_config_file_by_node_id(
                                            node_id,
                                            param_idx,
                                            content,
                                            file_path.clone(),
                                        )
                                    } else {
                                        state.app.plugin_state.set_ab_compare_config_file(
                                            plugin_idx,
                                            param_idx,
                                            content,
                                            file_path.clone(),
                                        )
                                    };
                                    if matches!(
                                        effect,
                                        sotf_audio_player::PluginUpdateEffect::Structural
                                    ) {
                                        #[cfg(feature = "dev-api")]
                                        log::info!(
                                            "AB Compare QA: model updated plugin_idx={plugin_idx} path_id={path_id}"
                                        );
                                        state.app.plugin_state.record_editor_effect(effect);
                                        state.app.plugin_state.ab_compare_state.ab_add_menu_target =
                                            None;
                                        cx.notify();
                                    } else {
                                        #[cfg(feature = "dev-api")]
                                        log::warn!(
                                            "AB Compare QA: no model update plugin_idx={plugin_idx} path_id={path_id}"
                                        );
                                    }
                                });
                            } else {
                                log::warn!(
                                    "AB Compare: file is not a valid path config: {file_path}"
                                );
                            }
                        }
                        Err(e) => {
                            log::error!("AB Compare: failed to read config file: {e}");
                        }
                    }
                }
            })
            .detach();
        }
    }

    pub(crate) fn on_ab_path_add_plugin(
        &mut self,
        action: &crate::components::plugins::actions::ABPathAddPlugin,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        use sotf_audio_player::controllers::ab_compare_path::{
            add_path_plugin, encode_path_config,
        };
        let plugin_idx = action.plugin_idx;
        let param_idx = sotf_plugins::param_specs::index_of(
            sotf_plugins::param_specs::ab_compare::PARAMS,
            if action.path == 0 {
                "path_a_config"
            } else {
                "path_b_config"
            },
        );

        self.state.update(cx, |state, _cx| {
            let mut plugins = state
                .app
                .plugin_state
                .ab_compare_path_plugins(plugin_idx, param_idx);
            add_path_plugin(&mut plugins, &action.plugin_type);
            let json = encode_path_config(&plugins);
            if matches!(
                state
                    .app
                    .plugin_state
                    .set_ab_compare_config_file_for_edit_target(
                        plugin_idx,
                        param_idx,
                        json,
                        String::new(),
                    ),
                sotf_audio_player::PluginUpdateEffect::Structural
            ) {
                state.app.plugin_state.ab_compare_state.ab_add_menu_target = None;
            }
        });
        cx.notify();
    }

    pub(crate) fn on_ab_path_remove_plugin(
        &mut self,
        action: &crate::components::plugins::actions::ABPathRemovePlugin,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        use sotf_audio_player::controllers::ab_compare_path::{
            encode_path_config, remove_path_plugin,
        };
        let plugin_idx = action.plugin_idx;
        let param_idx = sotf_plugins::param_specs::index_of(
            sotf_plugins::param_specs::ab_compare::PARAMS,
            if action.path == 0 {
                "path_a_config"
            } else {
                "path_b_config"
            },
        );

        self.state.update(cx, |state, _cx| {
            let mut plugins = state
                .app
                .plugin_state
                .ab_compare_path_plugins(plugin_idx, param_idx);
            remove_path_plugin(&mut plugins, action.sub_idx);
            let json = encode_path_config(&plugins);
            state
                .app
                .plugin_state
                .set_ab_compare_config_file_for_edit_target(
                    plugin_idx,
                    param_idx,
                    json,
                    String::new(),
                );
        });
        cx.notify();
    }

    pub(crate) fn on_ab_path_move_plugin(
        &mut self,
        action: &crate::components::plugins::actions::ABPathMovePlugin,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        use sotf_audio_player::controllers::ab_compare_path::{
            encode_path_config, move_path_plugin,
        };
        let plugin_idx = action.plugin_idx;
        let param_idx = sotf_plugins::param_specs::index_of(
            sotf_plugins::param_specs::ab_compare::PARAMS,
            if action.path == 0 {
                "path_a_config"
            } else {
                "path_b_config"
            },
        );

        self.state.update(cx, |state, _cx| {
            let mut plugins = state
                .app
                .plugin_state
                .ab_compare_path_plugins(plugin_idx, param_idx);
            move_path_plugin(&mut plugins, action.from, action.to);
            let json = encode_path_config(&plugins);
            state
                .app
                .plugin_state
                .set_ab_compare_config_file_for_edit_target(
                    plugin_idx,
                    param_idx,
                    json,
                    String::new(),
                );
        });
        cx.notify();
    }

    pub(crate) fn on_ab_path_toggle_add_menu(
        &mut self,
        action: &crate::components::plugins::actions::ABPathToggleAddMenu,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        use crate::app::state::plugin::ABPathTarget;
        self.state.update(cx, |state, _cx| {
            let target = if action.path == 0 {
                ABPathTarget::A
            } else {
                ABPathTarget::B
            };
            state.app.plugin_state.ab_compare_state.ab_add_menu_target =
                if state.app.plugin_state.ab_compare_state.ab_add_menu_target == Some(target) {
                    None
                } else {
                    Some(target)
                };
        });
        cx.notify();
    }

    /// Recalculate library pagination based on current layout.
    /// Uses the responsive scale to compute card sizes that match rem-based rendering.
    pub(crate) fn recalculate_pagination(&self, cx: &mut Context<Self>, force_reset: bool) {
        self.state.update(cx, |state, _cx| {
            recalculate_pagination_for_state(state, force_reset);
        });
    }

    /// Load more albums (infinite scroll)
    pub(crate) fn load_more_albums(&self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            let app = &mut state.app;
            let total = app.filtered_albums().len();
            if app.library_state.items_per_page < total {
                // Add 5 rows worth of items
                let more = app.library_state.library_columns * 5;
                app.library_state.items_per_page =
                    (app.library_state.items_per_page + more).min(total);
            }
        });
    }
}

/// Recalculate grid pagination after any state-owned scale change, including
/// settings controls that do not have a `PlayerView` handle.
pub(crate) fn recalculate_pagination_for_state(
    state: &mut crate::app::AppState,
    force_reset: bool,
) {
    let app = &mut state.app;
    let (columns, rows) = estimate_grid_dimensions(
        app.ui_state.window_width,
        app.ui_state.window_height,
        app.ui_state.font_scale,
        app.ui_state.min_font_size_px,
        app.ui_state.max_font_size_px,
    );
    app.library_state.library_columns = columns;
    let new_items_per_page = columns * rows * 3;
    if force_reset || app.library_state.items_per_page < new_items_per_page {
        app.library_state.items_per_page = new_items_per_page;
    }
}

impl std::fmt::Debug for PlayerView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlayerView")
            .field("state", &self.state)
            .field("spectrum_plot_size", &self.spectrum_plot_size)
            .finish_non_exhaustive()
    }
}
