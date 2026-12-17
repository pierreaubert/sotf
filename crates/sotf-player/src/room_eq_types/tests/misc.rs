use super::super::delay_detection_state::DelayDetectionState;
use super::super::delay_detection_status::DelayDetectionStatus;
use super::super::room_eq_measurements_file::RoomEqMeasurementsFile;
use crate::recording_types::{
    ChannelRecording, ChannelRecordingState, CtcMatrixExportStrategy, DelayProbeChannelResult,
    DelayProbeResults, RecordingResult,
};
use std::path::Path;

fn matrix_recording(
    speaker_idx: usize,
    speaker: &str,
    mic_idx: usize,
    impulse: Vec<f32>,
) -> ChannelRecording {
    let mut rec = ChannelRecording::with_mic_position(
        speaker_idx,
        format!("{} (Mic {})", speaker, mic_idx + 1),
        mic_idx,
        0,
    );
    rec.state = ChannelRecordingState::Done;
    rec.result = Some(RecordingResult {
        sample_rate_hz: None,
        channel: speaker_idx,
        wav_path: None,
        csv_path: None,
        frequencies: vec![100.0],
        magnitude_db: vec![0.0],
        phase_deg: vec![0.0],
        impulse_response: Some(impulse),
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

fn raw_matrix_recording(
    dir: &Path,
    speaker_idx: usize,
    speaker: &str,
    mic_idx: usize,
    samples: &[f32],
) -> ChannelRecording {
    let wav_path = dir.join(format!("{}_mic_{}.wav", speaker, mic_idx));
    sotf_audio::signal_recorder::write_wav_file(&wav_path, samples, 48_000, 1).unwrap();

    let mut rec = ChannelRecording::with_mic_position(
        speaker_idx,
        format!("{} (Mic {})", speaker, mic_idx + 1),
        mic_idx,
        0,
    );
    rec.state = ChannelRecordingState::Done;
    rec.result = Some(RecordingResult {
        sample_rate_hz: None,
        channel: speaker_idx,
        wav_path: Some(wav_path.to_string_lossy().to_string()),
        csv_path: None,
        frequencies: vec![100.0],
        magnitude_db: vec![0.0],
        phase_deg: vec![0.0],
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
    });
    rec
}

#[test]
fn builds_ctc_measurements_from_two_speakers_two_ear_recordings() {
    let dir = tempfile::tempdir().unwrap();
    let recordings = vec![
        matrix_recording(0, "L", 0, vec![1.0, 0.25]),
        matrix_recording(0, "L", 1, vec![0.5, 0.125, 0.0625]),
        matrix_recording(1, "R", 0, vec![0.75]),
        matrix_recording(1, "R", 1, vec![0.25, 0.125]),
    ];
    let speakers = vec!["L".to_string(), "R".to_string()];
    let mics = vec!["left_ear".to_string(), "right_ear".to_string()];

    let config = RoomEqMeasurementsFile::build_ctc_measurements_from_recordings(
        &recordings,
        &speakers,
        &mics,
        48_000,
        dir.path(),
    )
    .unwrap()
    .unwrap();

    assert_eq!(config.speakers, speakers);
    assert_eq!(config.mics, mics);
    assert_eq!(config.head_positions.len(), 1);
    assert_eq!(config.files.len(), 2);

    let ir_path = dir.path().join(config.files[0].ir.as_ref().unwrap());
    let wav = std::fs::read(ir_path).unwrap();
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 2);
    assert_eq!(
        u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
        48_000
    );
}

#[test]
fn ctc_ir_wav_uses_the_take_capture_rate_not_the_caller_rate() {
    let dir = tempfile::tempdir().unwrap();
    let mut left = matrix_recording(0, "L", 0, vec![1.0, 0.25]);
    let mut right = matrix_recording(0, "L", 1, vec![0.5, 0.125]);
    left.result.as_mut().unwrap().sample_rate_hz = Some(44_100);
    right.result.as_mut().unwrap().sample_rate_hz = Some(44_100);
    // CTC export needs at least two speakers; R rides along at 48 kHz.
    let recordings = vec![
        left,
        right,
        matrix_recording(1, "R", 0, vec![0.75]),
        matrix_recording(1, "R", 1, vec![0.25]),
    ];
    let speakers = vec!["L".to_string(), "R".to_string()];
    let mics = vec!["left_ear".to_string(), "right_ear".to_string()];

    // The caller still passes the wizard rate; the written IR must be
    // stamped with the rate the takes were actually captured at.
    let config = RoomEqMeasurementsFile::build_ctc_measurements_from_recordings(
        &recordings,
        &speakers,
        &mics,
        48_000,
        dir.path(),
    )
    .unwrap()
    .unwrap();

    let ir_path = dir.path().join(config.files[0].ir.as_ref().unwrap());
    let wav = std::fs::read(ir_path).unwrap();
    assert_eq!(
        u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
        44_100
    );
}

#[test]
fn ctc_rejects_ears_captured_at_different_rates() {
    let dir = tempfile::tempdir().unwrap();
    let mut left = matrix_recording(0, "L", 0, vec![1.0]);
    let mut right = matrix_recording(0, "L", 1, vec![0.5]);
    left.result.as_mut().unwrap().sample_rate_hz = Some(48_000);
    right.result.as_mut().unwrap().sample_rate_hz = Some(44_100);
    let recordings = vec![
        left,
        right,
        matrix_recording(1, "R", 0, vec![0.75]),
        matrix_recording(1, "R", 1, vec![0.25]),
    ];
    let speakers = vec!["L".to_string(), "R".to_string()];
    let mics = vec!["left_ear".to_string(), "right_ear".to_string()];

    let error = RoomEqMeasurementsFile::build_ctc_measurements_from_recordings(
        &recordings,
        &speakers,
        &mics,
        48_000,
        dir.path(),
    )
    .unwrap_err();
    assert!(error.contains("mixes capture sample rates"), "{error}");
}

#[test]
fn skips_ctc_measurements_when_second_ear_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let recordings = vec![
        matrix_recording(0, "L", 0, vec![1.0]),
        matrix_recording(1, "R", 0, vec![0.5]),
    ];
    let speakers = vec!["L".to_string(), "R".to_string()];
    let mics = vec!["left_ear".to_string(), "right_ear".to_string()];

    let config = RoomEqMeasurementsFile::build_ctc_measurements_from_recordings(
        &recordings,
        &speakers,
        &mics,
        48_000,
        dir.path(),
    )
    .unwrap();

    assert!(config.is_none());
}

#[test]
fn builds_raw_sweep_ctc_measurements_when_loopback_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let recordings = vec![
        raw_matrix_recording(dir.path(), 0, "L", 0, &[1.0, 0.5]),
        raw_matrix_recording(dir.path(), 0, "L", 1, &[0.25, 0.125, 0.0625]),
        raw_matrix_recording(dir.path(), 0, "L", 2, &[0.8, 0.2]),
        raw_matrix_recording(dir.path(), 1, "R", 0, &[0.75, 0.5]),
        raw_matrix_recording(dir.path(), 1, "R", 1, &[0.5, 0.25]),
        raw_matrix_recording(dir.path(), 1, "R", 2, &[0.8, 0.2]),
    ];
    let speakers = vec!["L".to_string(), "R".to_string()];
    let mics = vec!["left_ear".to_string(), "right_ear".to_string()];

    let config = RoomEqMeasurementsFile::build_ctc_measurements_from_recordings_with_strategy(
        &recordings,
        &speakers,
        &mics,
        48_000,
        dir.path(),
        CtcMatrixExportStrategy::RawSweep,
        Some(2),
        &[],
    )
    .unwrap()
    .unwrap();

    assert_eq!(config.files.len(), 2);
    assert!(config.files.iter().all(|file| file.ir.is_none()));
    assert!(config.files.iter().all(|file| file.raw_sweep.is_some()));
    assert!(config.files.iter().all(|file| file.loopback.is_some()));

    let raw_path = dir.path().join(config.files[0].raw_sweep.as_ref().unwrap());
    let wav = std::fs::read(raw_path).unwrap();
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 2);
}

#[test]
fn ctc_measurements_drop_incomplete_positions() {
    let dir = tempfile::tempdir().unwrap();
    let mut l_pos2_left = matrix_recording(0, "L", 0, vec![0.25]);
    l_pos2_left.mic_position_index = 1;
    let mut l_pos2_right = matrix_recording(0, "L", 1, vec![0.125]);
    l_pos2_right.mic_position_index = 1;
    let recordings = vec![
        matrix_recording(0, "L", 0, vec![1.0]),
        matrix_recording(0, "L", 1, vec![0.5]),
        matrix_recording(1, "R", 0, vec![0.75]),
        matrix_recording(1, "R", 1, vec![0.25]),
        l_pos2_left,
        l_pos2_right,
    ];
    let speakers = vec!["L".to_string(), "R".to_string()];
    let mics = vec!["left_ear".to_string(), "right_ear".to_string()];

    let config = RoomEqMeasurementsFile::build_ctc_measurements_from_recordings(
        &recordings,
        &speakers,
        &mics,
        48_000,
        dir.path(),
    )
    .unwrap()
    .unwrap();

    assert_eq!(config.speakers, speakers);
    assert_eq!(config.head_positions.len(), 1);
    assert_eq!(config.head_positions[0].id, "pos_1");
    assert_eq!(config.files.len(), 2);
    assert!(config.files.iter().all(|f| f.head_position == "pos_1"));
}

fn make_results(entries: &[(&str, f64, f64, f64)]) -> DelayProbeResults {
    DelayProbeResults {
        channels: entries
            .iter()
            .enumerate()
            .map(|(i, (name, arrival, gain, snr))| DelayProbeChannelResult {
                channel_name: (*name).to_string(),
                channel_index: i,
                arrival_ms: *arrival,
                gain_db: *gain,
                snr_db: *snr,
            })
            .collect(),
        sample_rate: 48_000,
        alignment_delays_ms: entries
            .iter()
            .map(|(_, a, _, _)| {
                let max = entries
                    .iter()
                    .map(|(_, a, _, _)| *a)
                    .fold(f64::NEG_INFINITY, f64::max);
                max - a
            })
            .collect(),
    }
}

#[test]
fn apply_results_populates_edited_arrivals_and_sets_complete() {
    let mut dd = DelayDetectionState::default();
    let results = make_results(&[
        ("L", 5.0, -3.0, 15.0),
        ("R", 8.0, -2.5, 14.0),
        ("C", 6.0, -3.2, 12.0),
    ]);
    dd.apply_results(results);

    assert!(matches!(dd.status, DelayDetectionStatus::Complete));
    assert_eq!(dd.edited_arrival_ms, vec![5.0, 8.0, 6.0]);
    assert_eq!(dd.results.as_ref().unwrap().channels.len(), 3);
}

#[test]
fn probe_arrival_map_uses_results_channels_as_source_of_truth() {
    let mut dd = DelayDetectionState::default();
    dd.apply_results(make_results(&[
        ("L", 5.0, -3.0, 15.0),
        ("R", 8.0, -2.5, 14.0),
    ]));
    let map = dd.probe_arrival_map().expect("should produce map");
    assert_eq!(map.len(), 2);
    assert_eq!(map["L"], 5.0);
    assert_eq!(map["R"], 8.0);
}

#[test]
fn probe_arrival_map_respects_user_edits() {
    let mut dd = DelayDetectionState::default();
    dd.apply_results(make_results(&[
        ("L", 5.0, -3.0, 15.0),
        ("R", 8.0, -2.5, 14.0),
    ]));
    dd.edited_arrival_ms[1] = 9.5; // user bumped R
    let map = dd.probe_arrival_map().unwrap();
    assert_eq!(map["L"], 5.0);
    assert_eq!(map["R"], 9.5);
}

#[test]
fn probe_arrival_map_skips_non_finite_values() {
    let mut dd = DelayDetectionState::default();
    dd.apply_results(make_results(&[
        ("L", 5.0, -3.0, 15.0),
        ("R", 8.0, -2.5, 14.0),
        ("C", 6.0, -3.2, 12.0),
    ]));
    dd.edited_arrival_ms[1] = f64::NAN; // user cleared R
    let map = dd.probe_arrival_map().unwrap();
    assert!(!map.contains_key("R"));
    assert_eq!(map.len(), 2);
    assert_eq!(map["L"], 5.0);
    assert_eq!(map["C"], 6.0);
}

#[test]
fn probe_arrival_map_uses_raw_arrival_when_edited_vec_shorter() {
    // Simulate a corrupted state: edited_arrival_ms was cleared but
    // results still present. `probe_arrival_map` must fall back to
    // the raw measured arrival for rows past the edit cursor.
    let mut dd = DelayDetectionState::default();
    dd.apply_results(make_results(&[
        ("L", 5.0, -3.0, 15.0),
        ("R", 8.0, -2.5, 14.0),
    ]));
    dd.edited_arrival_ms.truncate(1);
    let map = dd.probe_arrival_map().unwrap();
    assert_eq!(map["L"], 5.0);
    assert_eq!(map["R"], 8.0);
}

#[test]
fn edited_alignment_delays_track_user_overrides() {
    let mut dd = DelayDetectionState::default();
    dd.apply_results(make_results(&[
        ("L", 5.0, -3.0, 15.0),
        ("R", 8.0, -2.5, 14.0),
        ("C", 6.0, -3.2, 12.0),
    ]));
    // Initially R is slowest (8.0) → L gets 3, R gets 0, C gets 2.
    let initial = dd.edited_alignment_delays_ms();
    assert!((initial[0] - 3.0).abs() < 1e-9);
    assert!((initial[1] - 0.0).abs() < 1e-9);
    assert!((initial[2] - 2.0).abs() < 1e-9);

    // User moves C to 10 ms → C is now slowest, all others rebase.
    dd.edited_arrival_ms[2] = 10.0;
    let updated = dd.edited_alignment_delays_ms();
    assert!((updated[0] - 5.0).abs() < 1e-9);
    assert!((updated[1] - 2.0).abs() < 1e-9);
    assert!((updated[2] - 0.0).abs() < 1e-9);
}

pub(super) fn assert_room_eq_matrix_nodes_have_width(
    graph: &sotf_audio::engine::PluginGraphConfig,
    channel_count: usize,
) {
    for node in graph.nodes.iter().filter(|node| {
        node.plugin_type == "matrix"
            && node
                .parameters
                .get("label")
                .and_then(|label| label.as_str())
                .is_some_and(|label| label.starts_with("room_eq_"))
    }) {
        assert_eq!(
            node.parameters["input_channels"], channel_count,
            "matrix '{}' must declare the full bus input width",
            node.parameters["label"]
        );
        assert_eq!(
            node.parameters["output_channels"], channel_count,
            "matrix '{}' must preserve the full bus output width",
            node.parameters["label"]
        );
        let plugin =
            sotf_plugins::create_plugin("matrix", &node.parameters, node.input_channels, 48_000)
                .unwrap_or_else(|err| panic!("matrix node should instantiate: {err}"));
        assert_eq!(
            plugin.output_channels(),
            channel_count,
            "runtime matrix '{}' must preserve graph bus width",
            node.parameters["label"]
        );
    }
}

pub(super) fn collect_labels(graph: &sotf_audio::engine::PluginGraphConfig) -> Vec<String> {
    graph
        .nodes
        .iter()
        .filter_map(|node| {
            node.parameters
                .get("label")
                .and_then(|label| label.as_str())
                .map(|label| label.to_string())
        })
        .collect()
}
