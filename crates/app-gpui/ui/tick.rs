/// Snapshot of observable tick state used to suppress redundant
/// `cx.notify()` calls. Every notify re-renders the whole view tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent UI options and status flags retain their existing state schema"
)]
pub(crate) struct TickSnapshot {
    is_playing: bool,
    /// Position in centiseconds; sub-frame precision is unnecessary for
    /// UI refresh and avoids float-equality pitfalls.
    position_centiseconds: u64,
    duration_centiseconds: u64,
    current_screen: Screen,
    theme_id: crate::theme::ThemeId,
    queue_index: Option<usize>,
    has_compressor: bool,
    spectrum_present: bool,
    has_toast: bool,
    federation_scan_active: bool,
    scan_status_hidden: bool,
    library_scan_active: bool,
    library_scan_tracks: usize,
    library_scan_albums: usize,
    library_scan_total_files: usize,
    library_scan_elapsed_secs: u64,
    library_scan_eta_secs: Option<u64>,
    library_scan_rate_tenths: u32,
    library_scan_phase_len: usize,
    replay_gain_scan_active: bool,
    replay_gain_processed: usize,
    replay_gain_total: usize,
    replay_gain_album_done: usize,
    replay_gain_album_total: usize,
    waveform_scan_active: bool,
    waveform_processed: usize,
    waveform_total: usize,
    bliss_scan_active: bool,
    bliss_processed: usize,
    bliss_total: usize,
    library_stats_computing: bool,
    remote_server_probe_revision: u64,
    remote_album_page_revision: u64,
    signal_path_resampled: bool,
    signal_path_underruns: u64,
    signal_path_stream_errors: u64,
    signal_path_frames_dropped: u64,
    signal_path_clipping: Option<bool>,
    /// 0 = no login flow, 1 = waiting for the device-code prompt, 2 = prompt shown.
    #[cfg(feature = "tidal")]
    tidal_login_stage: u8,
    /// 0 = no login flow, 1 = starting, 2 = authorize URL known.
    #[cfg(feature = "spotify")]
    spotify_login_stage: u8,
}

/// Screens without live rack meters, spectrum analyzers, or a high-rate
/// waveform scrubber only render whole-second footer clocks, while rebuilding
/// large library/settings views at the engine's 100 ms polling cadence wastes
/// CPU. Quantize position updates to whole seconds on those screens and retain
/// centisecond buckets when sub-second visual feedback is visible.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Terminal and pixel geometry deliberately quantizes display coordinates and percentages"
)]
fn playback_position_bucket(
    screen: Screen,
    layout_mode: crate::app::LayoutMode,
    spectrum_active: bool,
    position_secs: f64,
) -> u64 {
    let centiseconds = (position_secs.max(0.0) * 100.0) as u64;
    let needs_subsecond_updates = screen == Screen::NowPlaying
        || screen_shows_rack_data(screen, layout_mode)
        || spectrum_active;
    if screen == Screen::ListeningTest || !needs_subsecond_updates {
        centiseconds / 100 * 100
    } else {
        centiseconds
    }
}

/// Screens where rack analyzer data is visible. Library/Queue only show rack
/// data in expanded three-panel mode; compact mode renders a single content
/// screen and should not pay for compressor/level-meter refreshes.
#[must_use]
pub fn screen_shows_rack_data(screen: Screen, layout_mode: crate::app::LayoutMode) -> bool {
    matches!(screen, Screen::Studio | Screen::PluginGraph)
        || (matches!(screen, Screen::NowPlaying | Screen::Library | Screen::Queue)
            && layout_mode == crate::app::LayoutMode::Expanded)
}

/// True when the engine stopped unexpectedly and the UI should auto-advance
/// the queue. A user-initiated pause surfaces as `StreamingState::Paused`
/// (and track reloads as `Loading`/`Ready`/`Seeking`), none of which may
/// advance; only a genuine stop (`Idle`/`Error`) or an end-of-stream flag
/// means the current track is over.
#[must_use]
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "Independent presentation flags preserve the existing renderer interface"
)]
pub fn should_auto_advance_on_engine_stop(
    track_ended: bool,
    was_playing: bool,
    engine_is_playing: bool,
    streaming_state: StreamingState,
    has_queue_context: bool,
) -> bool {
    (track_ended
        || (was_playing
            && !engine_is_playing
            && matches!(
                streaming_state,
                StreamingState::Idle | StreamingState::Error
            )))
        && has_queue_context
}

/// Analyzer caches are only refreshed while audio flows. When the engine is
/// paused or sits idle at end-of-stream it stays alive and keeps serving the
/// last computed `LoudnessData`, which would freeze the meters mid-value.
/// Return live data only while playback is active. A stopped meter has no
/// current observation; rendering a zeroed copy would present stale layout as
/// plausible silence.
#[must_use]
pub fn visible_loudness(
    meters_live: bool,
    info: &Option<Arc<sotf_audio_player::LoudnessData>>,
) -> Option<Arc<sotf_audio_player::LoudnessData>> {
    meters_live.then(|| info.clone()).flatten()
}

/// True when a clean engine stop has no queue context to auto-advance from,
/// so the UI must clear stale "playing" state immediately. Pauses and
/// transitional states (`Paused`/`Loading`/`Ready`/`Seeking`) are not stops.
#[must_use]
pub fn engine_stop_without_queue_should_clear(
    was_playing: bool,
    engine_is_playing: bool,
    streaming_state: StreamingState,
    has_queue_context: bool,
) -> bool {
    was_playing
        && !engine_is_playing
        && matches!(
            streaming_state,
            StreamingState::Idle | StreamingState::Error
        )
        && !has_queue_context
}

impl PlayerView {
    /// Build a `TickSnapshot` from the current state. Cheap (no allocation,
    /// just a few field reads). Used to suppress `cx.notify()` when no
    /// observable state changed in the tick.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Terminal and pixel geometry deliberately quantizes display coordinates and percentages"
    )]
    fn tick_snapshot(view: &PlayerView, cx: &mut Context<Self>) -> TickSnapshot {
        let state = view.state.read(cx);
        let current_screen = state.app.ui_state.current_screen;
        let spectrum_active =
            state.app.layout.spectrum_visible || current_screen == Screen::Spectrum;
        let position_centiseconds = playback_position_bucket(
            current_screen,
            state.app.ui_state.layout_mode,
            spectrum_active,
            state.app.playback.position_secs,
        );
        let duration_centiseconds = (state.app.playback.duration_secs.max(0.0) * 100.0) as u64;
        TickSnapshot {
            is_playing: state.app.playback.is_playing,
            position_centiseconds,
            duration_centiseconds,
            current_screen,
            theme_id: state.app.ui_state.theme_id,
            queue_index: state.app.playback.current_queue_index,
            has_compressor: state.app.playback.compressor_info.is_some(),
            spectrum_present: state.app.playback.spectrum_info.is_some(),
            has_toast: state.app.ui_state.toast_message.is_some(),
            federation_scan_active: state.app.federation.scan_progress.is_some(),
            scan_status_hidden: state.app.scan.status_hidden,
            library_scan_active: state.app.library_state.scan_in_progress,
            library_scan_tracks: state.app.library_state.scan_progress_tracks,
            library_scan_albums: state.app.library_state.scan_progress_albums,
            library_scan_total_files: state.app.scan.total_files,
            library_scan_elapsed_secs: state.app.scan.progress_elapsed_secs,
            library_scan_eta_secs: state.app.scan.progress_eta_secs,
            library_scan_rate_tenths: (state.app.scan.progress_tracks_per_sec.max(0.0) * 10.0)
                as u32,
            library_scan_phase_len: state.app.scan.progress_phase.len(),
            replay_gain_scan_active: state.app.scan.ctrl.replay_gain_manager.in_progress,
            replay_gain_processed: state.app.scan.ctrl.replay_gain_manager.processed,
            replay_gain_total: state.app.scan.ctrl.replay_gain_manager.total,
            replay_gain_album_done: state.app.scan.ctrl.replay_gain_manager.album_gain_done,
            replay_gain_album_total: state.app.scan.ctrl.replay_gain_manager.album_gain_total,
            waveform_scan_active: state.app.scan.ctrl.waveform_manager.in_progress,
            waveform_processed: state.app.scan.ctrl.waveform_manager.processed,
            waveform_total: state.app.scan.ctrl.waveform_manager.total,
            bliss_scan_active: state.app.scan.ctrl.bliss_manager.in_progress,
            bliss_processed: state.app.scan.ctrl.bliss_manager.processed,
            bliss_total: state.app.scan.ctrl.bliss_manager.total,
            library_stats_computing: state.app.library_view.stats_computing,
            remote_server_probe_revision: state.app.remote.server_probe_revision,
            remote_album_page_revision: state.app.remote.remote_album_page_revision,
            signal_path_resampled: state
                .app
                .playback
                .signal_path
                .as_ref()
                .is_some_and(sotf_audio_player::SignalPath::is_resampled),
            signal_path_underruns: state
                .app
                .playback
                .signal_path
                .as_ref()
                .map_or(0, |p| p.health.underruns),
            signal_path_stream_errors: state
                .app
                .playback
                .signal_path
                .as_ref()
                .map_or(0, |p| p.health.stream_errors),
            signal_path_frames_dropped: state
                .app
                .playback
                .signal_path
                .as_ref()
                .map_or(0, |p| p.health.frames_dropped),
            signal_path_clipping: state
                .app
                .playback
                .signal_path
                .as_ref()
                .and_then(|p| p.health.clipping_detected),
            #[cfg(feature = "tidal")]
            tidal_login_stage: match &state.app.federation.tidal_login {
                None => 0,
                Some(login) if login.prompt.is_some() => 2,
                Some(_) => 1,
            },
            #[cfg(feature = "spotify")]
            spotify_login_stage: match &state.app.federation.spotify_login {
                None => 0,
                Some(login) if login.authorize_url.is_some() => 2,
                Some(_) => 1,
            },
        }
    }

    /// Record the current observable tick state and report whether the root
    /// view needs repainting. Both production and deterministic QA clocks use
    /// this gate so performance assertions exercise the real invalidation
    /// policy.
    fn tick_snapshot_changed(&mut self, cx: &mut Context<Self>) -> bool {
        let new_snapshot = Self::tick_snapshot(self, cx);
        if self.last_tick_snapshot.as_ref() == Some(&new_snapshot) {
            false
        } else {
            self.last_tick_snapshot = Some(new_snapshot);
            true
        }
    }

    /// Sync playback position, duration, and analyzer data from the audio engine.
    ///
    /// Queues an actor snapshot request, reads the latest immutable snapshot,
    /// copies position/duration into app state, and updates visible level
    /// meters without touching the player or audio engine on the UI thread.
    ///
    /// Screen-gated: compressor downcast and level-meter recomputation are
    /// skipped when the current screen does not show them. Spectrum read
    /// remains gated by `spectrum_visible || Screen::Spectrum`. IN/OUT
    /// loudness reads stay unconditional because `sync_chain_autogain` and
    /// the footer transport bar both consume them.
    ///
    /// `compressor_idx_cache` is borrowed across ticks so the
    /// `compressor_engine_index()` lookup is amortised. It's invalidated by
    /// the tick wrapper whenever `apply_plugin_update` runs.
    ///
    /// Returns engine state, prior playing flag, and whether a real snapshot was read.
    #[expect(
        clippy::option_option,
        reason = "The outer option distinguishes an uninitialized or unhandled value from an initialized absent value"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    fn sync_playback_data(
        state: &mut AppState,
        frame_count: u64,
        compressor_idx_cache: &mut Option<Option<usize>>,
    ) -> (sotf_audio_player::PlaybackState, bool, bool) {
        let current_screen = state.app.ui_state.current_screen;
        let layout_mode = state.app.ui_state.layout_mode;
        let (include_spectrum, publish_spectrum) = spectrum_poll::spectrum_poll_schedule(
            frame_count,
            state.app.layout.spectrum_visible || current_screen == Screen::Spectrum,
        );
        let structural_update_pending = state.app.plugin_state.update_state.pending_ack.is_some()
            || matches!(
                state.app.plugin_state.update_state.pending_plugin_update,
                Some(crate::app::types::PluginUpdateType::Structural)
            );
        // Engine indices describe the pre-update graph until the structural
        // update has been applied. Suppress live plugin data during that gap
        // so an index reused by a reordered node cannot display stale data.
        let include_rack_data =
            screen_shows_rack_data(current_screen, layout_mode) && !structural_update_pending;
        let include_compressor = include_rack_data;
        let include_level_meters = include_rack_data;
        let can_update_autogain = !structural_update_pending;
        let poll_external_diagnostics = frame_count.is_multiple_of(10);
        let listening_runtime_active = state
            .app
            .plugin_state
            .listening_test_state
            .ab_test
            .view()
            .runtime_active;
        let include_external_diagnostics = poll_external_diagnostics
            && (state.app.plugin_state.has_external_plugins()
                || (cfg!(feature = "dev-api") && listening_runtime_active));

        let was_playing = state.app.playback.is_playing;
        let (
            input_monitor_idx,
            output_monitor_idx,
            spectrum_idx,
            compressor_idx,
            rack_plugin_idx,
            rack_plugin_identity,
        ) = {
            let graph = &state.app.plugin_state.graph;
            // The graph editor's modal can be editing a node that is not the
            // rack's selected plugin. Request live data for that node while
            // the graph screen is active so generic output/GR meters do not
            // silently fall back to zero.
            let graph_editor_node = (current_screen == Screen::PluginGraph)
                .then_some(state.app.plugin_state.graph_state.editing_graph_node_uuid)
                .flatten();
            let graph_editor_plugin_idx =
                graph_editor_node.and_then(|node_id| graph.linear_index_of_node(node_id));
            let rack_linear_idx =
                graph_editor_plugin_idx.unwrap_or(state.app.plugin_state.selected_plugin_index);
            let rack_plugin_identity = if include_rack_data {
                let plugin = if let Some(node_id) = graph_editor_node {
                    graph.nodes.get(&node_id).map(|node| &node.plugin)
                } else {
                    graph.get_plugin(rack_linear_idx)
                };
                plugin.map(|plugin| {
                    (
                        plugin.id,
                        state
                            .app
                            .plugin_state
                            .update_state
                            .profile_observation_revision,
                        state.app.plugin_state.update_state.engine_generation,
                    )
                })
            } else {
                None
            };
            let compressor_idx = if include_compressor {
                if let Some(cached) = *compressor_idx_cache {
                    cached
                } else {
                    let found = graph.compressor_engine_index();
                    *compressor_idx_cache = Some(found);
                    found
                }
            } else {
                None
            };
            (
                graph.input_monitor_engine_index(),
                graph.output_monitor_engine_index(),
                if include_spectrum {
                    graph.spectrum_engine_index()
                } else {
                    None
                },
                compressor_idx,
                if include_rack_data {
                    if let Some(node_id) = graph_editor_node {
                        graph.get_engine_index(node_id)
                    } else {
                        graph.get_engine_index_by_linear_position(rack_linear_idx)
                    }
                } else {
                    None
                },
                rack_plugin_identity,
            )
        };

        if let Err(error) =
            state
                .player
                .request_snapshot(crate::app::player_handle::PlayerSnapshotRequest {
                    input_monitor_idx,
                    output_monitor_idx,
                    spectrum_idx,
                    compressor_idx,
                    rack_plugin_idx,
                    rack_plugin_identity,
                    include_external_diagnostics,
                })
        {
            log::debug!("Player snapshot request failed: {error}");
        }

        let Some(snapshot_read) = state.player.read_snapshot() else {
            // No snapshot yet: fabricate state consistent with the UI flags.
            // Never fabricate `Idle`/`Error` here — that would let the
            // auto-advance guard fire without any real engine input.
            let fallback_is_playing = state.app.playback.is_playing;
            return (
                sotf_audio_player::PlaybackState {
                    position_secs: state.app.playback.position_secs,
                    is_playing: fallback_is_playing,
                    streaming_state: if fallback_is_playing {
                        StreamingState::Playing
                    } else {
                        StreamingState::Paused
                    },
                    sample_rate: state.app.playback.sample_rate,
                    last_error: None,
                    engine_restarted: false,
                    engine_fatal: false,
                    track_ended: false,
                    gapless_transition: None,
                    stream_metadata: None,
                },
                was_playing,
                false,
            );
        };

        let snapshot = snapshot_read.snapshot;
        let playback_state = snapshot_read.playback_state;

        if let Some(engine_state) = snapshot.external_engine_state.as_ref() {
            state
                .app
                .plugin_state
                .sync_external_plugin_engine_diagnostics(
                    engine_state.plugin_build_diagnostics.clone(),
                    engine_state
                        .isolated_external_plugin_worker_statuses
                        .clone(),
                );
        } else if poll_external_diagnostics && !include_external_diagnostics {
            state
                .app
                .plugin_state
                .sync_external_plugin_engine_diagnostics(Vec::new(), Vec::new());
        }

        state.app.playback.signal_path = Some(snapshot.signal_path.clone());
        state.app.playback.is_playing = playback_state.is_playing;
        state.app.playback.position_secs = playback_state.position_secs;
        state.app.playback.duration_secs = state.app.get_current_track_duration();

        // Analyzer caches freeze when audio stops flowing (pause / end-of-
        // stream leave the engine alive); only full stop() drops the data.
        // Publish no meter data whenever nothing is playing rather than
        // presenting stale analyzer layout as plausible zero levels.
        let meters_live = playback_state.is_playing;
        let input_loudness_info = visible_loudness(meters_live, &snapshot.input_loudness_info);
        let loudness_info = visible_loudness(meters_live, &snapshot.loudness_info);
        #[cfg(feature = "dev-api")]
        let input_loudness_info = state.app.playback.qa_loudness_fixture.as_ref().map_or(
            input_loudness_info,
            |fixture| {
                Some(std::sync::Arc::<sotf_audio_player::LoudnessData>::clone(
                    fixture,
                ))
            },
        );
        #[cfg(feature = "dev-api")]
        let loudness_info =
            state
                .app
                .playback
                .qa_loudness_fixture
                .as_ref()
                .map_or(loudness_info, |fixture| {
                    Some(std::sync::Arc::<sotf_audio_player::LoudnessData>::clone(
                        fixture,
                    ))
                });
        state.app.playback.input_loudness_info = input_loudness_info;
        state.app.playback.loudness_info = loudness_info;
        if publish_spectrum {
            #[cfg(feature = "dev-api")]
            let spectrum_info = state
                .app
                .playback
                .qa_spectrum_fixture
                .as_ref()
                .map(|frame| std::sync::Arc::clone(&frame.data))
                .or_else(|| {
                    meters_live
                        .then(|| snapshot.spectrum_info.clone())
                        .flatten()
                });
            #[cfg(not(feature = "dev-api"))]
            let spectrum_info = meters_live
                .then(|| snapshot.spectrum_info.clone())
                .flatten();
            state.app.playback.spectrum_info = spectrum_info;
        }
        if include_compressor {
            state
                .app
                .playback
                .compressor_info
                .clone_from(&snapshot.compressor_info);
        } else {
            state.app.playback.compressor_info = None;
        }
        state.app.playback.rack_plugin_data = if include_rack_data {
            match (rack_plugin_idx, snapshot.rack_plugin_data.as_ref()) {
                (Some(requested_idx), Some((snapshot_idx, data)))
                    if requested_idx == *snapshot_idx =>
                {
                    let external = data.downcast_ref::<sotf_plugins::ExternalPluginEditorData>();
                    let updates_idle = state.app.plugin_state.update_state.pending_ack.is_none()
                        && state
                            .app
                            .plugin_state
                            .update_state
                            .pending_plugin_update
                            .is_none()
                        && state
                            .app
                            .plugin_state
                            .update_state
                            .pending_actions
                            .is_empty()
                        && state.app.plugin_state.graph_state.draft.is_none();
                    let external_current = external.is_none_or(|external| {
                        let graph = &state.app.plugin_state.graph;
                        let target = graph
                            .nodes
                            .values()
                            .find(|node| Some(node.plugin.id) == external.plugin_instance_id);
                        let engine_index_matches = target
                            .and_then(|node| graph.get_engine_index(node.id))
                            == Some(requested_idx);
                        engine_index_matches
                            && crate::app::player_handle::profile_request_matches(
                                snapshot.rack_plugin_identity,
                                external.plugin_instance_id.map(|id| {
                                    (
                                        id,
                                        state
                                            .app
                                            .plugin_state
                                            .update_state
                                            .profile_observation_revision,
                                        state.app.plugin_state.update_state.engine_generation,
                                    )
                                }),
                                updates_idle,
                            )
                    });
                    external_current.then(|| std::sync::Arc::clone(data))
                }
                _ => None,
            }
        } else {
            None
        };

        #[cfg(feature = "dev-api")]
        if let Some((fixture_index, fixture)) = &state.app.playback.qa_rack_loudness_fixture
            && include_rack_data
            && rack_plugin_idx == Some(*fixture_index)
        {
            state.app.playback.rack_plugin_data = Some(std::sync::Arc::<
                sotf_audio_player::LoudnessData,
            >::clone(fixture));
        }

        // Only current owned External snapshots are published above. Persist
        // the accepted native blob without scheduling a graph rebuild, which
        // would destroy and reload the instance we just edited.
        if let Some(data) = state
            .app
            .playback
            .rack_plugin_data
            .as_ref()
            .and_then(|data| data.downcast_ref::<sotf_plugins::ExternalPluginEditorData>())
            && state
                .app
                .plugin_state
                .graph
                .reconcile_external_editor_state(data)
        {
            state.app.plugin_state.update_state.plugin_graph_modified = true;
        }

        // Learning completion and Clear can change the Denoiser's requested
        // Use Profile flag inside the engine. Mirror that accepted live state
        // into the saved graph without sending it back as a new command.
        // Never let an older snapshot overwrite an edit or a graph draft.
        if state.app.plugin_state.graph_state.draft.is_none()
            && let Some(data) = state
                .app
                .playback
                .rack_plugin_data
                .as_ref()
                .and_then(|data| data.downcast_ref::<sotf_plugins::DenoiserData>())
            && let Some(requested_idx) = rack_plugin_idx
        {
            let graph = &state.app.plugin_state.graph;
            let selected_node = (current_screen == Screen::PluginGraph)
                .then_some(state.app.plugin_state.graph_state.editing_graph_node_uuid)
                .flatten()
                .or_else(|| {
                    let plugin = graph.get_plugin(state.app.plugin_state.selected_plugin_index)?;
                    graph
                        .nodes
                        .values()
                        .find(|node| node.plugin.id == plugin.id)
                        .map(|node| node.id)
                });
            let target_id = selected_node
                .and_then(|id| graph.nodes.get(&id))
                .and_then(|node| {
                    matches!(
                        node.plugin.settings,
                        sotf_audio_player::PluginSettings::Denoiser { .. }
                    )
                    .then_some(node.plugin.id)
                });
            let updates_idle = state.app.plugin_state.update_state.pending_ack.is_none()
                && state
                    .app
                    .plugin_state
                    .update_state
                    .pending_plugin_update
                    .is_none()
                && state
                    .app
                    .plugin_state
                    .update_state
                    .pending_actions
                    .is_empty();
            if let Some(instance_id) = target_id
                && crate::app::player_handle::profile_request_matches(
                    snapshot.rack_plugin_identity,
                    Some((
                        instance_id,
                        state
                            .app
                            .plugin_state
                            .update_state
                            .profile_observation_revision,
                        state.app.plugin_state.update_state.engine_generation,
                    )),
                    updates_idle,
                )
                && selected_node.and_then(|id| state.app.plugin_state.graph.get_engine_index(id))
                    == Some(requested_idx)
            {
                let direct_edit_pending = match state
                    .app
                    .plugin_state
                    .update_state
                    .denoiser_direct_use_guard
                    .get(&instance_id)
                    .copied()
                {
                    Some(guarded_value) => {
                        if guarded_value == data.requested_use_profile {
                            state
                                .app
                                .plugin_state
                                .update_state
                                .denoiser_direct_use_guard
                                .remove(&instance_id);
                            false
                        } else {
                            true
                        }
                    }
                    _ => false,
                };
                if !direct_edit_pending
                    && let Some(plugin) = selected_node
                        .and_then(|id| state.app.plugin_state.graph.nodes.get_mut(&id))
                        .map(|node| &mut node.plugin)
                    && let sotf_audio_player::PluginSettings::Denoiser {
                        use_captured_profile,
                        ..
                    } = &mut plugin.settings
                    && *use_captured_profile != data.requested_use_profile
                {
                    *use_captured_profile = data.requested_use_profile;
                    state.app.plugin_state.update_state.plugin_graph_modified = true;
                }
            }
        }

        if can_update_autogain
            && let Some((engine_index, next_gain_db)) =
                Self::sync_chain_autogain(state, frame_count)
            && let Err(e) = state.player.set_plugin_parameter(
                engine_index,
                "gain_db".to_string(),
                format!("{next_gain_db:.3}"),
            )
        {
            log::warn!("Failed to update chain AutoGain: {e}");
        }

        if include_level_meters {
            state.app.update_level_meter_groups();
            state.app.update_level_meter_peak_hold();
        }

        (playback_state, was_playing, true)
    }

    /// Keep the rack `AutoGain` trim aligned with the current IN/OUT loudness.
    fn sync_chain_autogain(state: &mut AppState, frame_count: u64) -> Option<(usize, f64)> {
        const UPDATE_INTERVAL_FRAMES: u64 = 5;
        const DEAD_BAND_DB: f64 = 0.25;

        if !state.app.plugin_state.chain_state.chain_autogain {
            return None;
        }

        let last_frame = state.app.plugin_state.chain_state.chain_autogain_last_frame;
        if last_frame != 0 && frame_count.wrapping_sub(last_frame) < UPDATE_INTERVAL_FRAMES {
            return None;
        }

        let input = state.app.playback.input_loudness_info.as_deref()?;
        let output = state.app.playback.loudness_info.as_deref()?;

        let input_lufs = input.momentary_lufs;
        let output_lufs = output.momentary_lufs;
        if !input_lufs.is_finite() || !output_lufs.is_finite() {
            return None;
        }

        let residual_db = input_lufs - output_lufs;
        if residual_db.abs() < DEAD_BAND_DB {
            return None;
        }

        let current_gain_db = state
            .app
            .plugin_state
            .graph
            .chain_auto_gain_db()
            .unwrap_or(0.0);
        let next_gain_db = state
            .app
            .plugin_state
            .graph
            .chain_auto_gain_target(residual_db)?;
        if (next_gain_db - current_gain_db).abs() < 0.1 {
            return None;
        }

        state
            .app
            .plugin_state
            .graph
            .set_chain_auto_gain(Some(next_gain_db));
        state.app.plugin_state.chain_state.chain_autogain_last_frame = frame_count;

        state
            .app
            .plugin_state
            .graph
            .chain_auto_gain_engine_index()
            .map(|engine_index| (engine_index, next_gain_db))
    }

    /// Handle engine crash, errors, gapless transitions, and track auto-advance.
    ///
    /// Priority: fatal crash > playback error > engine restart > gapless transition > track end.
    fn handle_engine_state(
        state: &mut AppState,
        playback_state: &sotf_audio_player::PlaybackState,
        was_playing: bool,
    ) {
        Self::handle_engine_state_for_app(
            &mut state.app,
            &state.player,
            playback_state,
            was_playing,
        );
    }

    /// Apply playback events and advance the queue without a window.
    pub fn handle_engine_state_for_app(
        app: &mut crate::app::App,
        player: &crate::app::player_handle::PlayerHandle,
        playback_state: &sotf_audio_player::PlaybackState,
        was_playing: bool,
    ) {
        if playback_state.engine_fatal {
            log::error!("[GPUI] Engine crashed fatally, cannot auto-restart");
            #[cfg(target_os = "android")]
            player.release_idle_audio_focus();
            app.playback.is_playing = false;
            app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                "Audio engine crashed. Please play a new track to restart.",
            ));
        } else if let Some(ref err) = playback_state.last_error {
            log::error!("[GPUI] Playback error: {err}");
            #[cfg(target_os = "android")]
            player.release_idle_audio_focus();
            app.playback.is_playing = false;
            app.ui_state.toast_message = Some(crate::app::ToastMessage::error(format!(
                "Playback error: {err}"
            )));
        } else if playback_state.engine_restarted {
            log::info!("[GPUI] Engine auto-restarted after crash, resuming playback");
            player.invalidate_prequeue();
            app.ui_state.toast_message = Some(crate::app::ToastMessage::info(
                "Engine restarted, resuming playback",
            ));
        } else if let Some(source) = &playback_state.gapless_transition {
            app.stop_track_tracking();
            if app.accept_gapless_transition(source) {
                if let Some(path) = app.get_current_track_path() {
                    app.start_track_tracking(path);
                }
            } else {
                log::warn!("[GPUI] Gapless source is no longer in the queue: {source:?}");
            }
        } else if should_auto_advance_on_engine_stop(
            playback_state.track_ended,
            was_playing,
            playback_state.is_playing,
            playback_state.streaming_state,
            app.playback.current_queue_index.is_some(),
        ) {
            app.stop_track_tracking();
            if let Some(path) = app.next_track() {
                Self::play_track_auto_advance_for_app(app, player, path);
            } else {
                #[cfg(target_os = "android")]
                player.release_idle_audio_focus();
                app.playback.is_playing = false;
            }
        } else if engine_stop_without_queue_should_clear(
            was_playing,
            playback_state.is_playing,
            playback_state.streaming_state,
            app.playback.current_queue_index.is_some(),
        ) {
            log::info!("[GPUI] Engine stopped without queue context; clearing playing state");
            #[cfg(target_os = "android")]
            player.release_idle_audio_focus();
            app.playback.is_playing = false;
            app.stop_track_tracking();
        }
    }

    /// Queue the next file for gapless playback when near the end of the current track.
    ///
    /// Queue only matching source formats so rate changes renegotiate output.
    fn handle_gapless_prequeue(
        state: &mut AppState,
        playback_state: &sotf_audio_player::PlaybackState,
    ) {
        Self::handle_gapless_prequeue_for_app(&mut state.app, &state.player, playback_state);
    }

    /// Queue the next compatible track without requiring a window.
    pub fn handle_gapless_prequeue_for_app(
        app: &mut crate::app::App,
        player: &crate::app::player_handle::PlayerHandle,
        playback_state: &sotf_audio_player::PlaybackState,
    ) {
        if !playback_state.is_playing
            || app.playback.current_queue_index.is_none()
            || app.ui_state.phone_repeat_enabled
            || app.ui_state.phone_shuffle_enabled
        {
            return;
        }

        let position = playback_state.position_secs;
        let duration = app.playback.duration_secs;
        let near_end = duration > 0.0 && position > 0.0 && (duration - position) < 10.0;

        if near_end && let Some(next_track) = app.queue_state.peek_next_track() {
            let next_ch = next_track.channels.unwrap_or(2) as usize;
            let current_ch = app
                .playback
                .current_queue_index
                .and_then(|idx| app.queue_state.get(idx))
                .and_then(|item| item.current_track())
                .and_then(|t| t.channels)
                .unwrap_or(2) as usize;

            let current_rate = app
                .playback
                .current_queue_index
                .and_then(|idx| app.queue_state.get(idx))
                .and_then(|item| item.current_track())
                .and_then(|track| track.sample_rate);

            let next_is_local_file = match next_track.source.as_ref() {
                Some(sotf_audio::decoder::AudioSource::File(_)) => true,
                Some(_) => false,
                None => !next_track
                    .path
                    .to_str()
                    .is_some_and(|p| p.starts_with("federation:")),
            };

            if next_is_local_file
                && next_ch == current_ch
                && current_rate.is_some()
                && current_rate == next_track.sample_rate
                && let Some(queue_index) = app.playback.current_queue_index
                && let Some(item) = app.queue_state.get(queue_index)
                && let Some(current) = item.current_track()
            {
                let _ = player.queue_next_once(
                    queue_index,
                    item.current_track_index,
                    current.path.clone(),
                    next_track.path.clone(),
                );
            }
        }
    }

    /// Run periodic background housekeeping: startup DB check, scan updates,
    /// toast updates, library cache validation, and pending stats pickup.
    fn tick_background_tasks(state: &mut AppState) {
        state.app.check_library_on_startup();

        let was_analyzing = state.app.scan.ctrl.replay_gain_manager.in_progress
            || state.app.scan.ctrl.bliss_manager.in_progress
            || state.app.scan.ctrl.waveform_manager.in_progress;
        state.app.scan.ctrl.update_all();
        let still_analyzing = state.app.scan.ctrl.replay_gain_manager.in_progress
            || state.app.scan.ctrl.bliss_manager.in_progress
            || state.app.scan.ctrl.waveform_manager.in_progress;
        if was_analyzing && !still_analyzing {
            state.app.refresh_analysis_counts();
        }
        state.app.update_library_scan();
        state.app.update_federation_scan();
        #[cfg(any(feature = "tidal", feature = "spotify"))]
        state.app.update_service_logins();
        state.app.update_cast_discovery();
        state.app.update_remote_server_discovery();
        state.app.update_remote_server_probe();
        state.app.update_remote_event_stream();
        state.app.update_remote_album_queue_command();
        let remote_browse_visible = matches!(
            state.app.ui_state.current_screen,
            Screen::Home | Screen::Library
        ) && state.app.remote.server_store.selected_server_id.is_some();
        if remote_browse_visible
            && state.app.remote.current_state.is_none()
            && !state.app.remote.refresh_requests.state
        {
            state.app.remote.refresh_requests.state = true;
        }
        if remote_browse_visible
            && !state.app.remote.refresh_requests.visible_album_page
            && state.app.remote_visible_album_page_needs_refresh()
        {
            state.app.remote.refresh_requests.visible_album_page = true;
        }
        state.app.update_remote_cache_refresh();
        state.app.update_toast();

        state.app.library_state.ensure_cache_valid();

        for failure in state.player.drain_failures() {
            if failure.label == "set_plugin_parameter" {
                state
                    .app
                    .plugin_state
                    .update_state
                    .denoiser_direct_use_guard
                    .clear();
                state
                    .app
                    .plugin_state
                    .update_state
                    .profile_observation_revision = state
                    .app
                    .plugin_state
                    .update_state
                    .profile_observation_revision
                    .wrapping_add(1);
            }
            state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(format!(
                "Audio command failed ({}): {}",
                failure.label, failure.error
            )));
        }

        let pending = state.app.library_view.pending_stats.lock().take();
        if let Some(stats) = pending {
            state.app.library_view.stats = stats;
            state.app.library_view.stats_computing = false;
        }
    }
}
