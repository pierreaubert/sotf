use sotf_audio_player_gpui::{
    ChannelMeasurement, RecordingResult, RoomEqOptimizerConfig, RoomEqState,
};
use std::collections::HashMap;
use std::path::PathBuf;

#[test]
fn test_room_eq_to_room_config_preserves_raw_sweep_ctc_config() {
    let mut state = RoomEqState::default();
    state.model.channel_measurements = vec![
        make_dummy_measurement("L"),
        make_dummy_measurement("R"),
        make_dummy_measurement("LFE [mic 1]"),
    ];
    state.model.ctc_config = Some(roomeq_model::CtcConfig {
        enabled: true,
        matrix_source: "raw_sweep".to_string(),
        reference_sweep: Some(PathBuf::from("ctc_reference_sweep.wav")),
        measurements: Some(roomeq_model::CtcMeasurementConfig {
            speakers: vec!["L".to_string(), "R".to_string(), "LFE [mic 1]".to_string()],
            mics: vec!["left_ear".to_string(), "right_ear".to_string()],
            head_positions: Vec::new(),
            files: Vec::new(),
        }),
        ..Default::default()
    });
    state.init_speaker_configs();

    let config = state.to_room_config();
    let ctc = config.ctc.expect("ctc config");
    assert!(!ctc.enabled, "app-gpui must not enable CTC yet");
    assert_eq!(ctc.matrix_source, "raw_sweep");
    assert_eq!(
        ctc.reference_sweep,
        Some(PathBuf::from("ctc_reference_sweep.wav"))
    );
    let system = config
        .system
        .expect("LFE requires system config for bass management");
    assert_eq!(system.speakers.get("L").map(String::as_str), Some("L"));
    assert_eq!(system.speakers.get("R").map(String::as_str), Some("R"));
    assert_eq!(
        system.speakers.get("LFE [mic 1]").map(String::as_str),
        Some("LFE [mic 1]")
    );
    let subwoofers = system
        .subwoofers
        .expect("CTC home-cinema config with LFE must include subwoofer config");
    assert_eq!(subwoofers.crossover.as_deref(), Some("bass_management"));
    let crossover = config
        .crossovers
        .as_ref()
        .and_then(|crossovers| crossovers.get("bass_management"))
        .expect("bass-management crossover config");
    assert_eq!(crossover.crossover_type, "LR24");
    assert_eq!(crossover.frequency, Some(80.0));
}

#[test]
fn test_room_eq_to_room_config_disables_imported_ctc_config() {
    let mut state = RoomEqState::default();
    state.model.channel_measurements =
        vec![make_dummy_measurement("L"), make_dummy_measurement("R")];
    state.model.ctc_config = Some(roomeq_model::CtcConfig {
        enabled: true,
        matrix_source: "measured".to_string(),
        measurements: Some(roomeq_model::CtcMeasurementConfig {
            speakers: vec!["L".to_string(), "R".to_string()],
            mics: vec!["left_ear".to_string(), "right_ear".to_string()],
            head_positions: Vec::new(),
            files: Vec::new(),
        }),
        ..Default::default()
    });
    state.init_speaker_configs();

    let config = state.to_room_config();
    let ctc = config.ctc.expect("ctc config metadata is preserved");
    assert!(!ctc.enabled, "imported CTC must be clamped off");
    assert_eq!(ctc.matrix_source, "measured");
    assert!(
        config.system.is_none(),
        "disabled CTC alone must not require a system config"
    );
}

#[test]
fn test_room_eq_to_room_config_emits_bass_management_without_ctc() {
    let mut state = RoomEqState::default();
    state.model.channel_measurements = vec![
        make_dummy_measurement("L"),
        make_dummy_measurement("R"),
        make_dummy_measurement("LFE"),
    ];
    state.init_speaker_configs();

    let config = state.to_room_config();
    let system = config
        .system
        .expect("LFE/sub output requires a system config for bass management");
    assert_eq!(system.speakers.get("L").map(String::as_str), Some("L"));
    assert_eq!(system.speakers.get("R").map(String::as_str), Some("R"));
    assert_eq!(system.speakers.get("LFE").map(String::as_str), Some("LFE"));
    let subwoofers = system
        .subwoofers
        .expect("LFE/sub output requires subwoofer config");
    assert_eq!(subwoofers.crossover.as_deref(), Some("bass_management"));
    assert!(
        config
            .crossovers
            .as_ref()
            .is_some_and(|crossovers| crossovers.contains_key("bass_management")),
        "generated bass-management crossover must be present"
    );
}

#[test]
fn test_room_eq_to_room_config_preserves_imported_system_and_crossovers() {
    let mut state = RoomEqState::default();
    state.model.channel_measurements = vec![
        make_dummy_measurement("L"),
        make_dummy_measurement("R"),
        make_dummy_measurement("LFE"),
    ];
    state.init_speaker_configs();

    let mut speakers = HashMap::new();
    speakers.insert("L".to_string(), "L".to_string());
    speakers.insert("R".to_string(), "R".to_string());
    speakers.insert("LFE".to_string(), "LFE".to_string());
    state.model.imported_system = Some(roomeq_model::SystemConfig {
        model: roomeq_model::SystemModel::HomeCinema,
        speakers,
        subwoofers: Some(roomeq_model::SubwooferSystemConfig {
            config: roomeq_model::SubwooferStrategy::Single,
            crossover: Some("cli_xover".into()),
            routing: Default::default(),
            outputs: vec![roomeq_model::SubwooferOutput {
                id: "LFE".into(),
                speaker: "LFE".into(),
            }],
        }),
        bass_management: Some(roomeq_model::BassManagementConfig {
            max_sub_boost_db: 3.0,
            ..Default::default()
        }),
        supporting_source_outputs: None,
    });
    let mut crossovers = HashMap::new();
    crossovers.insert(
        "cli_xover".to_string(),
        roomeq_model::CrossoverConfig {
            crossover_type: "LR48".to_string(),
            frequency: Some(55.0),
            frequencies: None,
            frequency_range: None,
        },
    );
    state.model.imported_crossovers = Some(crossovers);

    let config = state.to_room_config();
    let system = config.system.expect("imported system must be preserved");
    assert_eq!(
        system
            .subwoofers
            .as_ref()
            .and_then(|subs| subs.crossover.as_deref()),
        Some("cli_xover")
    );
    assert_eq!(
        system
            .bass_management
            .as_ref()
            .map(|bm| bm.max_sub_boost_db),
        Some(3.0)
    );
    let crossover = config
        .crossovers
        .as_ref()
        .and_then(|crossovers| crossovers.get("cli_xover"))
        .expect("imported crossover must be preserved");
    assert_eq!(crossover.crossover_type, "LR48");
    assert_eq!(crossover.frequency, Some(55.0));
}

/// Helper: build a minimal BackendOptimizerConfig with NO feature flags enabled.
/// This simulates what the roomeq CLI produces when none of the advanced features
/// are specified in the JSON config.
fn make_bare_backend_config() -> roomeq_model::OptimizerConfig {
    roomeq_model::OptimizerConfig {
        processing_mode: roomeq_model::ProcessingMode::LowLatency,
        fir: None,
        mixed_config: None,
        mixed_phase: None,
        loss_type: "flat".to_string(),
        algorithm: "autoeq:de".to_string(),
        num_filters: 7,
        min_q: 0.5,
        max_q: 10.0,
        min_db: -12.0,
        max_db: 12.0,
        min_freq: 20.0,
        max_freq: 12000.0,
        max_iter: 50000,
        population: 50,
        peq_model: "pk".to_string(),
        seed: None,
        parallel_threads: None,
        refine: true,
        local_algo: "cobyla".to_string(),
        bo_initial_samples: None,
        bo_batch_size: None,
        bo_posterior_std_threshold: None,
        bo_acquisition: None,
        bo_ehvi: None,
        psychoacoustic: true,
        psychoacoustic_smoothing: None,
        smooth_n: 2,
        asymmetric_loss: true,
        asymmetric_loss_config: None,
        perceptual_policy: None,
        audibility_deadband: None,
        filter_audibility: None,
        pruning_budget: None,
        high_frequency_correction: None,
        early_late_correction: None,
        validation_bundle: None,
        permitted_output_gain_db: HashMap::new(),
        upper_band_acoustic_bounds: HashMap::new(),
        tolerance: 1e-5,
        atolerance: 1e-5,
        allow_delay: None,
        // All feature flags None = disabled
        excursion_protection: None,
        schroeder_split: None,
        phase_alignment: None,
        multi_seat: None,
        inter_channel_timbre_matching: None,
        height_channel_alignment: None,
        removed_vog_alias: None,
        multi_measurement: None,
        decomposed_correction: None,
        cea2034_correction: None,
        sub_config: None,
        channel_matching: None,
        strategy: "lshade".to_string(),
        target_response: None,
        phase_correction: None,
        min_filter_improvement: 0.01,
        elimination_threshold: 0.005,
        auto_optimizer: None,
        smoothness_penalty: None,
        ssir_wav_path: None,
        max_boost_envelope: None,
        min_cut_envelope: None,
        epa_config: None,
        group_delay: None,
        from_measurement_slope_override: None,
        ..Default::default()
    }
}

fn make_dummy_measurement(channel: &str) -> ChannelMeasurement {
    ChannelMeasurement {
        acquisition: None,
        driver_measurement_sets: Vec::new(),
        provenance: Vec::new(),
        channel_name: channel.to_string(),
        measurement: RecordingResult {
            sample_rate_hz: None,
            channel: 0,
            frequencies: vec![100.0, 1000.0, 5000.0],
            magnitude_db: vec![70.0, 75.0, 72.0],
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
    }
}

/// Regression test: When importing from a backend config that has NO advanced features,
/// apply_smart_defaults must NOT force-enable them. This was the root cause of
/// GPUI room EQ producing wrong optimization results.
#[test]
fn test_import_from_backend_preserves_disabled_features() {
    let backend = make_bare_backend_config();
    let mut config = RoomEqOptimizerConfig::default();

    config.import_from_backend(&backend);

    // imported_from_file must be set
    assert!(config.imported_from_file);

    // All features that were None in backend must be disabled
    assert!(!config.target_response.enabled);
    assert!(!config.excursion_protection.enabled);
    assert!(!config.schroeder_split.enabled);
    assert!(!config.target_response.broadband_precorrection);
    assert!(!config.vog.enabled);
    assert!(!config.phase_alignment.enabled);
    assert!(!config.multi_seat.enabled);
    assert!(!config.multi_measurement.enabled);
    assert!(!config.allow_delay);

    // Core params must match
    assert_eq!(config.num_filters, 7);
    assert_eq!(config.max_q, 10.0);
    assert_eq!(config.max_db, 12.0);
    assert_eq!(config.max_freq, 12000.0);
}

/// Regression test: After import + apply_smart_defaults, the resulting RoomConfig
/// must NOT have features that the backend config didn't have.
#[test]
fn test_import_then_smart_defaults_matches_backend() {
    let backend = make_bare_backend_config();
    let mut state = RoomEqState::default();

    state.channel_measurements.push(make_dummy_measurement("L"));
    state.channel_measurements.push(make_dummy_measurement("R"));
    state.init_speaker_configs();

    state.optimizer_config.import_from_backend(&backend);
    state.apply_smart_defaults(None);

    let room_config = state.to_room_config();
    let opt = &room_config.optimizer;

    // Features that were None in backend must remain None after smart defaults
    assert!(
        opt.target_response.is_none(),
        "target_response should be None"
    );
    assert!(
        opt.excursion_protection.is_none(),
        "excursion_protection should be None"
    );
    assert!(
        opt.schroeder_split.is_none(),
        "schroeder_split should be None"
    );

    // Core params must match
    assert_eq!(opt.num_filters, 7);
    assert_eq!(opt.max_q, 10.0);
    assert_eq!(opt.max_db, 12.0);
    assert_eq!(opt.max_freq, 12000.0);
    assert!(opt.refine);
    assert_eq!(opt.local_algo, "cobyla");
}

/// Test that fresh measurements (no import) still get smart defaults.
#[test]
fn test_fresh_measurement_gets_smart_defaults() {
    let mut state = RoomEqState::default();

    state.channel_measurements.push(make_dummy_measurement("L"));
    state.channel_measurements.push(make_dummy_measurement("R"));
    state.init_speaker_configs();

    // No import_from_backend call — this is a fresh recording
    assert!(!state.optimizer_config.imported_from_file);

    state.apply_smart_defaults(None);

    let room_config = state.to_room_config();
    let opt = &room_config.optimizer;

    // Smart defaults should enable features for fresh measurements
    assert!(
        opt.target_response.is_some(),
        "target_response should be enabled"
    );
    assert!(
        opt.excursion_protection.is_some(),
        "excursion_protection should be enabled"
    );
    // Schroeder split is only enabled when a subwoofer is present.
    // This test has L+R only (no sub), so it should be None.
    assert!(
        opt.schroeder_split.is_none(),
        "schroeder_split should be disabled for stereo without subwoofer"
    );
    assert!(
        opt.target_response
            .as_ref()
            .is_some_and(|tr| tr.broadband_precorrection),
        "broadband pre-correction should be enabled"
    );
}

/// Test that importing a backend WITH features enabled preserves them through smart defaults.
#[test]
fn test_import_with_features_enabled_preserves_them() {
    let mut backend = make_bare_backend_config();
    backend.target_response = Some(roomeq_model::TargetResponseConfig {
        shape: roomeq_model::TargetShape::Harman,
        slope_db_per_octave: -1.0,
        reference_freq: 1000.0,
        curve_path: None,
        preference: roomeq_model::UserPreference {
            bass_shelf_db: 2.0,
            bass_shelf_freq: 200.0,
            treble_shelf_db: 0.0,
            treble_shelf_freq: 8000.0,
        },
        broadband_precorrection: false,
        role_targets: None,
    });
    backend.schroeder_split = Some(roomeq_model::SchroederSplitConfig {
        enabled: true,
        schroeder_freq: 250.0,
        room_dimensions: None,
        low_freq_config: roomeq_model::LowFreqFilterConfig {
            max_q: 8.0,
            min_q: 0.5,
            allow_boost: true,
            max_db: None,
        },
        high_freq_config: roomeq_model::HighFreqFilterConfig {
            max_q: 2.0,
            shelving_only: true,
        },
    });

    let mut state = RoomEqState::default();
    state.channel_measurements.push(make_dummy_measurement("L"));
    state.init_speaker_configs();

    state.optimizer_config.import_from_backend(&backend);
    state.apply_smart_defaults(None);

    let room_config = state.to_room_config();
    let opt = &room_config.optimizer;

    // target_response was enabled in backend
    let tilt = opt
        .target_response
        .as_ref()
        .expect("target_response should be Some");
    assert_eq!(tilt.slope_db_per_octave, -1.0);
    assert_eq!(tilt.preference.bass_shelf_db, 2.0);

    // schroeder_split was enabled in backend
    let ss = opt
        .schroeder_split
        .as_ref()
        .expect("schroeder_split should be Some");
    assert_eq!(ss.schroeder_freq, 250.0);
    assert_eq!(ss.low_freq_config.max_q, 8.0);
    assert!(ss.low_freq_config.allow_boost);
    assert_eq!(ss.high_freq_config.max_q, 2.0);

    // excursion_protection was NOT in backend
    assert!(opt.excursion_protection.is_none());
}

/// Regression: broadband pre-correction now lives inside `target_response`.
/// When backend has `target_response.broadband_precorrection = false`,
/// the GPUI must treat it as disabled.
#[test]
fn test_import_broadband_with_enabled_false() {
    let mut backend = make_bare_backend_config();
    backend.target_response = Some(roomeq_model::TargetResponseConfig {
        shape: roomeq_model::TargetShape::Flat,
        slope_db_per_octave: 0.0,
        reference_freq: 1000.0,
        curve_path: None,
        preference: roomeq_model::UserPreference::default(),
        broadband_precorrection: false,
        role_targets: None,
    });

    let mut config = RoomEqOptimizerConfig::default();
    config.import_from_backend(&backend);

    assert!(!config.target_response.broadband_precorrection);
}

/// Regression: apply_smart_defaults must not wipe seed/refine/local_algo
/// that were imported from a backend config file.
#[test]
fn test_import_preserves_seed_and_refine() {
    let mut backend = make_bare_backend_config();
    backend.seed = Some(42);
    backend.refine = false;
    backend.local_algo = "cobyla".to_string();

    let mut state = RoomEqState::default();
    state.channel_measurements.push(make_dummy_measurement("L"));
    state.init_speaker_configs();

    state.optimizer_config.import_from_backend(&backend);
    state.apply_smart_defaults(None);

    assert_eq!(
        state.optimizer_config.seed,
        Some(42),
        "seed must survive smart defaults"
    );
    assert!(
        !state.optimizer_config.refine,
        "refine=false must survive smart defaults"
    );
    assert_eq!(
        state.optimizer_config.local_algo, "cobyla",
        "local_algo must survive smart defaults"
    );
}

#[test]
fn imported_21_target_advice_uses_preserved_routing_and_protection() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../autoeq/examples/roomeq/2.1.json"
    ))
    .unwrap();
    let mut config: roomeq_model::RoomConfig = serde_json::from_str(&text).unwrap();
    config.optimizer.finalization.subwoofer_limiter = true;
    let mut state = RoomEqState::default();
    state.model.channel_measurements = vec![
        make_dummy_measurement("L"),
        make_dummy_measurement("R"),
        make_dummy_measurement("LFE"),
    ];
    state.init_speaker_configs();
    state.model.imported_system = config.system.clone();
    state
        .model
        .optimizer_config
        .import_from_backend(&config.optimizer);
    let resolved = state.to_room_config();
    let codes = |format| {
        roomeq_workflow::query_config_export_advice(&resolved, format)
            .into_iter()
            .map(|a| a.code)
            .collect::<Vec<_>>()
    };
    let camilla = codes(roomeq_workflow::ExportFormat::CamillaDsp);
    assert!(camilla.contains(&roomeq_workflow::ExportConfigAdviceCode::RoutedBassManagement));
    assert!(camilla.contains(&roomeq_workflow::ExportConfigAdviceCode::MandatoryRuntimeLimiter));
    let easy = codes(roomeq_workflow::ExportFormat::EasyEffects);
    assert!(
        easy.contains(&roomeq_workflow::ExportConfigAdviceCode::RoutedBassManagementUnsupported)
    );
    assert!(easy.contains(&roomeq_workflow::ExportConfigAdviceCode::MandatoryRuntimeLimiter));
}
