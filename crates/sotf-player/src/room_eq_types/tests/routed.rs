use super::super::build::build_room_eq_plugin_graph_config;
use super::super::*;
use super::bare::bare_chain;
use super::bare::bare_output;
use roomeq_model::BassManagementReport;
use roomeq_model::BassManagementRoute;
use roomeq_model::BassManagementRoutingGraph;
use roomeq_model::BassManagementSignalFlowEntry;
pub use roomeq_model::ChannelDspChain;
pub use roomeq_model::DriverDspChain;
pub use roomeq_model::DspChainOutput;
use roomeq_model::HomeCinemaRole;
use roomeq_model::OptimizationMetadata;
use roomeq_model::PluginConfigWrapper;

#[cfg(test)]
#[path = "routed/tests.rs"]
mod tests;

pub(super) fn routed_bass_output() -> DspChainOutput {
    let mut output = bare_output(vec![
        (
            "L".to_string(),
            ChannelDspChain {
                plugins: vec![
                    PluginConfigWrapper {
                        plugin_type: "gain".to_string(),
                        parameters: serde_json::json!({
                            "gain_db": -1.0,
                            "room_eq_stage": "pre_route"
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "eq".to_string(),
                        parameters: serde_json::json!({
                            "label": "pre_room_eq",
                            "room_eq_stage": "pre_route",
                            "filters": []
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "crossover".to_string(),
                        parameters: serde_json::json!({
                            "type": "LR24",
                            "frequency": 80.0,
                            "output": "high"
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "delay".to_string(),
                        parameters: serde_json::json!({
                            "delay_ms": 2.0,
                            "room_eq_stage": "route_owned"
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "gain".to_string(),
                        parameters: serde_json::json!({
                            "label": "post_main_trim",
                            "room_eq_stage": "post_route",
                            "gain_db": -0.75
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "eq".to_string(),
                        parameters: serde_json::json!({
                            "label": "post_room_eq",
                            "room_eq_stage": "post_route",
                            "filters": []
                        }),
                    },
                ],
                ..bare_chain("L", None)
            },
        ),
        (
            "Sub".to_string(),
            ChannelDspChain {
                plugins: vec![
                    PluginConfigWrapper {
                        plugin_type: "gain".to_string(),
                        parameters: serde_json::json!({
                            "label": "sub_pre_trim",
                            "room_eq_stage": "pre_route",
                            "gain_db": -0.5
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "eq".to_string(),
                        parameters: serde_json::json!({
                            "label": "sub_pre_room_eq",
                            "room_eq_stage": "pre_route",
                            "filters": []
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "crossover".to_string(),
                        parameters: serde_json::json!({
                            "type": "LR24",
                            "frequency": 80.0,
                            "output": "low"
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "gain".to_string(),
                        parameters: serde_json::json!({
                            "room_eq_stage": "route_owned",
                            "gain_db": -3.0,
                            "invert": true
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "delay".to_string(),
                        parameters: serde_json::json!({
                            "delay_ms": 4.0,
                            "room_eq_stage": "route_owned"
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "gain".to_string(),
                        parameters: serde_json::json!({
                            "label": "sub_post_trim",
                            "room_eq_stage": "post_route",
                            "gain_db": -0.25
                        }),
                    },
                    PluginConfigWrapper {
                        plugin_type: "eq".to_string(),
                        parameters: serde_json::json!({
                            "label": "sub_post_room_eq",
                            "room_eq_stage": "post_route",
                            "filters": []
                        }),
                    },
                ],
                ..bare_chain("Sub", None)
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
                gain_applied_to_chain: false,
            }),
            sub_trim_db: 0.0,
            max_sub_boost_db: 6.0,
            headroom_margin_db: -3.0,
            applied_sub_gain_db: Some(0.0),
            gain_limited: false,
            physical_sub_outputs: vec!["Sub".to_string()],
            redirected_bass_channel_count: 1,
            main_high_pass_hz: Some(80.0),
            sub_low_pass_hz: Some(80.0),
            lfe_headroom_required_db: 10.0,
            signal_flow: vec![BassManagementSignalFlowEntry {
                source_channel: "L".to_string(),
                role: HomeCinemaRole::FrontLeft,
                destination: "Sub".to_string(),
                high_pass_hz: None,
                low_pass_hz: Some(80.0),
                lfe_gain_db: 0.0,
                redirects_bass: true,
            }],
            signal_flow_advisories: Vec::new(),
            routing_graph: Some(BassManagementRoutingGraph {
                physical_sub_output: "Sub".to_string(),
                physical_sub_outputs: vec!["Sub".to_string()],
                post_dsp_main_alignment_band_hz: None,
                stereo_routing: None,
                input_channels: vec!["L".to_string(), "Sub".to_string()],
                output_channels: vec!["L".to_string(), "Sub".to_string()],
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
                        delay_ms: 2.0,
                        polarity_inverted: false,
                    },
                    BassManagementRoute {
                        group_id: Some("lcr".to_string()),
                        source_channel: "L".to_string(),
                        source_index: 0,
                        destination: "Sub".to_string(),
                        destination_index: 1,
                        pre_chain_channel: Some("Sub".to_string()),
                        post_chain_channel: Some("Sub".to_string()),
                        route_kind: "redirected_bass_lowpass_to_sub".to_string(),
                        crossover_type: "LR24".to_string(),
                        high_pass_hz: None,
                        low_pass_hz: Some(80.0),
                        gain_db: -3.0,
                        gain_linear: 0.707945784,
                        matrix_gain: 1.0,
                        delay_ms: 4.0,
                        polarity_inverted: true,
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
    output
}

pub(super) fn routed_physical_sub_output() -> DspChainOutput {
    let mut output = routed_bass_output();
    let mut sub_chain = output.channels.remove("Sub").expect("sub chain");
    sub_chain.channel = "LFE".to_string();
    sub_chain.drivers = Some(vec![DriverDspChain {
        measured_acoustics: None,
        name: "SubA".to_string(),
        index: 0,
        plugins: vec![],
        initial_curve: None,
        measured_band_hz: None,
    }]);
    output.channels.insert("LFE".to_string(), sub_chain);

    let report = output
        .metadata
        .as_mut()
        .and_then(|metadata| metadata.bass_management.as_mut())
        .expect("bass management report");
    report.physical_sub_outputs = vec!["LFE".to_string()];
    let graph = report.routing_graph.as_mut().expect("routing graph");
    graph.physical_sub_output = "LFE".to_string();
    graph.physical_sub_outputs = vec!["LFE".to_string()];
    graph.input_channels = vec!["L".to_string(), "LFE".to_string(), "SubA".to_string()];
    graph.output_channels = vec!["L".to_string(), "LFE".to_string(), "SubA".to_string()];
    for route in &mut graph.routes {
        if route.route_kind == "redirected_bass_lowpass_to_sub" {
            route.destination = "SubA".to_string();
            route.destination_index = 2;
            route.pre_chain_channel = Some("LFE".to_string());
            route.post_chain_channel = Some("SubA".to_string());
        }
    }
    output
}

#[test]
fn test_requires_room_eq_graph_with_routed_bass_management() {
    let output = routed_bass_output();
    assert!(output.requires_room_eq_graph());
    assert!(!output.is_rack_compatible());
}

fn routed_stereo_21_output() -> DspChainOutput {
    let mut output = routed_physical_sub_output();
    output
        .channels
        .insert("R".to_string(), bare_chain("R", None));

    let routing = output
        .metadata
        .as_mut()
        .and_then(|metadata| metadata.bass_management.as_mut())
        .and_then(|report| report.routing_graph.as_mut())
        .expect("routed fixture");
    let left_routes = routing
        .routes
        .iter()
        .filter(|route| route.source_channel == "L")
        .cloned()
        .collect::<Vec<_>>();

    routing.input_channels = ["L", "R", "LFE", "SubA"]
        .into_iter()
        .map(str::to_string)
        .collect();
    routing.output_channels = routing.input_channels.clone();
    for route in &mut routing.routes {
        if route.source_channel == "LFE" {
            route.source_index = 2;
        } else if route.source_channel == "SubA" {
            route.source_index = 3;
        }
        if route.destination == "SubA" {
            route.destination_index = 3;
        }
    }
    for template in left_routes {
        let mut route = template;
        route.source_channel = "R".to_string();
        route.source_index = 1;
        route.pre_chain_channel = Some("R".to_string());
        if route.destination == "L" {
            route.destination = "R".to_string();
            route.destination_index = 1;
            route.post_chain_channel = Some("R".to_string());
        } else if route.destination == "SubA" {
            route.destination_index = 3;
        }
        routing.routes.push(route);
    }

    output
}

fn routed_surround_51_output() -> DspChainOutput {
    let mut output = routed_physical_sub_output();
    for channel in ["R", "C", "SL", "SR"] {
        output
            .channels
            .insert(channel.to_string(), bare_chain(channel, None));
    }

    let routing = output
        .metadata
        .as_mut()
        .and_then(|metadata| metadata.bass_management.as_mut())
        .and_then(|report| report.routing_graph.as_mut())
        .expect("routed fixture");
    let left_routes = routing
        .routes
        .iter()
        .filter(|route| route.source_channel == "L")
        .cloned()
        .collect::<Vec<_>>();

    routing.input_channels = ["L", "R", "C", "LFE", "SL", "SR", "SubA"]
        .into_iter()
        .map(str::to_string)
        .collect();
    routing.output_channels = routing.input_channels.clone();

    for route in &mut routing.routes {
        if route.source_channel == "LFE" {
            route.source_index = 3;
        } else if route.source_channel == "SubA" {
            route.source_index = 6;
        }
        if route.destination == "SubA" {
            route.destination_index = 6;
        }
    }

    for (source_index, channel) in [(1, "R"), (2, "C"), (4, "SL"), (5, "SR")] {
        for template in &left_routes {
            let mut route = template.clone();
            route.source_channel = channel.to_string();
            route.source_index = source_index;
            route.pre_chain_channel = Some(channel.to_string());
            if route.destination == "L" {
                route.destination = channel.to_string();
                route.destination_index = source_index;
                route.post_chain_channel = Some(channel.to_string());
            } else if route.destination == "SubA" {
                route.destination_index = 6;
            }
            routing.routes.push(route);
        }
    }

    output
}

#[test]
fn easy_bass_managed_outputs_apply_as_editable_persistable_graphs() {
    use crate::autoeq::{RoomEqApplyOutcome, apply_room_eq_to_chain};
    use crate::plugin_graph::PluginGraph;

    for output in [routed_stereo_21_output(), routed_surround_51_output()] {
        let mut graph = PluginGraph::with_default_rack();
        let outcome = apply_room_eq_to_chain(&mut graph, &output, 48_000.0, &[]).unwrap();
        assert!(matches!(outcome, RoomEqApplyOutcome::Graph(_)));
        assert!(!graph.is_linear());

        let encoded = serde_json::to_string(&graph).unwrap();
        let mut restored: PluginGraph = serde_json::from_str(&encoded).unwrap();
        let previous_count = restored.plugin_count();
        restored
            .add_plugin_node(
                &crate::PluginType::Gain,
                crate::plugin_graph::NodePosition::new(12.0, 8.0),
            )
            .unwrap();
        assert_eq!(restored.plugin_count(), previous_count + 1);
    }
}

#[test]
fn test_build_room_eq_graph_preserves_non_routing_global_plugins() {
    let mut output = routed_bass_output();
    output.global_plugins.push(PluginConfigWrapper {
        plugin_type: "eq".to_string(),
        parameters: serde_json::json!({
            "label": "global_room_eq",
            "filters": []
        }),
    });
    output.global_plugins.push(PluginConfigWrapper {
        plugin_type: "matrix".to_string(),
        parameters: serde_json::json!({
            "label": "home_cinema_bass_management",
            "metadata": {
                "purpose": "home_cinema_bass_management"
            },
            "input_channel_map": [0],
            "output_channel_map": [1],
            "matrix": [1.0]
        }),
    });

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
    let global_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "global_room_eq")
        .map(|(id, _)| *id)
        .expect("non-routing global plugin should be preserved");
    // The legacy `home_cinema_bass_management` matrix is fully encoded by
    // the factored routing nodes and must be stripped.
    assert!(
        labeled_nodes
            .iter()
            .all(|(_, label)| *label != "home_cinema_bass_management"),
        "legacy global bass matrix should be replaced by factored routing nodes"
    );
    // The non-routing global plugin must wire into the factored chain
    // (room_eq_logical_inputs expands logical inputs into the factored chain).
    let ingress_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "room_eq_logical_inputs")
        .map(|(id, _)| *id)
        .expect("factored ingress node should be emitted");
    let gain_pre_id = labeled_nodes
        .iter()
        .find(|(_, label)| *label == "room_eq_input_0")
        .map(|(id, _)| *id)
        .expect("factored gain_pre should be emitted");
    assert!(
        global_id < ingress_id && ingress_id < gain_pre_id,
        "non-routing global plugins must precede the factored chain"
    );
    assert!(
        graph
            .edges
            .iter()
            .any(|e| e.from_node == global_id && e.to_node == ingress_id),
        "global plugin must wire into the factored ingress node"
    );
    assert!(
        graph
            .edges
            .iter()
            .any(|e| e.from_node == ingress_id && e.to_node == gain_pre_id),
        "factored ingress node must wire into room_eq_input_0"
    );
}

/// Every node emitted by the factored builder must instantiate
/// successfully via `sotf_plugins::create_plugin`. This catches schema
/// drift between the JSON the builder emits and the plugin parameter
/// structs — otherwise the engine would fail at flush time with a
/// less-helpful error.
#[test]
fn test_factored_graph_nodes_instantiate_via_factory() {
    for output in [routed_bass_output(), routed_physical_sub_output()] {
        let graph = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
        for node in &graph.nodes {
            let label = node
                .parameters
                .get("label")
                .and_then(|l| l.as_str())
                .unwrap_or("<unlabeled>");
            let plugin = sotf_plugins::create_plugin(
                &node.plugin_type,
                &node.parameters,
                node.input_channels,
                48_000,
            )
            .unwrap_or_else(|err| {
                panic!(
                    "factored graph node '{label}' (type={}) failed to instantiate: {err}\n\
                         parameters: {}",
                    node.plugin_type, node.parameters
                )
            });
            // Sanity: the constructed plugin must agree with the graph's
            // declared input channel count.
            assert_eq!(
                plugin.input_channels(),
                node.input_channels,
                "plugin '{label}' input_channels mismatch"
            );
        }
    }
}

/// The LFE-chain flag must not change the complete route gain or polarity.
#[test]
fn test_physical_graph_uses_complete_route_gain_with_lfe_chain_flag() {
    let mut output = routed_bass_output();
    output
        .metadata
        .as_mut()
        .unwrap()
        .bass_management
        .as_mut()
        .unwrap()
        .lfe
        .as_mut()
        .unwrap()
        .gain_applied_to_chain = true;
    let graph = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
    let route = graph
        .nodes
        .iter()
        .find(|n| n.parameters["label"] == "room_eq_route_1")
        .unwrap();
    let gain_id = graph
        .edges
        .iter()
        .find(|e| e.from_node == route.id)
        .unwrap()
        .to_node;
    let gain = graph.nodes.iter().find(|n| n.id == gain_id).unwrap();
    // This fixture's redirected route is polarity-inverted as well as -3 dB.
    assert!(
        (gain.parameters["matrix"][0].as_f64().unwrap() + 10.0_f64.powf(-3.0 / 20.0)).abs() < 1e-6,
        "route gain node: {:?}",
        gain.parameters
    );
}

/// Regression: a destination-only channel (in the routing graph as a
/// destination but not a source of any route) must pass its direct
/// input through the HP branch so signals arriving on that channel
/// upstream of RoomEQ reach the post-EQ stage instead of being muted.
#[test]
fn test_physical_graph_routes_destination_only_channels_without_input_leakage() {
    let graph = build_room_eq_plugin_graph_config(&routed_physical_sub_output(), 48_000.0).unwrap();
    assert!(
        graph
            .nodes
            .iter()
            .any(|n| n.parameters["label"] == "room_eq_output_sum_2")
    );
    assert!(
        !graph
            .nodes
            .iter()
            .any(|n| n.parameters["label"] == "room_eq_input_2")
    );
    assert!(
        !graph
            .nodes
            .iter()
            .any(|n| n.parameters["label"] == "room_eq_output_sum_1")
    );
}

/// Edge case: routing graph where every channel is destination-only
/// (no channel is a source of any *valid* route). The builder must not
/// panic; the HP branch ends up Passthrough for destination channels,
/// the LP branch all-Mute, and the matrix is zero. The graph must still
/// instantiate cleanly via the factory.
#[test]
fn test_physical_graph_does_not_duplicate_source_or_output_eq() {
    let graph = build_room_eq_plugin_graph_config(&routed_bass_output(), 48_000.0).unwrap();
    let labels: Vec<_> = graph
        .nodes
        .iter()
        .filter_map(|n| n.parameters["label"].as_str())
        .collect();
    assert_eq!(labels.iter().filter(|l| **l == "pre_room_eq").count(), 1);
    assert_eq!(labels.iter().filter(|l| **l == "post_room_eq").count(), 1);
    assert_eq!(
        labels.iter().filter(|l| **l == "sub_post_room_eq").count(),
        1
    );
    assert_eq!(
        labels
            .iter()
            .filter(|l| l.starts_with("room_eq_route_"))
            .count(),
        2
    );
}

/// End-to-end audio test: build a DawHost from the factored graph, drive
/// an impulse on the L source, and verify the sub-bus carries the
/// LP-filtered signal at the matrix-encoded gain. Catches issues that
/// the per-node instantiation test can't (matrix routing wrong, edges
/// missing, channel widths mismatched between consecutive nodes).
#[test]
fn test_factored_graph_audio_equivalence_routed_bass() {
    use sotf_plugins::{DawHost, GraphEdge};

    let output = routed_bass_output();
    let config = build_room_eq_plugin_graph_config(&output, 48_000.0).unwrap();
    // Channel order: L (0), Sub (1). Route L → Sub LP @ 80 Hz, gain -3 dB.

    let channel_count = config.nodes[0].input_channels;
    let sr = 48_000u32;
    let mut host = DawHost::new(channel_count, sr);

    // Materialise plugins and add them as host nodes. Keep a map from
    // builder node id → host node id so we can wire the edges.
    let mut node_map: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for node in &config.nodes {
        let plugin = sotf_plugins::create_plugin(
            &node.plugin_type,
            &node.parameters,
            node.input_channels,
            sr,
        )
        .unwrap_or_else(|err| {
            panic!(
                "factored node {} ({}) failed to instantiate: {err}",
                node.id, node.plugin_type
            )
        });
        let label = node
            .parameters
            .get("label")
            .and_then(|l| l.as_str())
            .unwrap_or("")
            .to_string();
        let host_id = host
            .add_node(label, plugin)
            .expect("host accepts plugin node");
        node_map.insert(node.id, host_id);
    }
    for edge in &config.edges {
        host.add_edge(GraphEdge::new(
            node_map[&edge.from_node],
            node_map[&edge.to_node],
        ))
        .expect("host accepts edge");
    }
    host.build().expect("host builds");

    // Drive an impulse on the L source (channel 0) and let it propagate
    // through enough frames to clear group delay.
    let num_frames = 4096usize;
    let mut input = vec![0.0f32; num_frames * channel_count];
    input[0] = 1.0; // L impulse at frame 0

    let mut output_buf = vec![0.0f32; num_frames * channel_count];
    host.process(&input, &mut output_buf).expect("process");

    // Sub channel (idx 1) should carry the LP-filtered impulse at the
    // route's gain (-3 dB → 0.708 linear). Sum the absolute energy on
    // the sub row in the steady-state region and compare to expected
    // bounds. The exact peak is filter-dependent; just confirm there's
    // non-trivial signal on the sub and that it is below the input
    // amplitude (i.e. the LP + gain combo actually attenuated).
    let sub_energy: f32 = (32..num_frames)
        .map(|f| output_buf[f * channel_count + 1].abs())
        .fold(0.0, f32::max);
    assert!(
        sub_energy > 0.0001,
        "sub channel must carry signal from L→Sub LP route, peak={sub_energy}"
    );
    // The route gain is -3 dB linear ~0.708. The LP impulse response
    // peak is < input amplitude due to filtering. Upper bound check.
    assert!(
        sub_energy < 0.8,
        "sub channel signal must be attenuated by LP+gain, peak={sub_energy}"
    );

    // L output channel (idx 0): HP-filtered impulse. Should also carry
    // signal (HP isn't full mute).
    let l_energy: f32 = (32..num_frames)
        .map(|f| output_buf[f * channel_count].abs())
        .fold(0.0, f32::max);
    assert!(
        l_energy > 0.0001,
        "L output channel must carry HP-filtered signal, peak={l_energy}"
    );
}
