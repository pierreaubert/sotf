//! Public listening-test preparation must use usable, matched audio.

use sotf_audio_player::controllers::ab_test_execution::{
    AbTestSessionPreparationRequest, prepare_ab_test_session,
};
use sotf_audio_player::controllers::ab_test_session::{
    AbTestError, LevelMatchConfig, LevelMatchMetric, TrialAnswer, TrialCue, TrialMode,
};
use sotf_plugins::plugin_ab_compare::PathConfig;
use std::path::Path;

fn write_audio(path: &Path, amplitude: f32, frames: usize) {
    let mut writer = hound::WavWriter::create(
        path,
        hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        },
    )
    .unwrap();
    for frame in 0..frames {
        let sample = amplitude * (std::f32::consts::TAU * 997.0 * frame as f32 / 48_000.0).sin();
        writer.write_sample(sample).unwrap();
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();
}

fn prepare(
    path: &Path,
    max_correction_db: f64,
) -> Result<sotf_audio_player::AbTestSession, AbTestError> {
    let path_b = PathConfig::Plugin {
        plugin_type: "gain".into(),
        parameters: serde_json::json!({"gain_db": -6.0}),
    };
    prepare_ab_test_session(AbTestSessionPreparationRequest {
        session_id: "calibration-test",
        assignment_seed: 42,
        path_a_label: "A",
        path_b_label: "B",
        path_a: &PathConfig::None,
        path_b: &path_b,
        media_path: path,
        start_ms: 0,
        level_match: LevelMatchConfig {
            metric: LevelMatchMetric::ShortTermLufs,
            window_ms: 3_000,
            tolerance_db: 0.1,
            max_correction_db,
        },
        block_frames: 1024,
        switch_transition_ms: 20.0,
        participant_id: None,
        app_version: "test",
    })
    .map(|(session, _)| session)
}

#[test]
fn prepared_blind_trial_requires_usable_audio_and_a_matched_correction() {
    let mut controller = sotf_audio_player::AbTestController::default();
    assert!(matches!(
        controller.start_trial(TrialMode::Abx),
        Err(AbTestError::InvalidSetup)
    ));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("capture.wav");

    write_audio(&path, 0.0, 48_000 * 3);
    assert!(matches!(
        prepare(&path, 12.0),
        Err(AbTestError::LevelMatchSignalTooQuiet)
    ));
    write_audio(&path, 0.25, 48_000);
    assert!(matches!(
        prepare(&path, 12.0),
        Err(AbTestError::LevelMatchWindowTooShort)
    ));
    write_audio(&path, 0.25, 48_000 * 3);
    let mut insufficient = prepare(&path, 3.0).unwrap();
    assert!(matches!(
        insufficient.start_trial(TrialMode::Abx),
        Err(AbTestError::LevelMatchOutsideTolerance)
    ));
    assert_eq!(insufficient.pending_mode(), None);

    let mut matched = prepare(&path, 12.0).unwrap();
    assert!((matched.setup.level_match.correction_b_db - 6.0).abs() < 0.1);
    assert!(matched.setup.level_match.within_tolerance());
    matched.start_trial(TrialMode::Abx).unwrap();
    assert_eq!(matched.pending_mode(), Some(TrialMode::Abx));
    assert!(
        serde_json::to_value(&matched)
            .unwrap()
            .get("pending")
            .is_none()
    );
    matched.cancel_pending_trial();
    let mut same = 0;
    let mut different = 0;
    for seed in 0..128 {
        let mut trial = matched.clone();
        trial.assignment_seed = seed;
        trial.start_trial(TrialMode::Abx).unwrap();
        let first = trial
            .commit_trial(TrialAnswer::A, None, None)
            .unwrap()
            .path_for_cue(TrialCue::Unknown)
            .unwrap();
        trial.start_trial(TrialMode::Abx).unwrap();
        let second = trial
            .commit_trial(TrialAnswer::A, None, None)
            .unwrap()
            .path_for_cue(TrialCue::Unknown)
            .unwrap();
        if first == second {
            same += 1;
        } else {
            different += 1;
        }
        assert_eq!(trial.abx_score().1, 2);
        trial.validate().unwrap();
    }
    assert!(same > 0 && different > 0);
}
