use super::build::build_autoeq_dsp_output;
use super::misc::simulate_save_to_rack;
use super::types::ChannelFilters;
use sotf_audio_player::{
    PluginGraph, PluginSettings, PluginType,
    recording_types::{CtcMatrixExportStrategy, DelayProbeChannelResult, DelayProbeResults},
    room_eq_types::{DelayDetectionStatus, DspChainOutputExt, RoomEqEasyLayout},
};
use sotf_audio_player_gpui::{
    ChannelMeasurement, ChannelRecording, ChannelRecordingState, RecordingResult, RecordingState,
    RoomEqOptimizerConfig, RoomEqState, RoomEqStep,
};

#[test]
fn test_room_eq_state_defaults() {
    let state = RoomEqState::default();
    assert_eq!(state.step, RoomEqStep::LoadData);
    assert_eq!(state.optimizer_config.num_filters, 7);
    assert!(state.channel_measurements.is_empty());
    assert_eq!(state.easy_layout, RoomEqEasyLayout::Stereo20);
}

#[test]
fn report_snapshot_requires_current_inputs_and_generation() {
    let mut room = RoomEqState::default();
    room.dsp_output = Some(
        serde_json::from_value(serde_json::json!({"channels": {}})).expect("minimal RoomEQ graph"),
    );
    room.result_inputs = Some(room.input_digest());
    let snapshot = room.current_result_identity().expect("current graph");

    room.optimization_generation += 1;
    assert!(
        room.current_result_identity()
            .is_some_and(|current| current != snapshot)
    );

    room.optimizer_config.max_iter += 1;
    assert!(room.current_result_identity().is_none());

    room.result_inputs = Some(room.input_digest());
    room.dsp_output = None;
    assert!(room.current_result_identity().is_none());
}

#[test]
fn rejected_imported_recording_keeps_existing_room_configuration() {
    let imported = sotf_audio_player::recording_types::RecordingImport::from_json(
        r#"{"version":"1.1.0","speakers":{"L":{"measurements":[{"name":"Seat 1","frequencies":[100,1000],"magnitude_db":[0,0]},{"name":"Seat 2","frequencies":[100,1000],"magnitude_db":[1,1]}]}}}"#,
        None,
    ).unwrap();
    let mut recording = RecordingState {
        model: sotf_audio_player::ui_models::recording::RecordingScreenModel {
            channel_recordings: imported.recordings(),
            ..Default::default()
        },
        imported_session: Some(imported),
        ..Default::default()
    };
    let mut room = RoomEqState::default();
    room.load_from_recording(&recording).unwrap();
    room.optimizer_config.num_filters = 13;
    let layout = room.easy_layout;
    recording.channel_recordings.pop();
    assert!(room.load_from_recording(&recording).is_err());
    assert_eq!(room.optimizer_config.num_filters, 13);
    assert_eq!(room.easy_layout, layout);
    assert_eq!(room.channel_measurements.len(), 1);
    assert_eq!(room.channel_measurements[0].multi_mic_measurements.len(), 1);
}

#[test]
fn test_room_eq_to_room_config_simple() {
    let mut state = RoomEqState::default();

    // Add a dummy measurement
    state.channel_measurements.push(ChannelMeasurement {
        acquisition: None,
        driver_measurement_sets: Vec::new(),
        provenance: Vec::new(),
        channel_name: "L".to_string(),
        measurement: RecordingResult {
            sample_rate_hz: None,
            channel: 0,
            frequencies: vec![100.0, 1000.0],
            magnitude_db: vec![70.0, 75.0],
            phase_deg: Vec::new(),
            wav_path: None,
            csv_path: None,
            impulse_response: None,
            impulse_time_ms: None,
            thd_percent: None,
            harmonic_distortion_db: None,
            excess_group_delay_ms: None,
            rt60_ms: None,
            clarity_c50_db: None,
            clarity_c80_db: None,
            spectrogram_db: None,
            quality: None,
            stimulus_config: None,
            ..Default::default()
        },
        is_group: false,
        group_drivers: Vec::new(),
        multi_mic_measurements: Vec::new(),
    });

    state.init_speaker_configs();

    let config = state.to_room_config();

    assert_eq!(config.speakers.len(), 1);
    assert!(config.speakers.contains_key("L"));

    // Check optimizer config
    assert_eq!(config.optimizer.num_filters, 7);
    assert_eq!(
        config.optimizer.processing_mode,
        roomeq_model::ProcessingMode::LowLatency
    );
}

#[test]
fn test_load_from_recording_marks_ctc_fallback_as_measured() {
    fn ctc_ir_recording(speaker_idx: usize, mic_idx: usize) -> ChannelRecording {
        let mut rec = ChannelRecording::with_mic_position(
            speaker_idx,
            format!(
                "{} (Mic {})",
                if speaker_idx == 0 { "L" } else { "R" },
                mic_idx + 1
            ),
            mic_idx,
            0,
        );
        rec.state = ChannelRecordingState::Done;
        rec.result = Some(RecordingResult {
            sample_rate_hz: None,
            channel: speaker_idx,
            frequencies: vec![100.0],
            magnitude_db: vec![0.0],
            phase_deg: vec![0.0],
            wav_path: None,
            csv_path: None,
            impulse_response: Some(vec![1.0, 0.5]),
            impulse_time_ms: None,
            thd_percent: None,
            harmonic_distortion_db: None,
            excess_group_delay_ms: None,
            rt60_ms: None,
            clarity_c50_db: None,
            clarity_c80_db: None,
            spectrogram_db: None,
            quality: None,
            stimulus_config: None,
            ..Default::default()
        });
        rec
    }

    let dir = tempfile::tempdir().unwrap();
    let mut recording = RecordingState::default();
    recording.model.recording_directory = Some(dir.path().to_string_lossy().to_string());
    recording.model.ctc_reference_sweep_path = Some(
        dir.path()
            .join("ctc_reference_sweep.wav")
            .to_string_lossy()
            .to_string(),
    );
    recording.model.channel_recordings = vec![
        ctc_ir_recording(0, 0),
        ctc_ir_recording(0, 1),
        ctc_ir_recording(1, 0),
        ctc_ir_recording(1, 1),
    ];
    recording.model.recording_config.channel_mappings = vec![0, 1];
    recording.model.recording_config.ctc_matrix_strategy = CtcMatrixExportStrategy::RawSweep;

    let mut room_eq = RoomEqState::default();
    room_eq.load_from_recording(&recording).unwrap();

    let ctc = room_eq.ctc_config.as_ref().expect("ctc config");
    assert_eq!(ctc.matrix_source, "measured");
    assert!(ctc.reference_sweep.is_none());
    assert!(
        ctc.measurements
            .as_ref()
            .unwrap()
            .files
            .iter()
            .all(|file| file.ir.is_some() && file.raw_sweep.is_none())
    );
}

#[test]
fn test_load_from_recording_applies_probe_delay_results() {
    let mut recording = RecordingState::default();
    recording.model.playback_config.device_name = "Output Device".to_string();
    recording.model.recording_config.device_name = "Input Device".to_string();
    recording.model.probe_capture.sample_rate = 96_000;
    recording.model.probe_capture.input_channel = 1;
    recording.model.probe_capture.results = Some(DelayProbeResults {
        sample_rate: 96_000,
        channels: vec![
            DelayProbeChannelResult {
                channel_name: "L".to_string(),
                channel_index: 0,
                arrival_ms: 2.5,
                gain_db: -12.0,
                snr_db: 42.0,
            },
            DelayProbeChannelResult {
                channel_name: "R".to_string(),
                channel_index: 1,
                arrival_ms: 4.0,
                gain_db: -13.0,
                snr_db: 41.0,
            },
        ],
        alignment_delays_ms: vec![1.5, 0.0],
    });

    let mut room_eq = RoomEqState::default();
    room_eq.load_from_recording(&recording).unwrap();

    assert_eq!(
        room_eq.delay_detection.status,
        DelayDetectionStatus::Complete
    );
    assert_eq!(room_eq.delay_detection.sample_rate, 96_000);
    assert_eq!(room_eq.delay_detection.input_channel, 1);
    assert_eq!(
        room_eq.delay_detection.output_device_name.as_deref(),
        Some("Output Device")
    );
    assert_eq!(
        room_eq.delay_detection.input_device_name.as_deref(),
        Some("Input Device")
    );
    let arrivals = room_eq
        .delay_detection
        .probe_arrival_map()
        .expect("probe arrivals");
    assert_eq!(arrivals.get("L").copied(), Some(2.5));
    assert_eq!(arrivals.get("R").copied(), Some(4.0));
}

#[test]
fn test_room_eq_to_room_config_advanced() {
    let mut state = RoomEqState::default();

    // Set advanced parameters
    state.optimizer_config.target_response.enabled = true;
    state.optimizer_config.target_response.shape = "harman".to_string();
    state.optimizer_config.target_response.slope_db_per_octave = -1.0;

    state.optimizer_config.excursion_protection.enabled = true;
    state.optimizer_config.excursion_protection.manual_f3_hz = 45.0;

    state.optimizer_config.schroeder_split.enabled = true;
    state.optimizer_config.schroeder_split.schroeder_freq = 250.0;

    state.optimizer_config.phase_alignment.enabled = true;
    state.optimizer_config.phase_alignment.max_delay_ms = 20.0;

    state.optimizer_config.multi_seat.enabled = true;
    state.optimizer_config.multi_seat.strategy = "primary".to_string();

    // Add measurement
    state.channel_measurements.push(ChannelMeasurement {
        acquisition: None,
        driver_measurement_sets: Vec::new(),
        provenance: Vec::new(),
        channel_name: "L".to_string(),
        measurement: RecordingResult {
            sample_rate_hz: None,
            channel: 0,
            frequencies: vec![100.0],
            magnitude_db: vec![70.0],
            phase_deg: Vec::new(),
            wav_path: None,
            csv_path: None,
            impulse_response: None,
            impulse_time_ms: None,
            thd_percent: None,
            harmonic_distortion_db: None,
            excess_group_delay_ms: None,
            rt60_ms: None,
            clarity_c50_db: None,
            clarity_c80_db: None,
            spectrogram_db: None,
            quality: None,
            stimulus_config: None,
            ..Default::default()
        },
        is_group: false,
        group_drivers: Vec::new(),
        multi_mic_measurements: Vec::new(),
    });
    state.init_speaker_configs();

    let config = state.to_room_config();

    // Verify advanced sections are present
    assert!(config.optimizer.target_response.is_some());
    let tilt = config.optimizer.target_response.as_ref().unwrap();
    assert_eq!(tilt.slope_db_per_octave, -1.0);

    assert!(config.optimizer.excursion_protection.is_some());
    let excursion = config.optimizer.excursion_protection.as_ref().unwrap();
    assert_eq!(excursion.manual_f3_hz, Some(45.0));

    assert!(config.optimizer.schroeder_split.is_some());
    let schroeder = config.optimizer.schroeder_split.as_ref().unwrap();
    assert_eq!(schroeder.schroeder_freq, 250.0);

    assert!(config.optimizer.phase_alignment.is_some());
    let phase = config.optimizer.phase_alignment.as_ref().unwrap();
    assert_eq!(phase.max_delay_ms, 20.0);

    assert!(config.optimizer.multi_seat.is_some());
    let multi_seat = config.optimizer.multi_seat.as_ref().unwrap();
    assert_eq!(
        multi_seat.strategy,
        roomeq_model::MultiSeatStrategy::PrimaryWithConstraints
    );
}

#[test]
fn test_room_eq_to_room_config_modal_basis_multiseat() {
    let mut state = RoomEqState::default();
    state.optimizer_config.multi_seat.enabled = true;
    state.optimizer_config.multi_seat.strategy = "modal_basis".to_string();

    let config = state.to_room_config();
    let multi_seat = config
        .optimizer
        .multi_seat
        .as_ref()
        .expect("multi-seat config should be present");

    assert_eq!(
        multi_seat.strategy,
        roomeq_model::MultiSeatStrategy::ModalBasis
    );
}

#[test]
fn test_room_eq_validation() {
    let mut state = RoomEqState::default();

    // Invalid config: min_freq > max_freq
    state.optimizer_config.min_freq = 1000.0;
    state.optimizer_config.max_freq = 500.0;

    // Add measurement to make it a valid RoomConfig otherwise
    state.channel_measurements.push(ChannelMeasurement {
        acquisition: None,
        driver_measurement_sets: Vec::new(),
        provenance: Vec::new(),
        channel_name: "L".to_string(),
        measurement: RecordingResult {
            sample_rate_hz: None,
            channel: 0,
            frequencies: vec![100.0],
            magnitude_db: vec![70.0],
            phase_deg: Vec::new(),
            wav_path: None,
            csv_path: None,
            impulse_response: None,
            impulse_time_ms: None,
            thd_percent: None,
            harmonic_distortion_db: None,
            excess_group_delay_ms: None,
            rt60_ms: None,
            clarity_c50_db: None,
            clarity_c80_db: None,
            spectrogram_db: None,
            quality: None,
            stimulus_config: None,
            ..Default::default()
        },
        is_group: false,
        group_drivers: Vec::new(),
        multi_mic_measurements: Vec::new(),
    });
    state.init_speaker_configs();

    let validation = state.validate();
    assert!(!validation.is_valid);
    assert!(validation.errors.iter().any(|e| e.contains("min_freq")));
}

#[test]
fn test_calculate_normalization_offset() {
    let frequencies = vec![100.0, 1000.0, 1500.0, 2000.0, 5000.0];
    let spl = vec![70.0, 80.0, 82.0, 84.0, 75.0];

    // Mean of 80, 82, 84 is 82.0
    let offset = RoomEqState::calculate_normalization_offset(&frequencies, &spl);
    assert!((offset - 82.0).abs() < 0.001);
}

#[test]
fn test_calculate_normalization_offset_fallback() {
    let frequencies = vec![100.0, 200.0];
    let spl = vec![70.0, 72.0];

    // No points in 1k-2k range, should use overall mean (71.0)
    let offset = RoomEqState::calculate_normalization_offset(&frequencies, &spl);
    assert!((offset - 71.0).abs() < 0.001);
}

#[test]
fn test_normalization_alignment() {
    let frequencies = vec![100.0, 1000.0, 1500.0, 2000.0, 5000.0];
    let spl = vec![70.0, 80.0, 82.0, 84.0, 75.0];

    let offset = RoomEqState::calculate_normalization_offset(&frequencies, &spl);
    let pts: Vec<(f64, f64)> = frequencies
        .iter()
        .zip(spl.iter())
        .map(|(&f, &db)| (f, db))
        .collect();
    let normalized = RoomEqState::normalize_points(&pts, offset);

    // Check normalized values in 1k-2k range
    let n_1000 = normalized[1].1;
    let n_1500 = normalized[2].1;
    let n_2000 = normalized[3].1;

    let mean_normalized = (n_1000 + n_1500 + n_2000) / 3.0;
    assert!(mean_normalized.abs() < 0.001);
}

#[test]
fn test_bo_options_roundtrip_to_backend() {
    let mut config = RoomEqOptimizerConfig {
        algorithm: "autoeq:bo".to_string(),
        bo_initial_samples: 32,
        bo_batch_size: 4,
        bo_posterior_std_threshold: 0.015,
        bo_acquisition: "thompson".to_string(),
        bo_ehvi: true,
        ..Default::default()
    };

    let backend = config.to_optimizer_config();
    assert_eq!(backend.algorithm, "autoeq:bo");
    assert_eq!(backend.bo_initial_samples, Some(32));
    assert_eq!(backend.bo_batch_size, Some(4));
    assert_eq!(backend.bo_posterior_std_threshold, Some(0.015));
    assert_eq!(backend.bo_acquisition.as_deref(), Some("thompson"));
    assert_eq!(backend.bo_ehvi, Some(true));

    config = RoomEqOptimizerConfig::default();
    config.import_from_backend(&backend);
    assert_eq!(config.algorithm, "autoeq:bo");
    assert_eq!(config.bo_initial_samples, 32);
    assert_eq!(config.bo_batch_size, 4);
    assert_eq!(config.bo_posterior_std_threshold, 0.015);
    assert_eq!(config.bo_acquisition, "thompson");
    assert!(config.bo_ehvi);
}

/// Verify that alphabetical sort would produce WRONG ordering for 5.1+
/// (this is the bug we fixed — alphabetical sort doesn't match audio channel indices).
#[test]
fn test_alphabetical_sort_is_wrong_for_surround() {
    let labels_5_1 = ["FL", "FR", "C", "LFE", "SL", "SR"];
    let mut sorted = labels_5_1.to_vec();
    sorted.sort();
    // Alphabetical: C, FL, FR, LFE, SL, SR — wrong order for audio channels!
    assert_ne!(
        sorted, labels_5_1,
        "Alphabetical sort must differ from audio channel order for 5.1"
    );
}

#[test]
fn test_save_to_rack_stereo() {
    let dsp = build_autoeq_dsp_output(&[
        ("L", vec![(100.0, 1.5, -3.0)]),
        ("R", vec![(200.0, 2.0, -5.0)]),
    ]);
    assert!(dsp.is_rack_compatible());

    let mut graph = PluginGraph::with_default_rack();
    assert!(graph.find_plugin_index(&PluginType::EQ).is_none());

    let (total, per_ch) = simulate_save_to_rack(&["L", "R"], &dsp, &mut graph);
    assert_eq!(total, 2);
    assert_eq!(per_ch.len(), 2);
    assert_eq!(per_ch[0][0].frequency, 100.0);
    assert_eq!(per_ch[0][0].gain_db, -3.0);
    assert_eq!(per_ch[1][0].frequency, 200.0);
    assert_eq!(per_ch[1][0].gain_db, -5.0);

    // EQ plugin should now exist in graph
    let eq_idx = graph.find_plugin_index(&PluginType::EQ).unwrap();
    let eq = graph.get_plugin(eq_idx).unwrap();
    if let PluginSettings::EQ {
        channels,
        per_channel_mode,
        channel_filters,
        ..
    } = &eq.settings
    {
        assert_eq!(*channels, 2);
        assert!(*per_channel_mode);
        let cf = channel_filters.as_ref().unwrap();
        assert_eq!(cf[0][0].frequency, 100.0);
        assert_eq!(cf[1][0].frequency, 200.0);
    } else {
        panic!("Expected EQ settings");
    }
}

#[test]
fn test_save_to_rack_update_existing_eq() {
    let mut graph = PluginGraph::with_default_rack();
    // Pre-add an EQ with default flat settings
    graph.add_user_plugin(&PluginType::EQ).unwrap();
    let eq_idx_before = graph.find_plugin_index(&PluginType::EQ).unwrap();
    let plugin_count_before = graph.len();

    // Apply room EQ
    let dsp = build_autoeq_dsp_output(&[
        ("L", vec![(80.0, 0.7, 2.0)]),
        ("R", vec![(160.0, 1.2, -4.0)]),
    ]);
    let (total, _) = simulate_save_to_rack(&["L", "R"], &dsp, &mut graph);
    assert_eq!(total, 2);

    // Should NOT have added a new plugin
    assert_eq!(graph.len(), plugin_count_before);
    // Position should be unchanged
    assert_eq!(
        graph.find_plugin_index(&PluginType::EQ).unwrap(),
        eq_idx_before
    );

    // Settings should be updated
    let eq = graph.get_plugin(eq_idx_before).unwrap();
    if let PluginSettings::EQ {
        per_channel_mode,
        channel_filters,
        ..
    } = &eq.settings
    {
        assert!(*per_channel_mode);
        let cf = channel_filters.as_ref().unwrap();
        assert_eq!(cf[0][0].frequency, 80.0);
        assert_eq!(cf[1][0].frequency, 160.0);
    } else {
        panic!("Expected EQ settings");
    }
}

#[test]
fn test_save_to_rack_5_1_surround() {
    let labels = ["FL", "FR", "C", "LFE", "SL", "SR"];
    let channels: Vec<ChannelFilters<'_>> = labels
        .iter()
        .enumerate()
        .map(|(i, &name)| (name, vec![((i + 1) as f64 * 100.0, 1.0, -3.0)]))
        .collect();
    let dsp = build_autoeq_dsp_output(&channels);

    let mut graph = PluginGraph::with_default_rack();
    let (total, per_ch) = simulate_save_to_rack(&labels, &dsp, &mut graph);

    assert_eq!(total, 6);
    assert_eq!(per_ch.len(), 6);
    for (i, ch_filters) in per_ch.iter().enumerate() {
        let expected_freq = (i + 1) as f64 * 100.0;
        assert_eq!(
            ch_filters[0].frequency, expected_freq,
            "Channel {} ({}) should have freq {}",
            i, labels[i], expected_freq
        );
    }

    let eq = graph
        .get_plugin(graph.find_plugin_index(&PluginType::EQ).unwrap())
        .unwrap();
    if let PluginSettings::EQ { channels, .. } = &eq.settings {
        assert_eq!(*channels, 6);
    } else {
        panic!("Expected EQ settings");
    }
}

#[test]
fn test_save_to_rack_missing_channel() {
    // DSP output has only L, but we ask for L, R, C
    let dsp = build_autoeq_dsp_output(&[("L", vec![(100.0, 1.5, -3.0)])]);

    let mut graph = PluginGraph::with_default_rack();
    let (total, per_ch) = simulate_save_to_rack(&["L", "R", "C"], &dsp, &mut graph);

    assert_eq!(total, 1);
    assert_eq!(per_ch.len(), 3);
    assert_eq!(per_ch[0].len(), 1); // L has filter
    assert_eq!(per_ch[1].len(), 0); // R missing -> empty
    assert_eq!(per_ch[2].len(), 0); // C missing -> empty
}
