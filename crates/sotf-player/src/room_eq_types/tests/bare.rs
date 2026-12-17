use super::super::build::build_room_eq_plugin_graph_config;
use super::super::*;
use roomeq_model::BassManagementReport;
use roomeq_model::BassManagementRoute;
use roomeq_model::BassManagementRoutingGraph;
pub use roomeq_model::ChannelDspChain;
pub use roomeq_model::DriverDspChain;
pub use roomeq_model::DspChainOutput;
use roomeq_model::OptimizationMetadata;
use roomeq_model::PluginConfigWrapper;

/// Build a bare `ChannelDspChain` with all optional curve/IR fields
/// defaulted to `None`. The `is_rack_compatible` check only looks at
/// `drivers`, so the rest of the fields are irrelevant here and we
/// don't want to repeat them at every call site.
pub(super) fn bare_chain(name: &str, drivers: Option<Vec<DriverDspChain>>) -> ChannelDspChain {
    ChannelDspChain {
        channel: name.to_string(),
        plugins: vec![],
        drivers,
        initial_curve: None,
        final_curve: None,
        eq_response: None,
        target_curve: None,
        physical_correction_target: None,
        pre_ir: None,
        post_ir: None,
        fir_temporal_masking: None,
        speech_transmission: None,
        direct_early_late_correction: None,
        joint_sub: None,
        early_late_curves: None,
        early_reflections: None,
        t60_octaves: None,
        waterfall: None,
        resonance_decays: None,
        wavelet: None,
    }
}

fn bare_driver(name: &str, index: usize) -> DriverDspChain {
    DriverDspChain {
        measured_acoustics: None,
        name: name.to_string(),
        index,
        plugins: vec![],
        initial_curve: None,
        measured_band_hz: None,
    }
}

pub(super) fn bare_output(channels: Vec<(String, ChannelDspChain)>) -> DspChainOutput {
    DspChainOutput {
        version: "1.0.0".to_string(),
        artifact_bundle_schema_version: None,
        global_plugins: Vec::new(),
        channels: channels.into_iter().collect(),
        metadata: None,
        deployed_source_curves: Default::default(),
        correction_decisions: None,
    }
}

#[test]
fn easy_stereo_output_applies_as_editable_persistable_rack() {
    use crate::autoeq::{RoomEqApplyOutcome, apply_room_eq_to_chain};
    use crate::plugin_graph::PluginGraph;

    let channel = |name: &str| {
        let mut chain = bare_chain(name, None);
        chain.plugins.push(PluginConfigWrapper {
            plugin_type: "eq".to_string(),
            parameters: serde_json::json!({
                "filters": [{
                    "filter_type": "peak",
                    "frequency": 100.0,
                    "q": 1.0,
                    "gain_db": -2.0
                }]
            }),
        });
        chain
    };
    let output = bare_output(vec![
        ("L".to_string(), channel("L")),
        ("R".to_string(), channel("R")),
    ]);
    let mut graph = PluginGraph::with_default_rack();
    let channel_names = vec!["L".to_string(), "R".to_string()];

    let outcome = apply_room_eq_to_chain(&mut graph, &output, 48_000.0, &channel_names).unwrap();
    assert!(matches!(outcome, RoomEqApplyOutcome::Rack(_)));
    assert!(graph.is_linear());

    let encoded = serde_json::to_string(&graph).unwrap();
    let mut restored: PluginGraph = serde_json::from_str(&encoded).unwrap();
    let previous_count = restored.plugin_count();
    restored.add_plugin(&crate::PluginType::Gain).unwrap();
    assert_eq!(restored.plugin_count(), previous_count + 1);
}

#[test]
fn test_is_rack_compatible_no_drivers() {
    let output = bare_output(vec![
        ("L".to_string(), bare_chain("L", None)),
        ("R".to_string(), bare_chain("R", None)),
    ]);
    assert!(output.is_rack_compatible());
}

#[test]
fn test_is_rack_compatible_with_drivers() {
    let output = bare_output(vec![(
        "L".to_string(),
        bare_chain("L", Some(vec![bare_driver("woofer", 0)])),
    )]);
    assert!(!output.is_rack_compatible());
}

#[test]
fn test_is_rack_compatible_mixed() {
    let output = bare_output(vec![
        ("L".to_string(), bare_chain("L", None)),
        (
            "R".to_string(),
            bare_chain("R", Some(vec![bare_driver("woofer", 0)])),
        ),
    ]);
    assert!(!output.is_rack_compatible());
}

#[test]
fn test_is_rack_compatible_empty() {
    let output = bare_output(vec![]);
    assert!(output.is_rack_compatible());
}

#[test]
fn test_build_room_eq_graph_emits_driver_branches_before_channel_plugins() {
    let mut woofer = bare_driver("woofer", 0);
    woofer.plugins.push(PluginConfigWrapper {
        plugin_type: "gain".to_string(),
        parameters: serde_json::json!({
            "label": "woofer_gain",
            "gain_db": -1.0
        }),
    });
    let mut tweeter = bare_driver("tweeter", 1);
    tweeter.plugins.push(PluginConfigWrapper {
        plugin_type: "crossover".to_string(),
        parameters: serde_json::json!({
            "label": "tweeter_highpass",
            "type": "LR24",
            "frequency": 1_500.0,
            "output": "high"
        }),
    });
    let mut chain = bare_chain("left", Some(vec![woofer, tweeter]));
    chain.plugins.push(PluginConfigWrapper {
        plugin_type: "eq".to_string(),
        parameters: serde_json::json!({
            "label": "after_driver_eq",
            "filters": []
        }),
    });

    let output = bare_output(vec![("left".to_string(), chain)]);
    let graph = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
    let labeled_nodes: Vec<_> = graph
        .nodes
        .iter()
        .filter_map(|node| {
            node.parameters
                .get("label")
                .and_then(|label| label.as_str())
                .map(|label| (node.id, label))
        })
        .collect();
    let driver_sum_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "room_eq_driver_sum_left")
        .map(|(id, _)| *id)
        .expect("driver sum node");
    let woofer_gain_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "woofer_gain")
        .map(|(id, _)| *id)
        .expect("woofer gain node");
    let tweeter_highpass_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "tweeter_highpass")
        .map(|(id, _)| *id)
        .expect("tweeter highpass node");
    let channel_eq_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "after_driver_eq")
        .map(|(id, _)| *id)
        .expect("channel EQ node");

    assert!(
        graph
            .edges
            .iter()
            .any(|edge| { edge.from_node == woofer_gain_id && edge.to_node == driver_sum_id })
    );
    assert!(
        graph
            .edges
            .iter()
            .any(|edge| { edge.from_node == tweeter_highpass_id && edge.to_node == driver_sum_id })
    );
    assert!(
        graph
            .edges
            .iter()
            .any(|edge| { edge.from_node == driver_sum_id && edge.to_node == channel_eq_id })
    );
}

#[test]
fn test_build_room_eq_graph_ctc_uses_stereo_input_and_speaker_branches() {
    let mut output = bare_output(vec![
        (
            "left".to_string(),
            ChannelDspChain {
                plugins: vec![PluginConfigWrapper {
                    plugin_type: "gain".to_string(),
                    parameters: serde_json::json!({
                        "label": "left_trim",
                        "gain_db": -1.0
                    }),
                }],
                ..bare_chain("left", None)
            },
        ),
        (
            "right".to_string(),
            ChannelDspChain {
                plugins: vec![PluginConfigWrapper {
                    plugin_type: "gain".to_string(),
                    parameters: serde_json::json!({
                        "label": "right_trim",
                        "gain_db": -2.0
                    }),
                }],
                ..bare_chain("right", None)
            },
        ),
        (
            "center".to_string(),
            ChannelDspChain {
                plugins: vec![PluginConfigWrapper {
                    plugin_type: "eq".to_string(),
                    parameters: serde_json::json!({
                        "label": "center_eq",
                        "filters": []
                    }),
                }],
                ..bare_chain("center", None)
            },
        ),
    ]);
    output.global_plugins.push(PluginConfigWrapper {
        plugin_type: "xtc".to_string(),
        parameters: serde_json::json!({
            "source_mode": "roomeq_recommended",
            "recommended_matrix_file": "/tmp/recommended_xtc_matrix.json",
            "metadata": {
                "speakers": ["L", "R", "C"]
            }
        }),
    });
    output.metadata = Some(OptimizationMetadata {
        final_convolution_sha256: None,
        qa_seed_distribution: None,
        operation_gates: None,
        provisional_decisions: Vec::new(),
        audibility_veto: None,
        veto_adjudication: None,
        pre_score: 1.0,
        post_score: 0.5,
        algorithm: "test".to_string(),
        loss_type: None,
        iterations: 1,
        timestamp: "test".to_string(),
        effective_config: None,
        mixed_phase_per_channel: None,
        optimizer_evidence: None,
        inter_channel_deviation: None,
        epa_per_channel: None,
        epa_multichannel: None,
        epa_provenance: None,
        playback_summary: None,
        group_delay: None,
        perceptual_metrics: None,
        home_cinema_layout: None,
        multi_seat_coverage: None,
        multi_seat_correction: None,
        bass_management: None,
        timing_diagnostics: None,
        supporting_source: None,
        correction_acceptance: None,
        stage_outcomes: vec![],
        ctc: Some(roomeq_model::CtcReport {
            enabled: true,
            source: "measured".to_string(),
            artifact: "/tmp/recommended_xtc_matrix.json".to_string(),
            speakers: vec!["L".to_string(), "R".to_string(), "C".to_string()],
            ears: vec!["left_ear".to_string(), "right_ear".to_string()],
            head_positions: 1,
            fir_taps: 64,
            latency_samples: 32,
            latency_ms: 0.67,
            max_filter_gain_db: 6.0,
            max_condition_number: 10.0,
            mean_reconstruction_error: 0.1,
            worst_position_error: 0.2,
            mean_crosstalk_residual_db: -20.0,
            max_electrical_sum_gain_db: 3.0,
            driver_headroom_limited: false,
            room_eq_correction_applied: true,
            room_eq_correction_channels: vec![
                "left".to_string(),
                "right".to_string(),
                "center".to_string(),
            ],
            delivered_response: None,
            binaural_diagnostics: None,
        }),
        perceptual_policy: None,
        bootstrap_uncertainty: None,
        validation_bundle: None,
        t60_flatness_tolerance_s: None,
        ..Default::default()
    });

    let graph = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
    let xtc = graph
        .nodes
        .iter()
        .find(|node| node.plugin_type == "xtc")
        .expect("ctc global xtc node");
    assert_eq!(xtc.input_channels, 2);

    // Factored linear emission: after XTC (which widens to 3 channels
    // per the speakers list) we expect exactly one each of gain_pre,
    // eq_pre, eq_post, gain_post, each carrying per-channel arrays.
    let labeled_nodes: Vec<_> = graph
        .nodes
        .iter()
        .filter_map(|node| {
            node.parameters
                .get("label")
                .and_then(|label| label.as_str())
                .map(|label| (node.id, node.input_channels, label))
        })
        .collect();
    // Per-channel chain plugin labels are now folded into the factored
    // arrays — they don't survive as standalone nodes.
    for fold_name in ["left_trim", "right_trim", "center_eq"] {
        assert!(
            !labeled_nodes
                .iter()
                .any(|(_, _, label)| *label == fold_name),
            "{fold_name} should be folded into the factored per-channel arrays"
        );
    }
    // The factored nodes exist at the post-XTC width.
    for role in [
        "room_eq_gain_pre",
        "room_eq_eq_pre",
        "room_eq_eq_post",
        "room_eq_gain_post",
    ] {
        let (node_id, input_channels, _) = labeled_nodes
            .iter()
            .find(|(_, _, label)| *label == role)
            .unwrap_or_else(|| panic!("missing {role}"));
        assert_eq!(*input_channels, 3, "{role} must be at post-XTC width");
        // XTC feeds the factored chain head (gain_pre).
        if role == "room_eq_gain_pre" {
            assert!(
                graph
                    .edges
                    .iter()
                    .any(|edge| edge.from_node == xtc.id && edge.to_node == *node_id),
                "xtc should feed room_eq_gain_pre"
            );
        }
    }
    // The folded values land at the right channel index. left=0, right=1,
    // center=2 per `linear_room_eq_output_order` (CTC speakers list).
    let gain_pre = graph
        .nodes
        .iter()
        .find(|n| n.parameters.get("label").and_then(|l| l.as_str()) == Some("room_eq_gain_pre"))
        .unwrap();
    let gains: Vec<f32> = gain_pre.parameters["channel_gains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap() as f32)
        .collect();
    assert_eq!(gains[0], -1.0, "left channel pre gain folded");
    assert_eq!(gains[1], -2.0, "right channel pre gain folded");
    // center has eq, no gain
    assert_eq!(gains[2], 0.0);
}

#[test]
fn test_build_room_eq_graph_tracks_global_variable_channel_widths() {
    let mut output = bare_output(vec![
        ("left".to_string(), bare_chain("left", None)),
        ("right".to_string(), bare_chain("right", None)),
        ("center".to_string(), bare_chain("center", None)),
    ]);
    output.global_plugins.push(PluginConfigWrapper {
        plugin_type: "downmix".to_string(),
        parameters: serde_json::json!({
            "input_channels": 6
        }),
    });
    output.global_plugins.push(PluginConfigWrapper {
        plugin_type: "xtc".to_string(),
        parameters: serde_json::json!({
            "source_mode": "roomeq_recommended",
            "recommended_matrix_file": "/tmp/recommended_xtc_matrix.json",
            "metadata": {
                "speakers": ["L", "R", "C"]
            }
        }),
    });
    output.metadata = Some(OptimizationMetadata {
        final_convolution_sha256: None,
        qa_seed_distribution: None,
        operation_gates: None,
        provisional_decisions: Vec::new(),
        audibility_veto: None,
        veto_adjudication: None,
        pre_score: 1.0,
        post_score: 0.5,
        algorithm: "test".to_string(),
        loss_type: None,
        iterations: 1,
        timestamp: "test".to_string(),
        effective_config: None,
        mixed_phase_per_channel: None,
        optimizer_evidence: None,
        inter_channel_deviation: None,
        epa_per_channel: None,
        epa_multichannel: None,
        epa_provenance: None,
        playback_summary: None,
        group_delay: None,
        perceptual_metrics: None,
        home_cinema_layout: None,
        multi_seat_coverage: None,
        multi_seat_correction: None,
        bass_management: None,
        timing_diagnostics: None,
        supporting_source: None,
        correction_acceptance: None,
        stage_outcomes: vec![],
        ctc: Some(roomeq_model::CtcReport {
            enabled: true,
            source: "measured".to_string(),
            artifact: "/tmp/recommended_xtc_matrix.json".to_string(),
            speakers: vec!["L".to_string(), "R".to_string(), "C".to_string()],
            ears: vec!["left_ear".to_string(), "right_ear".to_string()],
            head_positions: 1,
            fir_taps: 64,
            latency_samples: 32,
            latency_ms: 0.67,
            max_filter_gain_db: 6.0,
            max_condition_number: 10.0,
            mean_reconstruction_error: 0.1,
            worst_position_error: 0.2,
            mean_crosstalk_residual_db: -20.0,
            max_electrical_sum_gain_db: 3.0,
            driver_headroom_limited: false,
            room_eq_correction_applied: true,
            room_eq_correction_channels: vec![
                "left".to_string(),
                "right".to_string(),
                "center".to_string(),
            ],
            delivered_response: None,
            binaural_diagnostics: None,
        }),
        perceptual_policy: None,
        bootstrap_uncertainty: None,
        validation_bundle: None,
        t60_flatness_tolerance_s: None,
        ..Default::default()
    });

    let graph = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
    let downmix = graph
        .nodes
        .iter()
        .find(|node| node.plugin_type == "downmix")
        .expect("downmix global node");
    let xtc = graph
        .nodes
        .iter()
        .find(|node| node.plugin_type == "xtc")
        .expect("xtc global node");
    assert_eq!(downmix.input_channels, 6);
    assert_eq!(xtc.input_channels, 2);

    // Per-channel isolator matrices are gone in the factored emission;
    // post-XTC width is carried by the factored gain_pre/eq_pre/eq_post
    // chain at width 3.
    assert!(
        !graph.nodes.iter().any(|node| node
            .parameters
            .get("label")
            .and_then(|label| label.as_str())
            .is_some_and(|label| label.starts_with("room_eq_output_isolate_"))),
        "factored linear emission should not produce per-channel isolators"
    );
    for role in [
        "room_eq_gain_pre",
        "room_eq_eq_pre",
        "room_eq_eq_post",
        "room_eq_gain_post",
    ] {
        let node = graph
            .nodes
            .iter()
            .find(|n| n.parameters.get("label").and_then(|l| l.as_str()) == Some(role))
            .unwrap_or_else(|| panic!("missing factored node {role}"));
        assert_eq!(
            node.input_channels, 3,
            "{role} must be at post-global width 3"
        );
    }
}

/// Complete route gains remain authoritative even when redundant legacy
/// route-owned chain gains and the LFE-chain flag are present.
#[test]
fn test_physical_graph_uses_route_gain_without_chain_override() {
    // Build an output with two channels: L (main) and LFE (sub).
    // L → L HP route (main_highpass_to_self)
    // L → LFE LP route (redirected_bass_lowpass_to_sub, route.gain_db=-13)
    // LFE → LFE LP route (lfe_lowpass_to_sub, route.gain_db=-7, but the
    // LFE chain has a redundant route_owned gain of -17 dB, not an override).
    let mut output = bare_output(vec![
        (
            "L".to_string(),
            ChannelDspChain {
                plugins: vec![],
                ..bare_chain("L", None)
            },
        ),
        (
            "LFE".to_string(),
            ChannelDspChain {
                plugins: vec![PluginConfigWrapper {
                    plugin_type: "gain".to_string(),
                    parameters: serde_json::json!({
                        "label": "lfe_route_owned_gain",
                        "room_eq_stage": "route_owned",
                        "gain_db": -17.0,
                    }),
                }],
                ..bare_chain("LFE", None)
            },
        ),
    ]);
    output.metadata = Some(OptimizationMetadata {
        final_convolution_sha256: None,
        qa_seed_distribution: None,
        operation_gates: None,
        provisional_decisions: Vec::new(),
        audibility_veto: None,
        veto_adjudication: None,
        pre_score: 1.0,
        post_score: 0.5,
        algorithm: "test".to_string(),
        loss_type: None,
        iterations: 1,
        timestamp: "test".to_string(),
        effective_config: None,
        mixed_phase_per_channel: None,
        optimizer_evidence: None,
        inter_channel_deviation: None,
        epa_per_channel: None,
        epa_multichannel: None,
        epa_provenance: None,
        playback_summary: None,
        group_delay: None,
        perceptual_metrics: None,
        home_cinema_layout: None,
        multi_seat_coverage: None,
        multi_seat_correction: None,
        supporting_source: None,
        correction_acceptance: None,
        stage_outcomes: vec![],
        bass_management: Some(BassManagementReport {
            enabled: true,
            crossover_type: "LR24".to_string(),
            crossover_frequency_hz: Some(80.0),
            redirected_bass_enabled: true,
            routing_title: "Bass management".into(),
            crossover_cancellation: Vec::new(),
            lfe: Some(roomeq_model::home_cinema::LfeBassManagementReport {
                input_channel: "LFE".to_string(),
                playback_gain_db: 10.0,
                low_pass_hz: 120.0,
                gain_applied_to_chain: true,
            }),
            sub_trim_db: 0.0,
            max_sub_boost_db: 6.0,
            headroom_margin_db: -3.0,
            applied_sub_gain_db: Some(-17.0),
            gain_limited: false,
            physical_sub_outputs: vec!["LFE".to_string()],
            redirected_bass_channel_count: 1,
            main_high_pass_hz: Some(80.0),
            sub_low_pass_hz: Some(80.0),
            lfe_headroom_required_db: 10.0,
            signal_flow: Vec::new(),
            signal_flow_advisories: Vec::new(),
            routing_graph: Some(BassManagementRoutingGraph {
                physical_sub_output: "LFE".to_string(),
                physical_sub_outputs: vec!["LFE".to_string()],
                post_dsp_main_alignment_band_hz: None,
                stereo_routing: None,
                input_channels: vec!["L".to_string(), "LFE".to_string()],
                output_channels: vec!["L".to_string(), "LFE".to_string()],
                input_trim_db: Default::default(),
                routes: vec![
                    BassManagementRoute {
                        group_id: Some("lcr".to_string()),
                        source_channel: "L".to_string(),
                        source_index: 0,
                        destination: "L".to_string(),
                        destination_index: 0,
                        pre_chain_channel: Some("L".to_string()),
                        post_chain_channel: Some("L".to_string()),
                        route_kind: "main_highpass_to_self".to_string(),
                        crossover_type: "LR24".to_string(),
                        high_pass_hz: Some(80.0),
                        low_pass_hz: None,
                        gain_db: 0.0,
                        gain_linear: 1.0,
                        matrix_gain: 1.0,
                        delay_ms: 0.0,
                        polarity_inverted: false,
                    },
                    BassManagementRoute {
                        group_id: Some("lcr".to_string()),
                        source_channel: "L".to_string(),
                        source_index: 0,
                        destination: "LFE".to_string(),
                        destination_index: 1,
                        pre_chain_channel: Some("LFE".to_string()),
                        post_chain_channel: Some("LFE".to_string()),
                        route_kind: "redirected_bass_lowpass_to_sub".to_string(),
                        crossover_type: "LR24".to_string(),
                        high_pass_hz: None,
                        low_pass_hz: Some(80.0),
                        gain_db: -13.0,
                        gain_linear: 0.2238,
                        matrix_gain: 0.2238,
                        delay_ms: 0.0,
                        polarity_inverted: false,
                    },
                    BassManagementRoute {
                        group_id: Some("lfe".to_string()),
                        source_channel: "LFE".to_string(),
                        source_index: 1,
                        destination: "LFE".to_string(),
                        destination_index: 1,
                        pre_chain_channel: Some("LFE".to_string()),
                        post_chain_channel: Some("LFE".to_string()),
                        route_kind: "lfe_lowpass_to_sub".to_string(),
                        crossover_type: "LR24".to_string(),
                        high_pass_hz: None,
                        low_pass_hz: Some(80.0),
                        // Route metadata gain is -7. The chain has -17,
                        // which must not replace the complete route gain.
                        gain_db: -7.0,
                        gain_linear: 0.4467,
                        matrix_gain: 0.4467,
                        delay_ms: 0.0,
                        polarity_inverted: false,
                    },
                ],
                matrix: None,
                advisories: Vec::new(),
            }),
            optimization: None,
            groups: Vec::new(),
            sub_outputs: Vec::new(),
            headroom_simulation: None,
            advisory: "ok".to_string(),
        }),
        timing_diagnostics: None,
        ctc: None,
        perceptual_policy: None,
        bootstrap_uncertainty: None,
        validation_bundle: None,
        t60_flatness_tolerance_s: None,
        ..Default::default()
    });

    // The canonical route gain is complete. Redundant route-owned chain gain
    // must neither override nor multiply it. Repair this legacy fixture's
    // rounded linear metadata before checking the authoritative route values.
    for route in &mut output
        .metadata
        .as_mut()
        .unwrap()
        .bass_management
        .as_mut()
        .unwrap()
        .routing_graph
        .as_mut()
        .unwrap()
        .routes
    {
        route.gain_linear = 10.0_f64.powf(route.gain_db / 20.0);
    }
    let config = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
    for (label, expected_db) in [("room_eq_route_1", -13.0), ("room_eq_route_2", -7.0)] {
        let route = config
            .nodes
            .iter()
            .find(|n| n.parameters["label"] == label)
            .unwrap();
        let gain_id = config
            .edges
            .iter()
            .find(|e| e.from_node == route.id)
            .unwrap()
            .to_node;
        let gain = config.nodes.iter().find(|n| n.id == gain_id).unwrap();
        assert!(
            (gain.parameters["matrix"][0].as_f64().unwrap() - 10.0_f64.powf(expected_db / 20.0))
                .abs()
                < 1e-6,
            "{label}: {:?}",
            gain.parameters
        );
    }
}

#[test]
fn test_physical_graph_rejects_unconnected_declared_output() {
    let mut output = bare_output(vec![
        ("A".to_string(), bare_chain("A", None)),
        ("B".to_string(), bare_chain("B", None)),
    ]);
    output.metadata = Some(OptimizationMetadata {
        final_convolution_sha256: None,
        qa_seed_distribution: None,
        operation_gates: None,
        provisional_decisions: Vec::new(),
        audibility_veto: None,
        veto_adjudication: None,
        pre_score: 1.0,
        post_score: 0.5,
        algorithm: "test".to_string(),
        loss_type: None,
        iterations: 1,
        timestamp: "test".to_string(),
        effective_config: None,
        mixed_phase_per_channel: None,
        optimizer_evidence: None,
        inter_channel_deviation: None,
        epa_per_channel: None,
        epa_multichannel: None,
        epa_provenance: None,
        playback_summary: None,
        group_delay: None,
        perceptual_metrics: None,
        home_cinema_layout: None,
        multi_seat_coverage: None,
        multi_seat_correction: None,
        supporting_source: None,
        correction_acceptance: None,
        stage_outcomes: vec![],
        bass_management: Some(BassManagementReport {
            enabled: true,
            crossover_type: "LR24".to_string(),
            crossover_frequency_hz: Some(80.0),
            redirected_bass_enabled: false,
            routing_title: "Bass management".into(),
            crossover_cancellation: Vec::new(),
            lfe: Some(roomeq_model::home_cinema::LfeBassManagementReport {
                input_channel: "B".to_string(),
                playback_gain_db: 0.0,
                low_pass_hz: 120.0,
                gain_applied_to_chain: false,
            }),
            sub_trim_db: 0.0,
            max_sub_boost_db: 6.0,
            headroom_margin_db: -3.0,
            applied_sub_gain_db: Some(0.0),
            gain_limited: false,
            physical_sub_outputs: vec!["B".to_string()],
            redirected_bass_channel_count: 0,
            main_high_pass_hz: None,
            sub_low_pass_hz: None,
            lfe_headroom_required_db: 0.0,
            signal_flow: Vec::new(),
            signal_flow_advisories: Vec::new(),
            routing_graph: Some(BassManagementRoutingGraph {
                physical_sub_output: "B".to_string(),
                physical_sub_outputs: vec!["B".to_string()],
                post_dsp_main_alignment_band_hz: None,
                stereo_routing: None,
                input_channels: vec!["A".to_string(), "B".to_string()],
                output_channels: vec!["A".to_string(), "B".to_string()],
                input_trim_db: Default::default(),
                // A single route with an unknown kind: builder marks
                // is_source[A] and is_destination[B] via the tag pass
                // but doesn't populate HP/LP mode arrays. After the
                // route walk, B is destination-only → Passthrough on HP.
                routes: vec![BassManagementRoute {
                    group_id: None,
                    source_channel: "A".to_string(),
                    source_index: 0,
                    destination: "B".to_string(),
                    destination_index: 1,
                    pre_chain_channel: None,
                    post_chain_channel: None,
                    route_kind: "unknown_kind_should_be_ignored".to_string(),
                    crossover_type: "LR24".to_string(),
                    high_pass_hz: None,
                    low_pass_hz: None,
                    gain_db: 0.0,
                    gain_linear: 1.0,
                    matrix_gain: 1.0,
                    delay_ms: 0.0,
                    polarity_inverted: false,
                }],
                matrix: None,
                advisories: Vec::new(),
            }),
            optimization: None,
            groups: Vec::new(),
            sub_outputs: Vec::new(),
            headroom_simulation: None,
            advisory: "ok".to_string(),
        }),
        timing_diagnostics: None,
        ctc: None,
        perceptual_policy: None,
        bootstrap_uncertainty: None,
        validation_bundle: None,
        t60_flatness_tolerance_s: None,
        ..Default::default()
    });

    let error = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("physical output A has no incoming route")
    );
}
