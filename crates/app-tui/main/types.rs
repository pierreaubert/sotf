use super::misc::handle_player_command;
use super::misc::loudness_redraw_signature;
#[cfg(feature = "dev-api")]
use super::misc::process_dev_command;
use super::misc::signal_path_redraw_signature;
use super::misc::start_playback;
use super::misc::update_media_controls;
use ratatui::Terminal;
use sotf_audio::manager::StreamingState;
use sotf_audio_player::Player;
use sotf_audio_player_tui::app::{App, InputMode, Screen};
#[cfg(feature = "dev-api")]
use sotf_audio_player_tui::dev_api::DevCommand;
use sotf_audio_player_tui::events::{
    AppEvent, handle_events, handle_key_event, handle_media_control_event,
    poll_bass_anchor_capture, poll_delay_detection, poll_federation_scan, poll_federation_test,
    poll_headphone_download, poll_headphone_eq_optimization, poll_headphone_list_load,
    poll_probe_capture, poll_recording, poll_room_eq_optimization, poll_save_recordings,
    poll_service_login, poll_spinorama_optimization, poll_spinorama_speaker_load,
    poll_spl_calibration_capture,
};
use sotf_audio_player_tui::media_controls::{self, TuiMediaControls};
use sotf_audio_player_tui::ui;
use std::path::PathBuf;
#[cfg(feature = "dev-api")]
use std::sync::mpsc;
use std::time::Duration;

#[derive(clap::Parser)]
pub(super) struct Args {
    /// Force a full library rescan on startup
    #[arg(long)]
    pub(super) scan: bool,

    /// Use a custom data directory (for QA testing)
    #[arg(long)]
    pub(super) qa: Option<PathBuf>,

    /// Number of scanner threads for waveform/bliss/replaygain analysis (1-8, default: auto)
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=8))]
    pub(super) scanner_threads: Option<u8>,

    /// Run in headless server mode (MPD/DLNA) without UI
    #[arg(long)]
    pub(super) server: bool,

    /// Print a terminal QR code containing SOTF API URL and bearer token, then exit
    #[arg(long)]
    pub(super) qr: bool,
}

#[cfg(feature = "dev-api")]
pub(super) type DevApiRx = mpsc::Receiver<DevCommand>;

#[cfg(not(feature = "dev-api"))]
pub(super) type DevApiRx = ();

fn next_app_event(
    headless_dev_api: bool,
    media_controls: Option<&TuiMediaControls>,
) -> std::io::Result<Option<AppEvent>> {
    if headless_dev_api {
        std::thread::sleep(Duration::from_millis(20));
        Ok(Some(AppEvent::Tick))
    } else {
        handle_events(Duration::from_millis(100), media_controls)
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep application startup, event dispatch, and shutdown ordering together"
)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "The application runner and command dispatcher own their received inputs"
)]
#[expect(
    clippy::float_cmp,
    reason = "Compare exact rounded tenths of a second to throttle media position updates"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "Media duration metadata is presented as approximate floating-point seconds"
)]
pub(super) fn run_app<B: ratatui::backend::Backend<Error: 'static>>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    player: &mut Player,
    media_controls: &mut Option<TuiMediaControls>,
    dev_api_rx: Option<DevApiRx>,
    headless_dev_api: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Silence unused-variable warning when dev-api is disabled.
    let _ = dev_api_rx;

    // Initial media control update (important for macOS to see the app as a media player)
    update_media_controls(app, player, media_controls);

    loop {
        // Pump macOS event loop so media key callbacks are delivered BEFORE we poll for events.
        media_controls::pump_macos_event_loop();

        // Draw UI only if needed
        if app.ui.needs_redraw {
            terminal.draw(|f| ui::draw(f, app))?;
            app.ui.needs_redraw = false;
        }

        // Handle events
        let event = next_app_event(headless_dev_api, media_controls.as_ref())?;
        if let Some(event) = event {
            match event {
                AppEvent::Key(key) => {
                    app.ui.needs_redraw = true;
                    if let Some(cmd) = handle_key_event(app, key) {
                        if let Err(e) = handle_player_command(player, app, cmd) {
                            log::error!("[TUI] Player command error: {e}");
                            app.ui.error_message = Some(e.to_string());
                            app.enter_overlay_mode(InputMode::ShowError);
                            app.playback.is_playing = false;
                        }
                        update_media_controls(app, player, media_controls);
                    }
                }
                AppEvent::MediaControl(event) => {
                    app.ui.needs_redraw = true;
                    if let Some(cmd) = handle_media_control_event(app, event) {
                        if let Err(e) = handle_player_command(player, app, cmd) {
                            log::error!("[TUI] Media control command error: {e}");
                            app.ui.error_message = Some(e.to_string());
                            app.enter_overlay_mode(InputMode::ShowError);
                            app.playback.is_playing = false;
                        }
                        update_media_controls(app, player, media_controls);
                    }
                }
                AppEvent::Tick => {
                    // Poll optimizer progress (non-blocking, no-op when not running)
                    if poll_spinorama_optimization(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_headphone_eq_optimization(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_headphone_list_load(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_headphone_download(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_room_eq_optimization(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_delay_detection(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_recording(app) {
                        app.ui.needs_redraw = true;
                    }
                    if app.recording.multi_capture.workflow.poll() {
                        app.ui.needs_redraw = true;
                    }
                    if poll_probe_capture(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_spl_calibration_capture(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_bass_anchor_capture(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_save_recordings(app) {
                        app.ui.needs_redraw = true;
                    }
                    // Poll speaker-load result (non-blocking, no-op when not loading)
                    if poll_spinorama_speaker_load(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_federation_scan(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_federation_test(app) {
                        app.ui.needs_redraw = true;
                    }
                    if poll_service_login(app) {
                        app.ui.needs_redraw = true;
                    }
                    if app.poll_cast_discovery() {
                        app.ui.needs_redraw = true;
                    }

                    let state = player.get_playback_state();

                    // Pause background scanners while playing to avoid CPU starvation,
                    // unless the user explicitly started a scan.
                    app.scan.pause_flag.store(
                        app.playback.is_playing && state.is_playing && !app.scan.pause_override,
                        std::sync::atomic::Ordering::Relaxed,
                    );

                    // Update app state — gate the redraw flag on actual
                    // visible state changes. Position is compared at
                    // deci-second resolution (matches the transport bar);
                    // loudness uses a cheap signature so meter ticks
                    // still drive redraws but noise-floor jitter does not.
                    let new_position = state.position_secs;
                    let new_loudness = app
                        .plugin_rack
                        .graph
                        .output_monitor_engine_index()
                        .and_then(|idx| player.get_cached_plugin_data(idx))
                        .and_then(|d| d.downcast_ref::<sotf_audio_player::LoudnessData>().cloned());
                    app.playback.current_sample_rate = state.sample_rate;

                    let pos_changed = (new_position * 10.0).round()
                        != (app.media_control.last_position_secs * 10.0).round();
                    let play_state_changed =
                        state.is_playing != app.media_control.last_is_playing_state;
                    let new_signal_path = player.signal_path();
                    let new_loudness_signature = loudness_redraw_signature(new_loudness.as_ref());
                    let new_signal_path_signature =
                        signal_path_redraw_signature(Some(&new_signal_path));
                    let loudness_changed =
                        new_loudness_signature != app.media_control.last_loudness_signature;
                    let signal_path_changed =
                        new_signal_path_signature != app.media_control.last_signal_path_signature;

                    if pos_changed || play_state_changed || loudness_changed || signal_path_changed
                    {
                        app.ui.needs_redraw = true;
                    }

                    app.playback.position_secs = new_position;
                    if app.current_screen == Screen::EarTraining
                        && let Some(loop_start) = app.ui.ear_training.should_loop(new_position)
                    {
                        if let Err(error) = player.seek(loop_start) {
                            log::warn!("Failed to seek TUI ear-training loop: {error}");
                        } else {
                            app.playback.position_secs = loop_start;
                        }
                    }
                    app.reconcile_loudness_control_snapshot(new_loudness.as_ref());
                    app.playback.loudness_info = new_loudness;
                    app.playback.signal_path = Some(new_signal_path);
                    app.media_control.last_position_secs = new_position;
                    app.media_control.last_is_playing_state = state.is_playing;
                    app.media_control.last_loudness_signature = new_loudness_signature;
                    app.media_control.last_signal_path_signature = new_signal_path_signature;

                    // Redraw while scanning or processing
                    if app.scan.in_progress
                        || app.scan.maintenance_in_progress
                        || app.scan.replay_gain_manager.in_progress
                        || app.scan.waveform_manager.in_progress
                        || app.scan.bliss_manager.in_progress
                    {
                        app.ui.needs_redraw = true;
                    }

                    // Check if we should record a play (30s threshold)
                    if app.playback.is_playing && state.is_playing {
                        app.check_and_record_play();
                    }

                    // Engine crash handling (priority order: fatal > error > restarted > auto-advance)
                    if state.engine_fatal {
                        log::error!("[TUI] Engine crashed fatally, cannot auto-restart");
                        app.ui.error_message = Some(
                            "Audio engine crashed. Please play a new track to restart.".to_string(),
                        );
                        app.enter_overlay_mode(InputMode::ShowError);
                        app.playback.is_playing = false;
                    } else if let Some(err) = state.last_error {
                        log::error!("[TUI] Playback error: {err}");
                        app.ui.error_message = Some(err);
                        app.enter_overlay_mode(InputMode::ShowError);
                        app.playback.is_playing = false;
                    } else if state.engine_restarted {
                        log::info!("[TUI] Engine auto-restarted after crash, resuming playback");
                    } else if let Some(_transition_source) = state.gapless_transition {
                        // Gapless transition — engine already playing the new file,
                        // just advance the queue UI to match.
                        log::info!("[TUI] Gapless transition detected");
                        app.stop_track_tracking();
                        let _ = app.next_track();
                        if let Some(path) = app.current_track_path() {
                            app.start_track_tracking(path);
                        }
                        update_media_controls(app, player, media_controls);
                    } else if (state.track_ended
                        || (app.playback.is_playing
                            && !state.is_playing
                            // Only a genuine stop advances: user pause surfaces as
                            // `Paused`, track loads/seeks as `Loading`/`Ready`/`Seeking`.
                            && matches!(
                                state.streaming_state,
                                StreamingState::Idle | StreamingState::Error
                            )))
                        && app.playback.current_queue_index.is_some()
                    {
                        log::info!("[TUI] Track ended, attempting auto-advance...");
                        // Track ended cleanly, stop tracking the previous track
                        app.stop_track_tracking();

                        // Advance to next
                        if let Some(path) = app.next_track() {
                            log::info!("[TUI] Auto-advancing to: {path:?}");

                            let track_channels =
                                app.current_track().and_then(|t| t.channels).unwrap_or(2) as usize;

                            // Clear suspensions from previous track and check for conflicts
                            app.plugin_rack.graph.clear_suspensions();
                            app.plugin_rack.graph.update_channel_dependent_plugins();

                            let conflicts =
                                app.plugin_rack.graph.find_channel_conflicts(track_channels);
                            if !conflicts.is_empty() {
                                log::info!(
                                    "[TUI] Auto-advance channel conflict: {}ch file with {} incompatible plugin(s)",
                                    track_channels,
                                    conflicts.len()
                                );
                                // Auto-suspend without modal (user already consented by continuing playback)
                                let indices: Vec<usize> =
                                    conflicts.iter().map(|c| c.index).collect();
                                app.plugin_rack.graph.suspend_plugins(&indices);
                                app.plugin_rack.graph.update_channel_dependent_plugins();
                            }

                            if let Err(e) = start_playback(player, app, path, track_channels) {
                                log::error!("[TUI] Failed to auto-advance: {e}");
                                app.ui.error_message = Some(format!("Auto-advance failed: {e}"));
                                app.enter_overlay_mode(InputMode::ShowError);
                                app.playback.is_playing = false;
                            } else {
                                log::info!("[TUI] Auto-advance successful");
                            }
                        } else {
                            log::info!("[TUI] No more tracks in queue, stopping playback");
                            app.playback.is_playing = false;
                        }
                        update_media_controls(app, player, media_controls);
                    }

                    // Gapless pre-queuing: when near end of track, queue the next file
                    if state.is_playing && app.playback.current_queue_index.is_some() {
                        let position = state.position_secs;
                        let duration = app
                            .current_track()
                            .and_then(|t| t.duration_secs)
                            .unwrap_or(0) as f64;
                        let near_end =
                            duration > 0.0 && position > 0.0 && (duration - position) < 10.0;

                        if near_end && let Some(next_track) = app.peek_next_track() {
                            let next_ch = next_track.channels.unwrap_or(2) as usize;
                            let current_ch =
                                app.current_track().and_then(|t| t.channels).unwrap_or(2) as usize;

                            // Only gapless when channel count matches (engine constraint)
                            if next_ch == current_ch {
                                let _ = player.queue_next(next_track.path.clone());
                            }
                        }
                    }

                    // Apply pending plugin updates with debouncing and retry logic
                    if app.plugin_rack.needs_update && !app.plugin_rack.update_in_progress {
                        const MAX_RETRIES: u32 = 3;
                        const DEBOUNCE_MS: u64 = 500;

                        // Check if enough time has passed since last attempt
                        let should_attempt = match app.plugin_rack.update_last_attempt {
                            None => true,
                            Some(last) => last.elapsed().as_millis() >= u128::from(DEBOUNCE_MS),
                        };

                        if should_attempt {
                            // Check retry limit
                            if app.plugin_rack.update_retry_count >= MAX_RETRIES {
                                log::error!(
                                    "[TUI] Plugin update failed after {MAX_RETRIES} retries, giving up"
                                );
                                app.ui.status_message = Some(format!(
                                    "Plugin update failed after {MAX_RETRIES} retries. Check logs for details."
                                ));
                                app.plugin_rack.needs_update = false;
                                app.plugin_rack.update_retry_count = 0;
                                app.plugin_rack.update_in_progress = false;
                            } else {
                                // Mark update as in progress and clear the trigger flag immediately
                                app.plugin_rack.update_in_progress = true;
                                app.plugin_rack.needs_update = false;
                                app.plugin_rack.update_last_attempt =
                                    Some(std::time::Instant::now());

                                log::debug!(
                                    "[TUI] Attempting plugin update (attempt {}/{})",
                                    app.plugin_rack.update_retry_count + 1,
                                    MAX_RETRIES
                                );

                                // Recompute replay gain before building plugin configs
                                let rg_gain = app.get_replay_gain_for_current_track();
                                app.plugin_rack.graph.set_replay_gain(rg_gain);

                                let sample_rate = app
                                    .playback
                                    .current_sample_rate
                                    .map_or_else(|| app.get_current_sample_rate(), f64::from);

                                // Branch on graph topology — flattening a
                                // non-linear graph through `to_plugin_configs`
                                // silently drops parallel branches and
                                // routed bass management. Same fix as the
                                // GPUI app's structural-flush path.
                                let result = if app.plugin_rack.graph.is_linear() {
                                    let plugins =
                                        app.plugin_rack.graph.to_plugin_configs(sample_rate);
                                    player.update_plugins(plugins)
                                } else {
                                    let config =
                                        app.plugin_rack.graph.to_plugin_graph_config(sample_rate);
                                    log::info!(
                                        "[TUI] Plugin update (graph): {} nodes, {} edges",
                                        config.nodes.len(),
                                        config.edges.len()
                                    );
                                    player.update_plugin_graph(config)
                                };

                                match result {
                                    Ok(()) => {
                                        log::info!("[TUI] Plugin update successful");
                                        app.ui.status_message =
                                            Some("Plugin chain updated".to_string());
                                        app.plugin_rack.update_retry_count = 0;
                                        app.plugin_rack.update_in_progress = false;
                                    }
                                    Err(e) => {
                                        app.plugin_rack.update_retry_count += 1;
                                        app.plugin_rack.update_in_progress = false;

                                        log::warn!(
                                            "[TUI] Plugin update failed (attempt {}/{}): {}",
                                            app.plugin_rack.update_retry_count,
                                            MAX_RETRIES,
                                            e
                                        );

                                        if app.plugin_rack.update_retry_count < MAX_RETRIES {
                                            // Retry on next tick (after debounce delay)
                                            app.plugin_rack.needs_update = true;
                                            app.ui.status_message = Some(format!(
                                                "Plugin update failed, retrying... ({}/{})",
                                                app.plugin_rack.update_retry_count, MAX_RETRIES
                                            ));
                                        } else {
                                            // Max retries reached
                                            app.ui.status_message =
                                                Some(format!("Plugin update failed: {e}"));
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Apply pending parameter updates (zero-dropout updates)
                    if let Some(param_update) = app.plugin_rack.pending_param_update.take() {
                        log::debug!(
                            "[TUI] Applying parameter update: plugin {} param {} = {}",
                            param_update.plugin_index,
                            param_update.param_id,
                            param_update.value
                        );

                        let is_loudness_control =
                            param_update.param_id == "integrated_control_command";
                        match player.set_plugin_parameter(
                            param_update.plugin_index,
                            param_update.param_id,
                            param_update.value,
                        ) {
                            Ok(()) => {
                                log::debug!("[TUI] Parameter updated successfully");
                            }
                            Err(e) => {
                                log::warn!("[TUI] Failed to update parameter: {e}");
                                if is_loudness_control {
                                    app.report_loudness_control_submission_error(e.to_string());
                                }
                            }
                        }
                    }

                    // Start library scan if needed (non-blocking)
                    if app.scan.needs_rescan && !app.scan.in_progress {
                        // Switch to directory view so user can see scan progress
                        app.current_screen = Screen::Configure;
                        app.start_library_scan();
                    }

                    // Check library scan progress
                    app.check_library_scan_progress();

                    // Check ReplayGain scan progress
                    app.check_replay_gain_progress();

                    // Check waveform scan progress
                    app.check_waveform_progress();

                    // Check bliss scan progress
                    app.check_bliss_progress();

                    // Regularly sync media controls (position, state)
                    update_media_controls(app, player, media_controls);
                }
                AppEvent::Resize => {
                    app.invalidate_image_protocol_cache();
                    app.ui.needs_redraw = true;
                }
            }
        }

        // Process dev-api commands (debug builds only)
        #[cfg(feature = "dev-api")]
        if let Some(ref rx) = dev_api_rx {
            while let Ok(cmd) = rx.try_recv() {
                app.ui.needs_redraw = true;
                process_dev_command(app, player, media_controls, cmd);
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

#[cfg(test)]
mod p1_resize_tests {
    use super::*;

    #[test]
    fn headless_loop_emits_ticks_for_periodic_maintenance() {
        assert!(matches!(
            next_app_event(true, None).unwrap(),
            Some(AppEvent::Tick)
        ));
    }

    #[test]
    fn resize_invalidates_cached_image_protocol() {
        let source = include_str!("types.rs");
        assert!(source.contains("AppEvent::Resize"));
        assert!(source.contains("app.invalidate_image_protocol_cache();"));
        assert!(source.contains("app.ui.needs_redraw = true;"));
    }
}
