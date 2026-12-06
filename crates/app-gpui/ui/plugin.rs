// Macro for quick-add plugin handlers - reduces boilerplate for identical patterns
macro_rules! quick_add_plugin_handler {
    ($fn_name:ident, $action:ty, $plugin_type:expr) => {
        #[allow(dead_code, reason = "UI hooks and feature-gated state are retained across application configurations")]
        fn $fn_name(&mut self, _: &$action, _: &mut Window, cx: &mut Context<Self>) {
            self.state.update(cx, |state, _cx| {
                if state.app.is_plugin_available(&$plugin_type) {
                    state.app.add_plugin(&$plugin_type);
                }
            });
            cx.notify();
        }
    };
}

// Macro for simple state method handlers - reduces boilerplate for action→method patterns
macro_rules! state_method_handler {
    ($fn_name:ident, $action:ty, $method:ident) => {
        fn $fn_name(&mut self, _: &$action, _: &mut Window, cx: &mut Context<Self>) {
            self.state.update(cx, |state, _cx| {
                state.app.$method();
            });
            cx.notify();
        }
    };
}

impl PlayerView {
    fn submit_parameter_update(
        state: &mut AppState,
        instance_id: usize,
        engine_index: usize,
        param_index: usize,
        param_id: String,
        value: String,
    ) -> Result<(), crate::app::player_handle::PlayerCommandError> {
        #[cfg(feature = "dev-api")]
        {
            let receipt = match state.player.set_plugin_parameter_with_receipt(
                engine_index,
                param_id.clone(),
                value.clone(),
            ) {
                Ok(receipt) => receipt,
                Err(error) => {
                    Self::record_submission_error(
                        state,
                        instance_id,
                        param_index,
                        error.to_string(),
                    );
                    return Err(error);
                }
            };
            let update_state = &mut state.app.plugin_state.update_state;
            update_state.last_parameter_receipt =
                Some(crate::app::state::plugin::DevParameterReceipt {
                    request_id: update_state.parameter_request_id,
                    transport_epoch: state.player.qa_transport_epoch(),
                    instance_id,
                    engine_generation: update_state.engine_generation,
                    accepted_generation: None,
                    engine_index,
                    param_index,
                    key: param_id,
                    requested_value: value,
                    outcome: crate::app::state::plugin::DevParameterOutcome::Parameter(receipt),
                });
            Ok(())
        }
        #[cfg(not(feature = "dev-api"))]
        {
            let _ = (instance_id, param_index);
            state
                .player
                .set_plugin_parameter(engine_index, param_id, value)
        }
    }

    #[cfg(feature = "dev-api")]
    fn submit_action_update(
        state: &mut AppState,
        instance_id: usize,
        engine_index: usize,
        param_index: usize,
        key: String,
        value: String,
    ) -> Result<(), crate::app::player_handle::PlayerCommandError> {
        let receipt = match state.player.set_plugin_action_with_receipt(
            engine_index,
            key.clone(),
            value.clone(),
        ) {
            Ok(receipt) => receipt,
            Err(error) => {
                Self::record_submission_error(state, instance_id, param_index, error.to_string());
                return Err(error);
            }
        };
        let update = &mut state.app.plugin_state.update_state;
        update.last_parameter_receipt = Some(crate::app::state::plugin::DevParameterReceipt {
            request_id: update.parameter_request_id,
            transport_epoch: state.player.qa_transport_epoch(),
            instance_id,
            engine_generation: update.engine_generation,
            accepted_generation: None,
            engine_index,
            param_index,
            key,
            requested_value: value,
            outcome: crate::app::state::plugin::DevParameterOutcome::Action(receipt),
        });
        Ok(())
    }

    #[cfg(feature = "dev-api")]
    fn record_deferred_parameter_update(
        state: &mut AppState,
        instance_id: usize,
        param_index: usize,
        reason: &'static str,
    ) {
        let update = &mut state.app.plugin_state.update_state;
        update.last_parameter_receipt = Some(crate::app::state::plugin::DevParameterReceipt {
            request_id: update.parameter_request_id,
            transport_epoch: state.player.qa_transport_epoch(),
            instance_id,
            engine_generation: update.engine_generation,
            accepted_generation: None,
            engine_index: usize::MAX,
            param_index,
            key: String::new(),
            requested_value: String::new(),
            outcome: crate::app::state::plugin::DevParameterOutcome::Deferred(reason),
        });
    }

    #[cfg(feature = "dev-api")]
    fn record_action_rejection(state: &mut AppState, action: &PluginUpdateType, reason: &str) {
        let PluginUpdateType::Action {
            node_id,
            param_index,
            key,
            value,
            request_id,
            ..
        } = action
        else {
            return;
        };
        let target = node_id.and_then(|node_id| {
            state
                .app
                .plugin_state
                .graph
                .nodes
                .get(&node_id)
                .map(|node| {
                    (
                        node.plugin.id,
                        state
                            .app
                            .plugin_state
                            .graph
                            .get_engine_index(node_id)
                            .unwrap_or(usize::MAX),
                    )
                })
        });
        let update = &mut state.app.plugin_state.update_state;
        update.last_parameter_receipt = Some(crate::app::state::plugin::DevParameterReceipt {
            request_id: *request_id,
            transport_epoch: state.player.qa_transport_epoch(),
            instance_id: target.map_or(0, |(id, _)| id),
            engine_generation: update.engine_generation,
            accepted_generation: None,
            engine_index: target.map_or(usize::MAX, |(_, index)| index),
            param_index: *param_index,
            key: (*key).to_string(),
            requested_value: value.to_string(),
            outcome: crate::app::state::plugin::DevParameterOutcome::SubmissionError(
                reason.to_string(),
            ),
        });
    }

    #[cfg(feature = "dev-api")]
    fn record_submission_error(
        state: &mut AppState,
        instance_id: usize,
        param_index: usize,
        reason: String,
    ) {
        let update = &mut state.app.plugin_state.update_state;
        update.last_parameter_receipt = Some(crate::app::state::plugin::DevParameterReceipt {
            request_id: update.parameter_request_id,
            transport_epoch: state.player.qa_transport_epoch(),
            instance_id,
            engine_generation: update.engine_generation,
            accepted_generation: None,
            engine_index: usize::MAX,
            param_index,
            key: String::new(),
            requested_value: String::new(),
            outcome: crate::app::state::plugin::DevParameterOutcome::SubmissionError(reason),
        });
    }

    #[cfg(feature = "dev-api")]
    fn submit_structural_parameter_update(
        state: &mut AppState,
        instance_id: usize,
        param_index: usize,
    ) -> Result<(), crate::app::player_handle::PlayerCommandError> {
        let device_name = state
            .app
            .audio_device_state
            .current_output_device_name
            .as_deref();
        let track_sample_rate = state.app.playback.sample_rate.unwrap_or(48000);
        let sample_rate = crate::app::state::audio_device::output_sample_rate_for_track(
            track_sample_rate,
            device_name,
        );
        let requested_graph = serde_json::to_string(&state.app.plugin_state.graph)
            .unwrap_or_else(|_| "<graph serialization failed>".to_owned());
        let submitted = if state.app.plugin_state.is_rack_available() {
            let plugins = state.app.plugin_state.graph.to_plugin_configs(sample_rate);
            state.player.update_plugins_qa_receipt(plugins)
        } else {
            let graph = state
                .app
                .plugin_state
                .graph
                .to_plugin_graph_config(sample_rate);
            state.player.update_plugin_graph_qa_receipt(graph)
        };
        let receipt = match submitted {
            Ok(receipt) => receipt,
            Err(error) => {
                Self::record_submission_error(state, instance_id, param_index, error.to_string());
                return Err(error);
            }
        };
        let update = &mut state.app.plugin_state.update_state;
        update.last_parameter_receipt = Some(crate::app::state::plugin::DevParameterReceipt {
            request_id: update.parameter_request_id,
            transport_epoch: state.player.qa_transport_epoch(),
            instance_id,
            engine_generation: update.engine_generation,
            accepted_generation: None,
            engine_index: usize::MAX,
            param_index,
            key: format!("structural.param.{param_index}@{sample_rate}Hz"),
            requested_value: requested_graph,
            outcome: crate::app::state::plugin::DevParameterOutcome::Structural(receipt),
        });
        Ok(())
    }

    #[cfg(feature = "dev-api")]
    fn record_direct_structural_receipt(
        state: &mut AppState,
        sample_rate: f64,
        receipt: &crate::app::player_handle::PlayerCommandReceipt,
    ) {
        let update = &state.app.plugin_state.update_state;
        if update.parameter_request_id == 0 || update.last_parameter_receipt.is_some() {
            return;
        }
        let requested_graph = serde_json::to_string(&state.app.plugin_state.graph)
            .unwrap_or_else(|_| "<graph serialization failed>".to_owned());
        let update = &mut state.app.plugin_state.update_state;
        let (instance_id, param_index) = update.last_edit_target.unwrap_or((0, usize::MAX));
        update.last_parameter_receipt = Some(crate::app::state::plugin::DevParameterReceipt {
            request_id: update.parameter_request_id,
            transport_epoch: state.player.qa_transport_epoch(),
            instance_id,
            engine_generation: update.engine_generation,
            accepted_generation: None,
            engine_index: usize::MAX,
            param_index,
            key: format!("structural.graph@{sample_rate}Hz"),
            requested_value: requested_graph,
            outcome: crate::app::state::plugin::DevParameterOutcome::Structural(receipt.clone()),
        });
    }

    fn poll_plugin_update_acknowledgement(state: &mut AppState) -> bool {
        let result = state
            .app
            .plugin_state
            .update_state
            .pending_ack
            .as_ref()
            .and_then(|pending| pending.receipt.poll());
        if let Some(result) = result
            && let Some(pending) = state.app.plugin_state.update_state.pending_ack.take()
        {
            let no_engine = result
                .as_ref()
                .is_err_and(|failure| failure.error == "No engine running");
            let deferred = cfg!(feature = "dev-api") && no_engine;
            let acknowledged = result.is_ok() || deferred;
            // Offline QA deferral has no stale live topology. A later source load
            // can create the engine without passing through this rebuild ACK.
            let rejected_action = state
                .app
                .plugin_state
                .update_state
                .settle_action_topology(result.is_ok(), no_engine);
            if let Some(graph) = &pending.submitted_processing_graph {
                state.app.acknowledge_correction_application(
                    pending.correction_revisions,
                    graph,
                    acknowledged,
                );
                if acknowledged {
                    state
                        .app
                        .plugin_state
                        .update_state
                        .acknowledged_processing_graph = Some(graph.clone());
                }
            }
            if rejected_action.is_some() {
                state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                    "Profile action was not sent because the plugin graph could not be applied."
                        .to_string(),
                ));
                #[cfg(feature = "dev-api")]
                if let Some(action) = &rejected_action {
                    Self::record_action_rejection(
                        state,
                        action,
                        "plugin graph unavailable before profile action",
                    );
                }
            }
            if let Some(submitted) = &pending.submitted_graph {
                state
                    .app
                    .plugin_state
                    .settle_resource_edits(submitted, acknowledged);
            }
            let current_graph = serde_json::to_value(&state.app.plugin_state.graph).ok();
            if pending.submitted_graph.is_some() && pending.submitted_graph != current_graph {
                // A completion for an older graph cannot accept a newer routing
                // edit or audition transition. Submit the latest desired graph.
                state.app.plugin_state.update_state.pending_plugin_update =
                    Some(PluginUpdateType::Structural);
                return true;
            }
            let succeeded = acknowledged && pending.submitted_graph.is_some();
            if result.is_ok() && succeeded {
                let update = &mut state.app.plugin_state.update_state;
                update.engine_generation = update.engine_generation.wrapping_add(1);
                #[cfg(feature = "dev-api")]
                if let Some(last) = &mut update.last_parameter_receipt
                    && let crate::app::state::plugin::DevParameterOutcome::Structural(receipt) =
                        &last.outcome
                    && receipt.is_same_command(&pending.receipt)
                {
                    last.accepted_generation = Some(update.engine_generation);
                }
            }
            if pending.routing {
                state.app.plugin_state.finish_routing_apply(succeeded);
                if let Err(failure) = &result
                    && !deferred
                {
                    state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                        format!("Plugin update failed: {}", failure.error),
                    ));
                }
            }
            if pending.audition {
                Self::acknowledge_headphone_audition(state, succeeded);
            }
            return true;
        }
        false
    }

    fn acknowledge_headphone_audition(state: &mut AppState, succeeded: bool) {
        Self::acknowledge_headphone_audition_for_app(&mut state.app, &state.player, succeeded);
    }

    fn acknowledge_headphone_audition_for_app(
        app: &mut crate::app::App,
        player: &crate::app::player_handle::PlayerHandle,
        succeeded: bool,
    ) {
        if app.finish_headphone_audition_update(succeeded) {
            let stopped = player.pause().is_ok() || player.stop().is_ok();
            if stopped {
                app.playback.is_playing = false;
            }
            app.ui_state.toast_message = Some(crate::app::ToastMessage::error(if stopped {
                "Could not restore the audition chain. Playback paused; retry Stop preview."
            } else {
                "Could not restore or stop audition playback. Retry Stop preview."
            }));
        }
    }

    fn adjust_selected_plugin_param(state: &mut AppState, delta: f64) {
        if state.app.ui_state.current_screen == crate::app::types::Screen::PluginGraph {
            if state
                .app
                .plugin_state
                .graph_state
                .editing_graph_node_uuid
                .is_some()
            {
                state.app.adjust_selected_param(delta);
            }
            return;
        }
        let selected = state.app.plugin_state.selected_plugin_index;
        state.app.plugin_state.editing_plugin_index = state
            .app
            .plugin_state
            .graph
            .get_plugin(selected)
            .map(|_| selected);
        state.app.adjust_selected_param(delta);
    }

    /// Apply a pending plugin update to the audio engine.
    /// Called from the timer callback when there's a pending update.
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Preserve owned commands in the application state and plugin update interfaces"
    )]
    fn apply_plugin_update(state: &mut AppState, update_type: PluginUpdateType) {
        // Snapshot requests are issued earlier in the tick. Fence their
        // pre-command data before a player command can be accepted.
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
        if !matches!(update_type, PluginUpdateType::Structural) {
            // Parameter-only submissions are not acknowledged by this path.
            state
                .app
                .plugin_state
                .update_state
                .acknowledged_processing_graph = None;
        }
        let plugin_state_snapshot = match update_type {
            PluginUpdateType::Structural => Some(state.app.plugin_state.clone()),
            PluginUpdateType::Parameter { .. }
            | PluginUpdateType::ParameterByNodeId { .. }
            | PluginUpdateType::Action { .. } => None,
        };

        let result = match update_type {
            PluginUpdateType::Action {
                node_id,
                param_index,
                key,
                value,
                request_id,
                ..
            } => {
                #[cfg(not(feature = "dev-api"))]
                let _ = param_index;
                let target = if let Some(node_id) = node_id {
                    state
                        .app
                        .plugin_state
                        .graph
                        .nodes
                        .get(&node_id)
                        .and_then(|node| {
                            state
                                .app
                                .plugin_state
                                .graph
                                .get_engine_index(node_id)
                                .map(|engine_index| (node.plugin.id, engine_index))
                        })
                } else {
                    None
                };
                if let Some((instance_id, engine_index)) = target {
                    #[cfg(not(feature = "dev-api"))]
                    let _ = instance_id;
                    #[cfg(feature = "dev-api")]
                    let result = Self::submit_action_update(
                        state,
                        instance_id,
                        engine_index,
                        param_index,
                        key.to_string(),
                        value.to_string(),
                    );
                    #[cfg(not(feature = "dev-api"))]
                    let result = state.player.set_plugin_action(
                        engine_index,
                        key.to_string(),
                        value.to_string(),
                    );
                    #[cfg(feature = "dev-api")]
                    if let Some(receipt) =
                        &mut state.app.plugin_state.update_state.last_parameter_receipt
                    {
                        receipt.request_id = request_id;
                    }
                    #[cfg(not(feature = "dev-api"))]
                    let _ = request_id;
                    result
                } else {
                    state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                        "This profile action needs an active plugin. Start playback or apply the routing graph first."
                            .to_string(),
                    ));
                    #[cfg(feature = "dev-api")]
                    Self::record_submission_error(
                        state,
                        0,
                        param_index,
                        "Action target absent from engine".to_string(),
                    );
                    #[cfg(feature = "dev-api")]
                    if let Some(receipt) =
                        &mut state.app.plugin_state.update_state.last_parameter_receipt
                    {
                        receipt.request_id = request_id;
                        receipt.key = key.to_string();
                        receipt.requested_value = value.to_string();
                    }
                    Ok(())
                }
            }
            PluginUpdateType::Parameter {
                plugin_index,
                param_index,
            } => {
                // Zero-dropout individual parameter update
                if let Some(plugin) = state.app.plugin_state.graph.get_plugin(plugin_index) {
                    // We must map the UI index to the Engine index because the Engine reorders plugins
                    // (analyzers moved to the end) and filters out disabled ones.
                    if let Some(engine_index) = state
                        .app
                        .plugin_state
                        .graph
                        .get_engine_index_by_linear_position(plugin_index)
                    {
                        if let Some((param_id, value)) =
                            param_index_to_engine_param(&plugin.settings, param_index)
                        {
                            Self::submit_parameter_update(
                                state,
                                plugin.id,
                                engine_index,
                                param_index,
                                param_id,
                                value,
                            )
                        } else {
                            // Parameter not supported for individual update, fall back to structural
                            #[cfg(feature = "dev-api")]
                            {
                                Self::submit_structural_parameter_update(
                                    state,
                                    plugin.id,
                                    param_index,
                                )
                            }
                            #[cfg(not(feature = "dev-api"))]
                            {
                                let device_name = state
                                    .app
                                    .audio_device_state
                                    .current_output_device_name
                                    .as_deref();
                                let track_sample_rate =
                                    state.app.playback.sample_rate.unwrap_or(48000);
                                let sample_rate =
                                    crate::app::state::audio_device::output_sample_rate_for_track(
                                        track_sample_rate,
                                        device_name,
                                    );
                                if state.app.plugin_state.is_rack_available() {
                                    let plugins =
                                        state.app.plugin_state.graph.to_plugin_configs(sample_rate);
                                    state.player.update_plugins(plugins)
                                } else {
                                    let graph = state
                                        .app
                                        .plugin_state
                                        .graph
                                        .to_plugin_graph_config(sample_rate);
                                    state.player.update_plugin_graph(graph)
                                }
                            }
                        }
                    } else {
                        // Plugin is disabled or not found in engine map - ignore or full update
                        #[cfg(feature = "dev-api")]
                        Self::record_deferred_parameter_update(
                            state,
                            plugin.id,
                            param_index,
                            "Plugin disabled or absent from engine",
                        );
                        Ok(())
                    }
                } else {
                    #[cfg(feature = "dev-api")]
                    Self::record_deferred_parameter_update(
                        state,
                        0,
                        param_index,
                        "Plugin not found",
                    );
                    Ok(()) // Plugin not found, ignore
                }
            }
            PluginUpdateType::ParameterByNodeId {
                node_id,
                param_index,
            } => {
                // Zero-dropout parameter update via graph node ID (works for non-linear graphs)
                if let Some(node) = state.app.plugin_state.graph.nodes.get(&node_id) {
                    if let Some(engine_index) =
                        state.app.plugin_state.graph.get_engine_index(node_id)
                    {
                        if let Some((param_id, value)) =
                            param_index_to_engine_param(&node.plugin.settings, param_index)
                        {
                            Self::submit_parameter_update(
                                state,
                                node.plugin.id,
                                engine_index,
                                param_index,
                                param_id,
                                value,
                            )
                        } else {
                            // Fall back to structural rebuild
                            #[cfg(feature = "dev-api")]
                            {
                                Self::submit_structural_parameter_update(
                                    state,
                                    node.plugin.id,
                                    param_index,
                                )
                            }
                            #[cfg(not(feature = "dev-api"))]
                            {
                                let device_name = state
                                    .app
                                    .audio_device_state
                                    .current_output_device_name
                                    .as_deref();
                                let track_sample_rate =
                                    state.app.playback.sample_rate.unwrap_or(48000);
                                let sample_rate =
                                    crate::app::state::audio_device::output_sample_rate_for_track(
                                        track_sample_rate,
                                        device_name,
                                    );
                                if state.app.plugin_state.is_rack_available() {
                                    let plugins =
                                        state.app.plugin_state.graph.to_plugin_configs(sample_rate);
                                    state.player.update_plugins(plugins)
                                } else {
                                    let graph = state
                                        .app
                                        .plugin_state
                                        .graph
                                        .to_plugin_graph_config(sample_rate);
                                    state.player.update_plugin_graph(graph)
                                }
                            }
                        }
                    } else {
                        #[cfg(feature = "dev-api")]
                        Self::record_deferred_parameter_update(
                            state,
                            node.plugin.id,
                            param_index,
                            "Node disabled or absent from engine",
                        );
                        Ok(()) // Node disabled or not in engine
                    }
                } else {
                    #[cfg(feature = "dev-api")]
                    Self::record_deferred_parameter_update(state, 0, param_index, "Node not found");
                    Ok(()) // Node not found
                }
            }
            PluginUpdateType::Structural => {
                // Full plugin chain rebuild — but the *kind* of rebuild
                // depends on topology. Linear chains flush via
                // `update_plugins` (preserves the analyzer-reordering rules
                // baked into the chain path). Non-linear graphs MUST flush
                // via `update_plugin_graph`; flattening them through
                // `to_plugin_configs` topo-sorts the DAG into a single
                // chain, silently dropping parallel branches and routed
                // bass-management — which is exactly what
                // `apply_room_eq_as_graph` set up.
                let device_name = state
                    .app
                    .audio_device_state
                    .current_output_device_name
                    .as_deref();
                let track_sample_rate = state.app.playback.sample_rate.unwrap_or(48000);
                let sample_rate = crate::app::state::audio_device::output_sample_rate_for_track(
                    track_sample_rate,
                    device_name,
                );
                // Invalidate the workflow canvas so the graph view rebuilds
                state.app.plugin_state.graph_state.workflow_canvas = None;
                if state.app.plugin_state.is_rack_available() {
                    let plugins = state.app.plugin_state.graph.to_plugin_configs(sample_rate);
                    log::warn!(
                        "[GPUI] Structural update (linear): sending {} plugins to engine (expected output: {} channels) at {}Hz",
                        plugins.len(),
                        state.app.plugin_state.graph.output_channels(),
                        sample_rate
                    );
                    #[cfg(feature = "dev-api")]
                    let submitted = state.player.update_plugins_qa_receipt(plugins);
                    #[cfg(not(feature = "dev-api"))]
                    let submitted = state.player.update_plugins_with_receipt(plugins);
                    submitted.map(|receipt| {
                        #[cfg(feature = "dev-api")]
                        Self::record_direct_structural_receipt(state, sample_rate, &receipt);
                        state.app.plugin_state.update_state.pending_ack =
                            Some(crate::app::state::plugin::PluginUpdateAcknowledgement {
                                receipt,
                                correction_revisions: state.app.pending_correction_revisions(),
                                submitted_processing_graph: state
                                    .app
                                    .correction_processing_snapshot(),
                                submitted_graph: serde_json::to_value(
                                    &state.app.plugin_state.graph,
                                )
                                .ok(),
                                routing: state
                                    .app
                                    .plugin_state
                                    .graph_state
                                    .applying_original
                                    .is_some(),
                                audition: state
                                    .app
                                    .measurement_state
                                    .headphone_eq_state
                                    .audition
                                    .as_ref()
                                    .is_some_and(sotf_audio_player::controllers::eq_audition::EqAudition::is_pending),
                            });
                    })
                } else {
                    let graph_config = state
                        .app
                        .plugin_state
                        .graph
                        .to_plugin_graph_config(sample_rate);
                    log::warn!(
                        "[GPUI] Structural update (graph): sending {} nodes, {} edges to engine at {}Hz",
                        graph_config.nodes.len(),
                        graph_config.edges.len(),
                        sample_rate
                    );
                    #[cfg(feature = "dev-api")]
                    let submitted = state.player.update_plugin_graph_qa_receipt(graph_config);
                    #[cfg(not(feature = "dev-api"))]
                    let submitted = state.player.update_plugin_graph_with_receipt(graph_config);
                    submitted.map(|receipt| {
                        #[cfg(feature = "dev-api")]
                        Self::record_direct_structural_receipt(state, sample_rate, &receipt);
                        state.app.plugin_state.update_state.pending_ack =
                            Some(crate::app::state::plugin::PluginUpdateAcknowledgement {
                                receipt,
                                correction_revisions: state.app.pending_correction_revisions(),
                                submitted_processing_graph: state
                                    .app
                                    .correction_processing_snapshot(),
                                submitted_graph: serde_json::to_value(
                                    &state.app.plugin_state.graph,
                                )
                                .ok(),
                                routing: state
                                    .app
                                    .plugin_state
                                    .graph_state
                                    .applying_original
                                    .is_some(),
                                audition: state
                                    .app
                                    .measurement_state
                                    .headphone_eq_state
                                    .audition
                                    .as_ref()
                                    .is_some_and(sotf_audio_player::controllers::eq_audition::EqAudition::is_pending),
                            });
                    })
                }
            }
        };

        if let Err(e) = result {
            #[cfg(feature = "dev-api")]
            if state
                .app
                .plugin_state
                .update_state
                .last_parameter_receipt
                .is_none()
                && state.app.plugin_state.update_state.parameter_request_id > 0
            {
                let (instance_id, param_index) = state
                    .app
                    .plugin_state
                    .update_state
                    .last_edit_target
                    .unwrap_or((0, usize::MAX));
                Self::record_submission_error(state, instance_id, param_index, e.to_string());
            }
            if let Some(graph) = state.app.correction_processing_snapshot() {
                state.app.acknowledge_correction_application(
                    state.app.pending_correction_revisions(),
                    &graph,
                    false,
                );
            }
            log::warn!("Failed to apply plugin update: {e}");
            if let Some(snapshot) = plugin_state_snapshot {
                state
                    .app
                    .rollback_failed_plugin_update(snapshot, e.to_string());
            } else {
                state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(format!(
                    "Plugin update failed: {e}"
                )));
            }
            state.app.plugin_state.finish_routing_apply(false);
            if let Ok(submitted) = serde_json::to_value(&state.app.plugin_state.graph) {
                state
                    .app
                    .plugin_state
                    .settle_resource_edits(&submitted, false);
            }
            Self::acknowledge_headphone_audition(state, false);
        }
    }

    fn move_plugin_up(&mut self, _: &MovePluginUp, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state
                .app
                .move_plugin_up(state.app.plugin_state.selected_plugin_index);
        });
        cx.notify();
    }

    fn move_plugin_down(&mut self, _: &MovePluginDown, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state
                .app
                .move_plugin_down(state.app.plugin_state.selected_plugin_index);
        });
        cx.notify();
    }

    fn toggle_plugin(&mut self, _: &TogglePlugin, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state
                .app
                .toggle_plugin(state.app.plugin_state.selected_plugin_index);
        });
        cx.notify();
    }

    // Quick plugin add shortcuts generated by macro
    quick_add_plugin_handler!(quick_add_eq, QuickAddEQ, sotf_audio_player::PluginType::EQ);
    quick_add_plugin_handler!(
        quick_add_gain,
        QuickAddGain,
        sotf_audio_player::PluginType::Gain
    );
    quick_add_plugin_handler!(
        quick_add_upmixer,
        QuickAddUpmixer,
        sotf_audio_player::PluginType::Upmixer
    );
    quick_add_plugin_handler!(
        quick_add_aae,
        QuickAddAAE,
        sotf_audio_player::PluginType::AAE
    );
    quick_add_plugin_handler!(
        quick_add_compressor,
        QuickAddCompressor,
        sotf_audio_player::PluginType::Compressor
    );
    quick_add_plugin_handler!(
        quick_add_gate,
        QuickAddGate,
        sotf_audio_player::PluginType::Gate
    );
    quick_add_plugin_handler!(
        quick_add_limiter,
        QuickAddLimiter,
        sotf_audio_player::PluginType::Limiter
    );
    quick_add_plugin_handler!(
        quick_add_expander,
        QuickAddExpander,
        sotf_audio_player::PluginType::Expander
    );
    quick_add_plugin_handler!(
        quick_add_mbcomp,
        QuickAddMultibandCompressor,
        sotf_audio_player::PluginType::MultibandCompressor
    );
    quick_add_plugin_handler!(
        quick_add_mbexp,
        QuickAddMultibandExpander,
        sotf_audio_player::PluginType::MultibandExpander
    );
    quick_add_plugin_handler!(
        quick_add_loudness,
        QuickAddLoudness,
        sotf_audio_player::PluginType::LoudnessCompensation
    );
    quick_add_plugin_handler!(
        quick_add_fletcher,
        QuickAddFletcherMunson,
        sotf_audio_player::PluginType::FletcherMunson
    );
    quick_add_plugin_handler!(
        quick_add_binaural,
        QuickAddBinaural,
        sotf_audio_player::PluginType::BinauralDecoder
    );
    quick_add_plugin_handler!(
        quick_add_convolution,
        QuickAddConvolution,
        sotf_audio_player::PluginType::Convolution
    );
    quick_add_plugin_handler!(
        quick_add_loudness_monitor,
        QuickAddLoudnessMonitor,
        sotf_audio_player::PluginType::LoudnessMonitor
    );
    quick_add_plugin_handler!(
        quick_add_spectrum,
        QuickAddSpectrum,
        sotf_audio_player::PluginType::SpectrumAnalyzer
    );
    quick_add_plugin_handler!(
        quick_add_mutesolo,
        QuickAddMuteSolo,
        sotf_audio_player::PluginType::ChannelMuteSolo
    );
    quick_add_plugin_handler!(
        quick_add_xtc,
        QuickAddXTC,
        sotf_audio_player::PluginType::XTC
    );
    quick_add_plugin_handler!(
        quick_add_denoiser,
        QuickAddDenoiser,
        sotf_audio_player::PluginType::Denoiser
    );
    quick_add_plugin_handler!(
        quick_add_pnd,
        QuickAddPnd,
        sotf_audio_player::PluginType::Pnd
    );
    quick_add_plugin_handler!(
        quick_add_ab_compare,
        QuickAddABCompare,
        sotf_audio_player::PluginType::ABCompare
    );
    quick_add_plugin_handler!(
        quick_add_downmix,
        QuickAddDownmix,
        sotf_audio_player::PluginType::Downmix
    );
    quick_add_plugin_handler!(
        quick_add_mono_to_stereo,
        QuickAddMonoToStereo,
        sotf_audio_player::PluginType::MonoToStereo
    );
    quick_add_plugin_handler!(
        quick_add_band_split,
        QuickAddBandSplit,
        sotf_audio_player::PluginType::BandSplit
    );
    quick_add_plugin_handler!(
        quick_add_band_merge,
        QuickAddBandMerge,
        sotf_audio_player::PluginType::BandMerge
    );
    quick_add_plugin_handler!(
        quick_add_crossfeed,
        QuickAddCrossfeed,
        sotf_audio_player::PluginType::Crossfeed
    );
    quick_add_plugin_handler!(
        quick_add_delay,
        QuickAddDelay,
        sotf_audio_player::PluginType::Delay
    );
    quick_add_plugin_handler!(
        quick_add_aec,
        QuickAddAec,
        sotf_audio_player::PluginType::Aec
    );
    quick_add_plugin_handler!(
        quick_add_beamformer,
        QuickAddBeamformer,
        sotf_audio_player::PluginType::Beamformer
    );
    quick_add_plugin_handler!(
        quick_add_transient_shaper,
        QuickAddTransientShaper,
        sotf_audio_player::PluginType::TransientShaper
    );
    quick_add_plugin_handler!(
        quick_add_saturation,
        QuickAddSaturation,
        sotf_audio_player::PluginType::Saturation
    );
    quick_add_plugin_handler!(
        quick_add_dynamic_eq,
        QuickAddDynamicEq,
        sotf_audio_player::PluginType::DynamicEq
    );
    quick_add_plugin_handler!(
        quick_add_linear_phase_eq,
        QuickAddLinearPhaseEq,
        sotf_audio_player::PluginType::LinearPhaseEq
    );
    quick_add_plugin_handler!(
        quick_add_spectral_compressor,
        QuickAddSpectralCompressor,
        sotf_audio_player::PluginType::SpectralCompressor
    );

    fn increment_plugin_param(
        &mut self,
        _: &IncrementPluginParam,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            Self::adjust_selected_plugin_param(state, 1.0);
        });
        cx.notify();
    }

    fn decrement_plugin_param(
        &mut self,
        _: &DecrementPluginParam,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            Self::adjust_selected_plugin_param(state, -1.0);
        });
        cx.notify();
    }

    fn increment_plugin_param_large(
        &mut self,
        _: &IncrementPluginParamLarge,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            Self::adjust_selected_plugin_param(state, 10.0);
        });
        cx.notify();
    }

    fn decrement_plugin_param_large(
        &mut self,
        _: &DecrementPluginParamLarge,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            Self::adjust_selected_plugin_param(state, -10.0);
        });
        cx.notify();
    }

    fn increment_plugin_param_small(
        &mut self,
        _: &IncrementPluginParamSmall,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            Self::adjust_selected_plugin_param(state, 0.1);
        });
        cx.notify();
    }

    fn decrement_plugin_param_small(
        &mut self,
        _: &DecrementPluginParamSmall,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            Self::adjust_selected_plugin_param(state, -0.1);
        });
        cx.notify();
    }

    fn select_band_global(&mut self, _: &SelectBandGlobal, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band = 0;
        });
        cx.notify();
    }
    fn select_band_1(&mut self, _: &SelectBand1, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band = 1;
        });
        cx.notify();
    }
    fn select_band_2(&mut self, _: &SelectBand2, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band = 2;
        });
        cx.notify();
    }
    fn select_band_3(&mut self, _: &SelectBand3, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band = 3;
        });
        cx.notify();
    }
    fn select_band_4(&mut self, _: &SelectBand4, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band = 4;
        });
        cx.notify();
    }
    fn select_band_5(&mut self, _: &SelectBand5, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band = 5;
        });
        cx.notify();
    }

    fn select_next_eq_band(
        &mut self,
        _: &SelectNextEqBand,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band += 1;
        });
        cx.notify();
    }

    fn select_prev_eq_band(
        &mut self,
        _: &SelectPrevEqBand,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.selected_eq_band =
                state.app.plugin_state.selected_eq_band.saturating_sub(1);
        });
        cx.notify();
    }

    fn toggle_simple_view(&mut self, _: &ToggleSimpleView, _: &mut Window, cx: &mut Context<Self>) {
        use crate::app::state::plugin::PluginUiView;
        self.state.update(cx, |state, _cx| {
            state.app.plugin_state.plugin_ui_state.plugin_ui_view = if state
                .app
                .plugin_state
                .plugin_ui_state
                .plugin_ui_view
                .is_simple()
            {
                PluginUiView::UI
            } else {
                PluginUiView::Simple
            };
        });
        cx.notify();
    }

    fn toggle_ab_path(&mut self, _: &ToggleABPath, _: &mut Window, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _cx| {
            let plugin_idx = state.app.plugin_state.selected_plugin_index;
            let mix_param_idx = sotf_plugins::param_specs::index_of(
                sotf_plugins::param_specs::ab_compare::PARAMS,
                "mix",
            );
            let mix_display_scale =
                sotf_plugins::param_specs::ab_compare::PARAMS[mix_param_idx].display_scale;
            let next_update = state
                .app
                .plugin_state
                .graph
                .get_plugin(plugin_idx)
                .and_then(|plugin| match &plugin.settings {
                    sotf_audio_player::PluginSettings::ABCompare {
                        mix,
                        mix_mode,
                        selected_path,
                        ..
                    } => Some(if *mix_mode == 1 {
                        (2, if *selected_path == 0 { 1.0 } else { 0.0 })
                    } else {
                        (
                            mix_param_idx,
                            if *mix >= 0.0 {
                                -mix_display_scale
                            } else {
                                mix_display_scale
                            },
                        )
                    }),
                    _ => None,
                });
            if let Some((param_idx, value)) = next_update {
                state.app.set_plugin_param(plugin_idx, param_idx, value);
            }
        });
        cx.notify();
    }

    // Level meter actions generated by macro
    state_method_handler!(
        select_next_meter_group,
        SelectNextMeterGroup,
        select_next_level_meter_group
    );
    state_method_handler!(
        select_prev_meter_group,
        SelectPrevMeterGroup,
        select_previous_level_meter_group
    );
    state_method_handler!(toggle_meter_mute, ToggleMeterMute, toggle_level_meter_mute);
    state_method_handler!(toggle_meter_solo, ToggleMeterSolo, toggle_level_meter_solo);
    state_method_handler!(toggle_meter_dim, ToggleMeterDim, toggle_level_meter_dim);
    state_method_handler!(
        clear_meter_mutes_solos,
        ClearMeterMutesSolos,
        clear_level_meter_mutes_and_solos
    );
}
