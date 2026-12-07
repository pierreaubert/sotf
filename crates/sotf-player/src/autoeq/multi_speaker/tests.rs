use super::super::speaker::OptimizationStage;
use super::misc::build_room_config_from_curves;
use super::misc::optimizer_config_from_args;
use super::multi_speaker_optimization_config::MultiSpeakerOptimizationConfig;
use super::run::run_multi_speaker_optimization;
use super::speaker_measurement_data::SpeakerMeasurementData;
use super::types::multi_speaker_progress_from_pipeline_event;
pub use roomeq_engine::PipelineEvent;
pub use roomeq_engine::PipelineStepId;
pub use roomeq_engine::PipelineStepStatus;
pub use roomeq_model::OptimizerConfig;
pub use roomeq_workflow::RoomOptimizationProgress;

fn make_test_curve(base_level: f64) -> autoeq_core::Curve {
    let n = 100;
    let freq: Vec<f64> = (0..n)
        .map(|i| 20.0 * (1000.0f64).powf(i as f64 / n as f64))
        .collect();
    let spl: Vec<f64> = freq
        .iter()
        .map(|f| base_level + (f / 1000.0).ln() * 2.0)
        .collect();
    autoeq_core::Curve {
        freq: ndarray::Array1::from_vec(freq),
        spl: ndarray::Array1::from_vec(spl),
        phase: None,
        ..Default::default()
    }
}

#[test]
fn test_speaker_measurement_data_creation() {
    let input = make_test_curve(80.0);
    let target = make_test_curve(85.0);
    let speaker = SpeakerMeasurementData::new("Test", input, target);

    assert_eq!(speaker.name, "Test");
    assert!((speaker.weight - 1.0).abs() < 0.001);
}

#[test]
fn test_speaker_measurement_data_with_weight() {
    let input = make_test_curve(80.0);
    let target = make_test_curve(85.0);
    let speaker = SpeakerMeasurementData::new("Test", input, target).with_weight(0.5);

    assert!((speaker.weight - 0.5).abs() < 0.001);
}

#[test]
fn test_config_default() {
    let config = MultiSpeakerOptimizationConfig::default();
    assert!(config.speakers.is_empty());
    assert!(config.callback_config.is_some());
}

#[test]
fn test_empty_speakers_error() {
    let config = MultiSpeakerOptimizationConfig::default();
    let result = run_multi_speaker_optimization(&config, None);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("No speakers"));
}

#[test]
fn test_build_room_config_from_curves() {
    let curve1 = make_test_curve(80.0);
    let curve2 = make_test_curve(82.0);
    let speakers = vec![("left".to_string(), curve1), ("right".to_string(), curve2)];

    let config = build_room_config_from_curves(&speakers, OptimizerConfig::default());

    assert_eq!(config.speakers.len(), 2);
    assert!(config.speakers.contains_key("left"));
    assert!(config.speakers.contains_key("right"));
}

#[test]
fn test_optimizer_config_from_args() {
    let args = autoeq_core::optim_types::OptimizationConfig::speaker_defaults();
    let opt_config = optimizer_config_from_args(&args);

    assert_eq!(opt_config.num_filters, args.num_filters);
    assert!((opt_config.min_freq - args.min_freq).abs() < 0.001);
    assert!((opt_config.max_freq - args.max_freq).abs() < 0.001);
}

#[test]
fn test_pipeline_event_maps_to_legacy_multi_speaker_progress() {
    let event = PipelineEvent::new(
        PipelineStepId::GenericChannelOptimization,
        PipelineStepStatus::InProgress,
    )
    .with_iteration(42, 100)
    .with_loss(1.25)
    .with_overall_progress(0.5);

    let progress = multi_speaker_progress_from_pipeline_event(&event);

    assert_eq!(progress.iteration, 42);
    assert_eq!(progress.max_iterations, 100);
    assert!((progress.combined_loss - 1.25).abs() < f64::EPSILON);
    assert!(matches!(progress.stage, OptimizationStage::Eq));
    assert!((progress.convergence - 0.0).abs() < f64::EPSILON);
}

#[test]
fn test_pipeline_event_maps_to_room_progress_for_callback_adapter() {
    let event = PipelineEvent::new(
        PipelineStepId::GenericChannelOptimization,
        PipelineStepStatus::InProgress,
    )
    .with_channel("left")
    .with_channels(1, 2)
    .with_iteration(7, 50)
    .with_loss(0.75)
    .with_overall_progress(0.25)
    .with_epa_preference(Some(5.0));

    let progress = RoomOptimizationProgress::from(&event);

    assert_eq!(progress.current_speaker, "left");
    assert_eq!(progress.speaker_index, 1);
    assert_eq!(progress.total_speakers, 2);
    assert_eq!(progress.iteration, 7);
    assert_eq!(progress.max_iterations, 50);
    assert!((progress.loss - 0.75).abs() < f64::EPSILON);
    assert!((progress.overall_progress - 0.25).abs() < f64::EPSILON);
    assert_eq!(progress.epa_preference, Some(5.0));
}
