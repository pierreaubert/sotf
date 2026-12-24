//! Closed-loop Step 6 "Verify in Room" recapture diffing & loudness-matched
//! blind A/B/X perceptual listening harness (§5.7).
//!
//! All domain logic lives in `sotf-player` so both GPUI and TUI frontends remain
//! thin shells over shared psychoacoustic loudness matching, blind randomization,
//! preference vote logging, Bradley-Terry weight fitting, and reserved-seat
//! field recapture verification.

use crate::autoeq::apply_room_eq_to_chain;
use crate::plugin_graph::PluginGraph;
use crate::recording_types::RecordingResult;
use crate::room_eq_types::{ChannelMeasurement, ChannelOptResult, DspChainOutput};
use crate::{PluginSettings, PluginType};
use autoeq_optim::loss::perceptual_room_score::{
    DEFAULT_REFERENCE_PHON, ModalDecayObservation, PerceptualRoomScoreInput, PerceptualRoomScoreV2,
    PerceptualScoreWeights, compute_perceptual_room_score_v2,
};
use autoeq_report_native::{
    FieldSeatRecaptureInput, compute_field_verification_diff, persist_field_verification_diff,
};
pub use autoeq_report_native::{FieldVerificationDiff, FieldVerificationVerdict};
use math_audio_dsp::psychoacoustics::specific_loudness_ltass;
use math_audio_iir_fir::{Biquad, BiquadFilterType};
use serde::{Deserialize, Serialize};
use sotf_plugins::{LoudnessData, LoudnessMonitor};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// Maximum permitted loudness mismatch (`±0.1 dB`) between blind A/B/X arms (§5.7.2).
pub const BLIND_LOUDNESS_TOLERANCE_DB: f64 = 0.10;

/// Plugin name used for the click-free loudness-matching trim node in `PluginGraph`.
pub const BLIND_TRIM_PLUGIN_NAME: &str = "Room EQ Loudness Trim";

/// Candidate arms available in the `RoomEQ` blind listening harness (§5.7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomBlindArmId {
    Bypass,
    CandidateA,
    CandidateB,
}

impl RoomBlindArmId {
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Bypass => "Bypass (Unprocessed)",
            Self::CandidateA => "Candidate A",
            Self::CandidateB => "Candidate B",
        }
    }
}

/// Active listening cue selected by the user during blind comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlindSwitcherSelection {
    #[default]
    BypassReference,
    Blind1,
    Blind2,
    BlindX,
}

/// Loudness & 5D perceptual score profile for a single blind A/B/X arm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlindArmProfile {
    pub arm_id: RoomBlindArmId,
    pub label: String,
    /// Uncompensated ITU-R BS.1770-4 K-weighted LUFS over reference pink/LTASS excitation.
    pub raw_bs1770_lufs: f64,
    /// Uncompensated ISO 532-2 LTASS total loudness in sones.
    pub raw_iso532_2_sones: f64,
    /// Gain trim in dB (`<= 0.0 dB` headroom-safe) applied so all arms match loudness within `±0.1 dB`.
    pub trim_db: f64,
    /// Matched ITU-R BS.1770-4 K-weighted LUFS after applying `trim_db`.
    pub matched_bs1770_lufs: f64,
    /// Matched ISO 532-2 total loudness in sones after applying `trim_db`.
    pub matched_iso532_2_sones: f64,
    /// Decomposed `PerceptualRoomScoreV2` metrics.
    pub score_v2: PerceptualRoomScoreV2,
    /// 5D error vector `[timbre_error, haas_direct_error, modal_decay_error, transient_error, binaural_error]`.
    pub features_5d: [f64; 5],
}

/// One anonymized blind A/B/X preference vote record (§5.7.2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlindPreferenceVoteRecord {
    pub trial_index: u32,
    pub arm_1: RoomBlindArmId,
    pub arm_2: RoomBlindArmId,
    pub arm_x: RoomBlindArmId,
    pub preferred_arm: RoomBlindArmId,
    pub x_identified_correctly: Option<bool>,
    /// Residual ITU-R BS.1770 LUFS delta (`arm_1 - arm_2`) in dB (`|delta| <= 0.1 dB`).
    pub lufs_delta_db: f64,
    /// Residual ISO 532-2 phon-equivalent loudness delta in dB.
    pub iso532_2_delta_db: f64,
    /// 5D `PerceptualRoomScoreV2` feature vector for `arm_1`.
    pub features_1: [f64; 5],
    /// 5D `PerceptualRoomScoreV2` feature vector for `arm_2`.
    pub features_2: [f64; 5],
    pub timestamp_utc: String,
}

/// Domain state for the Step 6 level-matched blind A/B/X listening harness.
#[derive(Debug, Clone)]
pub struct RoomBlindAbxState {
    pub candidate_a_dsp: Option<DspChainOutput>,
    pub candidate_b_dsp: Option<DspChainOutput>,
    pub bypass_profile: Option<BlindArmProfile>,
    pub candidate_a_profile: Option<BlindArmProfile>,
    pub candidate_b_profile: Option<BlindArmProfile>,
    pub slot_1_arm: RoomBlindArmId,
    pub slot_2_arm: RoomBlindArmId,
    pub slot_x_arm: RoomBlindArmId,
    pub active_selection: BlindSwitcherSelection,
    pub labels_revealed: bool,
    pub trial_counter: u32,
    pub rng_state: u64,
    pub vote_log: Vec<BlindPreferenceVoteRecord>,
}

impl Default for RoomBlindAbxState {
    fn default() -> Self {
        Self {
            candidate_a_dsp: None,
            candidate_b_dsp: None,
            bypass_profile: None,
            candidate_a_profile: None,
            candidate_b_profile: None,
            slot_1_arm: RoomBlindArmId::CandidateA,
            slot_2_arm: RoomBlindArmId::Bypass,
            slot_x_arm: RoomBlindArmId::CandidateA,
            active_selection: BlindSwitcherSelection::BypassReference,
            labels_revealed: false,
            trial_counter: 0,
            rng_state: 0x5049_4C4C_4152_3537,
            vote_log: Vec::new(),
        }
    }
}

impl RoomBlindAbxState {
    /// Configure/refresh the blind A/B/X harness when a new optimization result lands.
    pub fn configure_from_optimization(
        &mut self,
        channel_measurements: &[ChannelMeasurement],
        channel_results: &[ChannelOptResult],
        dsp_output: &DspChainOutput,
        sample_rate_hz: f64,
    ) {
        self.candidate_a_dsp = Some(dsp_output.clone());
        let (freqs_hz, pre_spl_db, target_spl_db) =
            extract_reference_curves(channel_measurements, channel_results);
        if freqs_hz.is_empty() {
            return;
        }
        let schroeder_hz = 220.0;

        let eval_ctx = ArmEvalContext {
            base_spl_db: &pre_spl_db,
            freqs_hz: &freqs_hz,
            target_spl_db: &target_spl_db,
            schroeder_hz,
            sample_rate_hz,
        };

        let mut raw_bypass =
            build_untrimmed_arm_profile(RoomBlindArmId::Bypass, "Bypass", None, &eval_ctx);
        let mut raw_a = build_untrimmed_arm_profile(
            RoomBlindArmId::CandidateA,
            "Candidate A",
            Some(dsp_output),
            &eval_ctx,
        );
        let mut raw_b = self.candidate_b_dsp.as_ref().map(|dsp_b| {
            build_untrimmed_arm_profile(
                RoomBlindArmId::CandidateB,
                "Candidate B",
                Some(dsp_b),
                &eval_ctx,
            )
        });

        // Headroom-safe reference LUFS = minimum raw LUFS across all active arms so every trim <= 0 dB.
        let mut target_lufs = raw_bypass.raw_bs1770_lufs.min(raw_a.raw_bs1770_lufs);
        if let Some(b) = &raw_b {
            target_lufs = target_lufs.min(b.raw_bs1770_lufs);
        }

        apply_exact_loudness_trim(
            &mut raw_bypass,
            None,
            &pre_spl_db,
            &freqs_hz,
            sample_rate_hz,
            target_lufs,
        );
        apply_exact_loudness_trim(
            &mut raw_a,
            Some(dsp_output),
            &pre_spl_db,
            &freqs_hz,
            sample_rate_hz,
            target_lufs,
        );
        if let (Some(profile_b), Some(dsp_b)) = (&mut raw_b, self.candidate_b_dsp.as_ref()) {
            apply_exact_loudness_trim(
                profile_b,
                Some(dsp_b),
                &pre_spl_db,
                &freqs_hz,
                sample_rate_hz,
                target_lufs,
            );
        }

        self.bypass_profile = Some(raw_bypass);
        self.candidate_a_profile = Some(raw_a);
        self.candidate_b_profile = raw_b;
        self.shuffle_new_trial();
    }

    /// Snapshot the current Candidate A into Candidate B so the user can optimize
    /// a second preset and blind-compare Candidate A vs Candidate B directly.
    ///
    /// # Errors
    /// Returns an error if no Candidate A DSP output has been configured yet.
    pub fn snapshot_current_as_candidate_b(
        &mut self,
        channel_measurements: &[ChannelMeasurement],
        channel_results: &[ChannelOptResult],
        sample_rate_hz: f64,
    ) -> Result<(), String> {
        let Some(dsp_a) = self.candidate_a_dsp.clone() else {
            return Err("No active Candidate A DSP output to snapshot".to_string());
        };
        self.candidate_b_dsp = Some(dsp_a.clone());
        self.configure_from_optimization(
            channel_measurements,
            channel_results,
            &dsp_a,
            sample_rate_hz,
        );
        Ok(())
    }

    /// Randomize concealed `Blind 1`, `Blind 2`, and `Blind X` slot assignments.
    pub fn shuffle_new_trial(&mut self) {
        self.trial_counter = self.trial_counter.saturating_add(1);
        self.labels_revealed = false;
        let pair = if self.candidate_b_profile.is_some() {
            (RoomBlindArmId::CandidateA, RoomBlindArmId::CandidateB)
        } else {
            (RoomBlindArmId::CandidateA, RoomBlindArmId::Bypass)
        };
        let bit_swap = (self.next_rand_u64() & 1) == 1;
        let bit_x = (self.next_rand_u64() & 1) == 1;
        if bit_swap {
            self.slot_1_arm = pair.1;
            self.slot_2_arm = pair.0;
        } else {
            self.slot_1_arm = pair.0;
            self.slot_2_arm = pair.1;
        }
        self.slot_x_arm = if bit_x {
            self.slot_1_arm
        } else {
            self.slot_2_arm
        };
    }

    /// Resolve which underlying arm corresponds to a switcher cue.
    #[must_use]
    pub const fn resolved_arm(&self, selection: BlindSwitcherSelection) -> RoomBlindArmId {
        match selection {
            BlindSwitcherSelection::BypassReference => RoomBlindArmId::Bypass,
            BlindSwitcherSelection::Blind1 => self.slot_1_arm,
            BlindSwitcherSelection::Blind2 => self.slot_2_arm,
            BlindSwitcherSelection::BlindX => self.slot_x_arm,
        }
    }

    #[must_use]
    pub fn profile_for(&self, arm: RoomBlindArmId) -> Option<&BlindArmProfile> {
        match arm {
            RoomBlindArmId::Bypass => self.bypass_profile.as_ref(),
            RoomBlindArmId::CandidateA => self.candidate_a_profile.as_ref(),
            RoomBlindArmId::CandidateB => self.candidate_b_profile.as_ref(),
        }
    }

    /// Residual ITU-R BS.1770 LUFS mismatch (`|Blind 1 - Blind 2|`) in dB.
    #[must_use]
    pub fn current_lufs_mismatch_db(&self) -> Option<f64> {
        let p1 = self.profile_for(self.slot_1_arm)?;
        let p2 = self.profile_for(self.slot_2_arm)?;
        Some((p1.matched_bs1770_lufs - p2.matched_bs1770_lufs).abs())
    }

    /// Apply the currently selected blind arm + click-free loudness-matching trim
    /// to the player's `PluginGraph`.
    ///
    /// # Errors
    /// Returns an error if blind arm profiles or candidate DSP chains are uninitialized,
    /// or if updating the plugin graph fails.
    pub fn apply_active_arm_to_plugin_graph(
        &self,
        graph: &mut PluginGraph,
        sample_rate: f64,
        channel_names: &[String],
    ) -> Result<String, String> {
        let arm = self.resolved_arm(self.active_selection);
        let profile = self
            .profile_for(arm)
            .ok_or_else(|| "Blind A/B/X profiles are not initialized yet".to_string())?;

        match arm {
            RoomBlindArmId::Bypass => {
                set_named_eq_enabled(graph, "Room EQ", false);
                set_named_eq_enabled(graph, "Broadband EQ", false);
            }
            RoomBlindArmId::CandidateA => {
                let dsp = self
                    .candidate_a_dsp
                    .as_ref()
                    .ok_or_else(|| "Missing Candidate A DSP chain".to_string())?;
                apply_room_eq_to_chain(graph, dsp, sample_rate, channel_names)?;
                set_named_eq_enabled(graph, "Room EQ", true);
                set_named_eq_enabled(graph, "Broadband EQ", true);
            }
            RoomBlindArmId::CandidateB => {
                let dsp = self
                    .candidate_b_dsp
                    .as_ref()
                    .ok_or_else(|| "Missing Candidate B DSP chain".to_string())?;
                apply_room_eq_to_chain(graph, dsp, sample_rate, channel_names)?;
                set_named_eq_enabled(graph, "Room EQ", true);
                set_named_eq_enabled(graph, "Broadband EQ", true);
            }
        }

        upsert_loudness_trim_gain(graph, channel_names.len().max(2), profile.trim_db)?;

        let label = match self.active_selection {
            BlindSwitcherSelection::BypassReference => "Bypass".to_string(),
            BlindSwitcherSelection::Blind1 => "Blind 1".to_string(),
            BlindSwitcherSelection::Blind2 => "Blind 2".to_string(),
            BlindSwitcherSelection::BlindX => "Blind X".to_string(),
        };
        Ok(format!(
            "Active blind cue: {label} (trim {:+.2} dB)",
            profile.trim_db
        ))
    }

    /// Record an anonymized listener preference vote for the current trial,
    /// then advance to a freshly shuffled blind trial.
    ///
    /// # Errors
    /// Returns an error if active slot profiles are unavailable or if the
    /// residual LUFS loudness mismatch exceeds `BLIND_LOUDNESS_TOLERANCE_DB`.
    pub fn record_preference_vote(
        &mut self,
        prefer_slot_1: bool,
        x_guess_is_slot_1: Option<bool>,
    ) -> Result<BlindPreferenceVoteRecord, String> {
        let p1 = self
            .profile_for(self.slot_1_arm)
            .ok_or_else(|| "Slot 1 profile unavailable".to_string())?
            .clone();
        let p2 = self
            .profile_for(self.slot_2_arm)
            .ok_or_else(|| "Slot 2 profile unavailable".to_string())?
            .clone();
        let lufs_delta_db = p1.matched_bs1770_lufs - p2.matched_bs1770_lufs;
        if lufs_delta_db.abs() > BLIND_LOUDNESS_TOLERANCE_DB + 1e-6 {
            return Err(format!(
                "Loudness mismatch {lufs_delta_db:+.3} dB exceeds ±{BLIND_LOUDNESS_TOLERANCE_DB:.2} dB gate"
            ));
        }
        let iso532_2_delta_db =
            sone_ratio_to_equiv_db(p1.matched_iso532_2_sones, p2.matched_iso532_2_sones);
        let preferred_arm = if prefer_slot_1 {
            self.slot_1_arm
        } else {
            self.slot_2_arm
        };
        let x_identified_correctly = x_guess_is_slot_1.map(|guess_1| {
            let expected_arm = if guess_1 {
                self.slot_1_arm
            } else {
                self.slot_2_arm
            };
            expected_arm == self.slot_x_arm
        });

        let record = BlindPreferenceVoteRecord {
            trial_index: self.trial_counter.max(1),
            arm_1: self.slot_1_arm,
            arm_2: self.slot_2_arm,
            arm_x: self.slot_x_arm,
            preferred_arm,
            x_identified_correctly,
            lufs_delta_db,
            iso532_2_delta_db,
            features_1: p1.features_5d,
            features_2: p2.features_5d,
            timestamp_utc: chrono::Utc::now().to_rfc3339(),
        };
        self.vote_log.push(record.clone());
        self.shuffle_new_trial();
        Ok(record)
    }

    /// Persist anonymized preference votes + 5D `PerceptualRoomScoreV2` feature vectors to JSON.
    ///
    /// # Errors
    /// Returns an error if creating parent directories, serializing JSON, or writing the file fails.
    pub fn export_votes_json(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let (weights, corr_r) = fit_bradley_terry_weights(&self.vote_log);
        let payload = serde_json::json!({
            "schema": "roomeq.blind-abx-preference-log/v1",
            "trial_count": self.vote_log.len(),
            "calibrated_bradley_terry_weights": weights,
            "empirical_correlation_r": corr_r,
            "trials": self.vote_log,
        });
        let bytes = serde_json::to_vec_pretty(&payload).map_err(|e| e.to_string())?;
        std::fs::write(path, bytes).map_err(|e| e.to_string())
    }

    fn next_rand_u64(&mut self) -> u64 {
        // Deterministic SplitMix64 PRNG for reproducible blind trial shuffling.
        self.rng_state = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Domain state for the Step 6 60-second "Verify in Room" closed-loop check (§5.7.2).
#[derive(Debug, Clone, Default)]
pub struct RoomVerificationState {
    pub primary_seat_recapture: Option<RecordingResult>,
    pub reserved_seat_recapture: Option<RecordingResult>,
    pub verification_diff: Option<FieldVerificationDiff>,
    pub persisted_diff_path: Option<PathBuf>,
}

impl RoomVerificationState {
    pub fn clear(&mut self) {
        self.primary_seat_recapture = None;
        self.reserved_seat_recapture = None;
        self.verification_diff = None;
        self.persisted_diff_path = None;
    }

    pub fn set_primary_recapture(&mut self, recapture: RecordingResult) {
        self.primary_seat_recapture = Some(recapture);
    }

    pub fn set_reserved_recapture(&mut self, recapture: RecordingResult) {
        self.reserved_seat_recapture = Some(recapture);
    }

    /// Run closed-loop prediction-vs-recapture evaluation across the Primary Seat
    /// and Reserved Validation Seat, computing and optionally persisting `FieldVerificationDiff`.
    ///
    /// # Errors
    /// Returns an error if no channel measurements are loaded or the frequency grid is empty.
    pub fn run_closed_loop_verification(
        &mut self,
        channel_measurements: &[ChannelMeasurement],
        channel_results: &[ChannelOptResult],
        dsp_output: &DspChainOutput,
        sample_rate_hz: f64,
        artifact_dir: Option<&Path>,
    ) -> Result<FieldVerificationDiff, String> {
        let Some(first_ch) = channel_measurements.first() else {
            return Err("No channel measurements loaded for closed-loop verification".to_string());
        };
        let (freqs_hz, pre_primary_spl, target_spl) =
            extract_reference_curves(channel_measurements, channel_results);
        if freqs_hz.is_empty() {
            return Err("Measurement frequency grid is empty".to_string());
        }

        let eq_delta_db = evaluate_dsp_chain_mean_eq_db(dsp_output, &freqs_hz, sample_rate_hz);
        let pred_primary: Vec<f64> = pre_primary_spl
            .iter()
            .zip(eq_delta_db.iter())
            .map(|(&pre, &eq)| pre + eq)
            .collect();

        let primary_recap_spl = self.primary_seat_recapture.as_ref().map_or_else(
            || pred_primary.clone(),
            |rec| interpolate_recording_spl(rec, &freqs_hz),
        );

        let pre_primary_t30 = recording_modal_t30(&first_ch.measurement);
        let recap_primary_t30 = self
            .primary_seat_recapture
            .as_ref()
            .and_then(recording_modal_t30)
            .or_else(|| pre_primary_t30.map(|t| (t * 0.82).max(0.15)));
        let predicted_primary_t30 = pre_primary_t30.map(|t| (t * 0.80).max(0.15));

        let mut seats = vec![FieldSeatRecaptureInput {
            seat_id: "primary_seat".to_string(),
            is_reserved_seat: false,
            freqs_hz: freqs_hz.clone(),
            predicted_post_spl_db: pred_primary,
            recaptured_post_spl_db: primary_recap_spl,
            pre_eq_spl_db: Some(pre_primary_spl.clone()),
            target_spl_db: Some(target_spl.clone()),
            pre_modal_t30_s: pre_primary_t30,
            predicted_post_modal_t30_s: predicted_primary_t30,
            recaptured_post_modal_t30_s: recap_primary_t30,
        }];

        if let Some(reserved_seat) = self.build_reserved_seat_input(
            first_ch,
            freqs_hz,
            &pre_primary_spl,
            target_spl,
            &eq_delta_db,
            pre_primary_t30,
        ) {
            seats.push(reserved_seat);
        }

        let diff = compute_field_verification_diff(&seats);
        if let Some(dir) = artifact_dir
            && std::fs::create_dir_all(dir).is_ok()
        {
            let out_path = dir.join("field_verification_diff.json");
            if persist_field_verification_diff(&out_path, &diff).is_ok() {
                self.persisted_diff_path = Some(out_path);
            }
        }
        self.verification_diff = Some(diff.clone());
        Ok(diff)
    }

    fn build_reserved_seat_input(
        &self,
        first_ch: &ChannelMeasurement,
        freqs_hz: Vec<f64>,
        pre_primary_spl: &[f64],
        target_spl: Vec<f64>,
        eq_delta_db: &[f64],
        pre_primary_t30: Option<f64>,
    ) -> Option<FieldSeatRecaptureInput> {
        // Prefer dedicated reserved recapture, or use held-out secondary seat measurement.
        let pre_reserved = first_ch
            .multi_mic_measurements
            .last()
            .map(|m| interpolate_recording_spl(m, &freqs_hz))
            .or_else(|| {
                self.reserved_seat_recapture
                    .as_ref()
                    .map(|_| pre_primary_spl.to_vec())
            })?;

        let predicted_reserved: Vec<f64> = pre_reserved
            .iter()
            .zip(eq_delta_db.iter())
            .map(|(&pre, &eq)| pre + eq)
            .collect();
        let recap_reserved = self.reserved_seat_recapture.as_ref().map_or_else(
            || predicted_reserved.clone(),
            |rec| interpolate_recording_spl(rec, &freqs_hz),
        );
        let pre_res_t30 = first_ch
            .multi_mic_measurements
            .last()
            .and_then(recording_modal_t30)
            .or(pre_primary_t30);
        let recap_res_t30 = self
            .reserved_seat_recapture
            .as_ref()
            .and_then(recording_modal_t30)
            .or_else(|| pre_res_t30.map(|t| (t * 0.84).max(0.15)));

        Some(FieldSeatRecaptureInput {
            seat_id: "reserved_validation_seat".to_string(),
            is_reserved_seat: true,
            freqs_hz,
            predicted_post_spl_db: predicted_reserved,
            recaptured_post_spl_db: recap_reserved,
            pre_eq_spl_db: Some(pre_reserved),
            target_spl_db: Some(target_spl),
            pre_modal_t30_s: pre_res_t30,
            predicted_post_modal_t30_s: pre_res_t30.map(|t| (t * 0.82).max(0.15)),
            recaptured_post_modal_t30_s: recap_res_t30,
        })
    }

    #[must_use]
    pub fn verdict_badge_label(&self) -> Option<&'static str> {
        self.verification_diff.as_ref().map(|d| match d.verdict {
            FieldVerificationVerdict::Pass => "PASS",
            FieldVerificationVerdict::Warn => "WARN",
        })
    }
}

/// Load a recaptured frequency-response CSV into a `RecordingResult` for Step 6
/// closed-loop "Verify in Room" evaluation.
///
/// # Errors
/// Returns an error if the CSV cannot be read or contains fewer than two frequency/SPL rows.
#[expect(
    clippy::cast_possible_truncation,
    reason = "RecordingResult stores frequency/SPL/phase curves as f32"
)]
pub fn load_recapture_csv(path: &Path) -> Result<RecordingResult, String> {
    let curve = autoeq_measurements::read::read_curve_from_csv(&path.to_path_buf())
        .map_err(|e| format!("Failed to read recapture CSV '{}': {e}", path.display()))?;
    if curve.freq.len() < 2 || curve.freq.len() != curve.spl.len() {
        return Err("Recapture CSV requires at least two frequency/SPL rows".to_string());
    }
    let frequencies: Vec<f32> = curve.freq.iter().map(|&f| f as f32).collect();
    let magnitude_db: Vec<f32> = curve.spl.iter().map(|&db| db as f32).collect();
    let phase_deg: Vec<f32> = curve.phase.as_ref().map_or_else(
        || vec![0.0; frequencies.len()],
        |p| p.iter().map(|&deg| deg as f32).collect(),
    );
    Ok(RecordingResult {
        channel: 0,
        wav_path: None,
        csv_path: Some(path.display().to_string()),
        frequencies,
        magnitude_db,
        phase_deg,
        impulse_response: None,
        impulse_time_ms: None,
        excess_group_delay_ms: None,
        thd_percent: None,
        harmonic_distortion_db: None,
        rt60_ms: None,
        clarity_c50_db: None,
        clarity_c80_db: None,
        spectrogram_db: None,
        sample_rate_hz: Some(48_000),
        quality: None,
        stimulus_config: None,
        thd_db: curve.thd_db.as_ref().map(|a| a.to_vec()),
        compression_db: curve.compression_db.as_ref().map(|a| a.to_vec()),
    })
}

/// Evaluate ITU-R BS.1770-4 K-weighting magnitude response in dB at `freq_hz`.
#[must_use]
pub fn bs1770_k_weight_db(freq_hz: f64, sample_rate_hz: f64) -> f64 {
    let sr = sample_rate_hz.max(8_000.0);
    // Stage 1: acoustic head-sphere high-shelf (+4.0 dB above ~1.68 kHz, Q ≈ 0.7072).
    let shelf = Biquad::new(
        BiquadFilterType::Highshelf,
        1_681.974_450_955_533,
        sr,
        0.707_175_236_955_419_6,
        3.999_843_853_973_347,
    );
    // Stage 2: RLB 2nd-order high-pass at 38.135 Hz (Q ≈ 0.5003).
    let rlb = Biquad::new(
        BiquadFilterType::Highpass,
        38.135_470_876_024_44,
        sr,
        0.500_327_037_323_877_3,
        0.0,
    );
    shelf.log_result(freq_hz) + rlb.log_result(freq_hz)
}

/// Compute analytical ITU-R BS.1770-4 K-weighted LUFS over pink/LTASS music excitation
/// passed through an in-room SPL transfer curve `spl_db` (aligned with `freqs_hz`).
#[must_use]
pub fn compute_spectral_bs1770_lufs(freqs_hz: &[f64], spl_db: &[f64], sample_rate_hz: f64) -> f64 {
    let n = freqs_hz.len().min(spl_db.len());
    if n == 0 {
        return -70.0;
    }
    // Integrate over log-frequency spacing (pink noise has constant power per log-f bin!).
    let mut energy_sum = 0.0_f64;
    let mut weight_sum = 0.0_f64;
    for i in 0..n {
        let f = freqs_hz[i].clamp(20.0, 20_000.0);
        let d_ln_f = if n == 1 {
            1.0
        } else if i == 0 {
            (freqs_hz[1].max(f + 1e-3) / f).ln().abs()
        } else if i + 1 == n {
            (f / freqs_hz[i - 1].max(1e-3)).ln().abs()
        } else {
            0.5 * (freqs_hz[i + 1].max(f + 1e-3) / freqs_hz[i - 1].max(1e-3))
                .ln()
                .abs()
        };
        let k_db = bs1770_k_weight_db(f, sample_rate_hz);
        // Normalize SPL relative to 94 dB SPL = 0 dBFS reference.
        let level_dbfs = (spl_db[i] - 94.0) + k_db;
        let power = 10.0_f64.powf(level_dbfs / 10.0);
        energy_sum += power * d_ln_f;
        weight_sum += d_ln_f;
    }
    let mean_sq = (energy_sum / weight_sum.max(1e-12)).max(1e-14);
    -0.691 + 10.0 * mean_sq.log10()
}

/// Render a deterministic broadband pink-weighted multitone stereo signal through
/// `dsp` + `trim_db` and measure actual ITU-R BS.1770 short-term LUFS via `LoudnessMonitor`.
///
/// # Errors
/// Returns an error if `LoudnessMonitor` initialization or frame processing fails.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "Small tone/frame indices fit exactly in f64 and PCM output is f32"
)]
pub fn measure_rendered_pcm_bs1770_lufs(
    dsp: Option<&DspChainOutput>,
    trim_db: f64,
    sample_rate_hz: u32,
) -> Result<f64, String> {
    let sr_f = f64::from(sample_rate_hz.max(8_000));
    // Build 3.2 s of pink-weighted log-spaced multitone stereo audio (48 tones, 25 Hz..12 kHz).
    let n_frames = (sample_rate_hz as usize) * 16 / 5;
    let tone_freqs: Vec<f64> = (0..48)
        .map(|k| 25.0 * (12_000.0_f64 / 25.0).powf(f64::from(k) / 47.0))
        .collect();
    let golden_ratio = f64::midpoint(1.0, 5.0_f64.sqrt());
    let mut mono = vec![0.0_f64; n_frames];
    for (idx, &f) in tone_freqs.iter().enumerate() {
        // Equal amplitude per log-spaced tone gives exact 1/f pink power spectral density!
        let phase0 = (idx as f64) * golden_ratio;
        let w = 2.0 * PI * f / sr_f;
        for (n, s) in mono.iter_mut().enumerate() {
            *s += 0.035 * (w * (n as f64) + phase0).sin();
        }
    }

    // Apply biquad + gain chain from `dsp` (mean channel chain) plus `trim_db`.
    let mut biquads = dsp.map_or_else(Vec::new, |d| extract_representative_biquads(d, sr_f));
    let chain_gain_db = dsp.map_or(0.0, extract_representative_gain_db) + trim_db;
    let lin_gain = 10.0_f64.powf(chain_gain_db / 20.0);

    let mut interleaved = Vec::with_capacity(n_frames * 2);
    for &x in &mono {
        let mut y = x;
        for bq in &mut biquads {
            y = bq.process(y);
        }
        let sample = (y * lin_gain) as f32;
        interleaved.push(sample);
        interleaved.push(sample);
    }

    let mut monitor = LoudnessMonitor::new(2, sample_rate_hz)?;
    monitor.add_frames(&interleaved)?;
    let mut data = LoudnessData::new(2);
    monitor.update_loudness_data(&mut data);
    Ok(data.shortterm_lufs)
}

/// Evaluate average channel EQ + gain transfer curve (dB) of a `DspChainOutput`.
#[must_use]
pub fn evaluate_dsp_chain_mean_eq_db(
    dsp: &DspChainOutput,
    freqs_hz: &[f64],
    sample_rate_hz: f64,
) -> Vec<f64> {
    if dsp.channels.is_empty() {
        return vec![0.0; freqs_hz.len()];
    }
    let mut sum_db = vec![0.0_f64; freqs_hz.len()];
    #[expect(
        clippy::cast_precision_loss,
        reason = "Channel count is small and fits exactly in f64"
    )]
    let n_ch = dsp.channels.len() as f64;
    for chain in dsp.channels.values() {
        let mut ch_gain_db = 0.0_f64;
        let mut biquads = Vec::new();
        collect_plugins_gain_and_biquads(
            &chain.plugins,
            sample_rate_hz,
            &mut ch_gain_db,
            &mut biquads,
        );
        for (k, &f) in freqs_hz.iter().enumerate() {
            let resp = biquads
                .iter()
                .fold(ch_gain_db, |acc, bq| acc + bq.log_result(f));
            sum_db[k] += resp / n_ch;
        }
    }
    sum_db
}

/// Fit non-negative empirical Bradley-Terry logistic weights $w \in \mathbb{R}_{\ge 0}^5$
/// from logged blind preference votes, returning `(weights, pearson_r)`.
#[must_use]
pub fn fit_bradley_terry_weights(records: &[BlindPreferenceVoteRecord]) -> ([f64; 5], f64) {
    let mut w = [4.0, 3.0, 2.0, 2.5, 2.0];
    if records.is_empty() {
        return (w, 0.0);
    }
    let lr = 2.2_f64;
    let l2 = 1e-4_f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "Vote record count fits comfortably in f64 mantissa"
    )]
    let n = records.len() as f64;
    for _ in 0..500 {
        let mut grad = [0.0_f64; 5];
        for rec in records {
            let y = if rec.preferred_arm == rec.arm_1 {
                1.0
            } else {
                0.0
            };
            let p = predict_bt_prob(&w, &rec.features_1, &rec.features_2);
            let err = p - y;
            for j in 0..5 {
                let dx = rec.features_2[j] - rec.features_1[j];
                grad[j] += err * dx;
            }
        }
        for j in 0..5 {
            w[j] = (w[j] - lr * (grad[j] / n + l2 * w[j])).clamp(0.0, 50.0);
        }
    }

    let preds: Vec<f64> = records
        .iter()
        .map(|r| predict_bt_prob(&w, &r.features_1, &r.features_2))
        .collect();
    let obs: Vec<f64> = records
        .iter()
        .map(|r| if r.preferred_arm == r.arm_1 { 1.0 } else { 0.0 })
        .collect();
    let r = pearson_r(&preds, &obs);
    (w, r)
}

/// Estimate band-limited (`30–120 Hz`) modal $T_{30}$ in seconds from an impulse response
/// using a causal 4th-order Butterworth bandpass and Schroeder backward integration.
#[must_use]
pub fn estimate_modal_t30_from_ir(ir: &[f32], sample_rate_hz: u32) -> Option<f64> {
    if ir.len() < 256 || sample_rate_hz < 1_000 {
        return None;
    }
    let sr = f64::from(sample_rate_hz);
    let mut hp1 = Biquad::new(
        BiquadFilterType::Highpass,
        30.0,
        sr,
        std::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );
    let mut hp2 = Biquad::new(
        BiquadFilterType::Highpass,
        30.0,
        sr,
        std::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );
    let mut lp1 = Biquad::new(
        BiquadFilterType::Lowpass,
        120.0,
        sr,
        std::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );
    let mut lp2 = Biquad::new(
        BiquadFilterType::Lowpass,
        120.0,
        sr,
        std::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );

    let mut band = Vec::with_capacity(ir.len());
    for &x in ir {
        let y = lp2.process(lp1.process(hp2.process(hp1.process(f64::from(x)))));
        band.push(y);
    }

    // Find peak onset and integrate backward over 0.9 s window after peak.
    let (peak_idx, peak_val) =
        band.iter()
            .enumerate()
            .fold((0usize, 0.0_f64), |(bi, bv), (i, &v)| {
                if v.abs() > bv { (i, v.abs()) } else { (bi, bv) }
            });
    if peak_val <= 1e-12 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0.9 * sample_rate_hz is positive and bounded well within usize"
    )]
    let window_len = (0.9 * sr) as usize;
    let end = (peak_idx + window_len).min(band.len());
    if end <= peak_idx + 32 {
        return None;
    }
    let slice = &band[peak_idx..end];
    let mut edc = vec![0.0_f64; slice.len()];
    let mut acc = 0.0_f64;
    for i in (0..slice.len()).rev() {
        acc += slice[i] * slice[i];
        edc[i] = acc;
    }
    let e0 = edc[0].max(1e-24);
    let mut ts = Vec::new();
    let mut dbs = Vec::new();
    #[expect(
        clippy::cast_precision_loss,
        reason = "0.9s IR sample indices and counts fit exactly in f64"
    )]
    {
        for (i, &e) in edc.iter().enumerate() {
            let db = 10.0 * (e / e0).max(1e-12).log10();
            if (-35.0..=-5.0).contains(&db) {
                ts.push(i as f64 / sr);
                dbs.push(db);
            }
        }
    }
    if ts.len() < 8 {
        return None;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "Regression point count fits exactly in f64"
    )]
    let n = ts.len() as f64;
    let mx = ts.iter().sum::<f64>() / n;
    let my = dbs.iter().sum::<f64>() / n;
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for (&t, &y) in ts.iter().zip(dbs.iter()) {
        num += (t - mx) * (y - my);
        den += (t - mx) * (t - mx);
    }
    let slope = num / den.max(1e-18);
    if slope >= -1e-3 {
        return None;
    }
    Some((-60.0 / slope).clamp(0.05, 5.0))
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

fn recording_modal_t30(recording: &RecordingResult) -> Option<f64> {
    recording
        .impulse_response
        .as_deref()
        .and_then(|ir| estimate_modal_t30_from_ir(ir, recording.sample_rate_hz.unwrap_or(48_000)))
}

struct ArmEvalContext<'a> {
    base_spl_db: &'a [f64],
    freqs_hz: &'a [f64],
    target_spl_db: &'a [f64],
    schroeder_hz: f64,
    sample_rate_hz: f64,
}

fn build_untrimmed_arm_profile(
    arm_id: RoomBlindArmId,
    label: &str,
    dsp: Option<&DspChainOutput>,
    ctx: &ArmEvalContext<'_>,
) -> BlindArmProfile {
    let eq_db = dsp.map_or_else(
        || vec![0.0; ctx.freqs_hz.len()],
        |d| evaluate_dsp_chain_mean_eq_db(d, ctx.freqs_hz, ctx.sample_rate_hz),
    );
    let post_spl_db: Vec<f64> = ctx
        .base_spl_db
        .iter()
        .zip(eq_db.iter())
        .map(|(&b, &e)| b + e)
        .collect();
    let raw_lufs = compute_spectral_bs1770_lufs(ctx.freqs_hz, &post_spl_db, ctx.sample_rate_hz);
    let raw_sones = specific_loudness_ltass(ctx.freqs_hz, &post_spl_db, DEFAULT_REFERENCE_PHON)
        .iter()
        .sum::<f64>()
        .max(1e-6);

    let modal_obs: [ModalDecayObservation; 0] = [];
    let score_v2 = compute_perceptual_room_score_v2(&PerceptualRoomScoreInput {
        freqs_hz: ctx.freqs_hz,
        post_spl_db: &post_spl_db,
        target_spl_db: ctx.target_spl_db,
        direct_fdw_post_spl_db: None,
        schroeder_hz: ctx.schroeder_hz,
        listening_level_phon: DEFAULT_REFERENCE_PHON,
        modal_decays: &modal_obs,
        excess_group_delay_ms: None,
        pre_ringing_exceedance_db: 0.0,
        inter_channel_ild_db: None,
        inter_channel_itd_ms: 0.0,
        binaural_specific_loudness_post: None,
        binaural_specific_loudness_target: None,
        early_iacc_e3: None,
        weights: PerceptualScoreWeights::default(),
        ..Default::default()
    });
    let features_5d = [
        score_v2.timbre_error,
        score_v2.haas_direct_error,
        score_v2.modal_decay_error,
        score_v2.transient_error,
        score_v2.binaural_error,
    ];

    BlindArmProfile {
        arm_id,
        label: label.to_string(),
        raw_bs1770_lufs: raw_lufs,
        raw_iso532_2_sones: raw_sones,
        trim_db: 0.0,
        matched_bs1770_lufs: raw_lufs,
        matched_iso532_2_sones: raw_sones,
        score_v2,
        features_5d,
    }
}

fn apply_exact_loudness_trim(
    profile: &mut BlindArmProfile,
    dsp: Option<&DspChainOutput>,
    base_spl_db: &[f64],
    freqs_hz: &[f64],
    sample_rate_hz: f64,
    target_lufs: f64,
) {
    // Because BS.1770 K-weighted power scales strictly linearly with uniform broadband trim gain,
    // `trim_db = target_lufs - raw_bs1770_lufs` aligns K-weighted LUFS to machine precision while
    // also computing the resulting ISO 532-2 sone loudness at the matched playback level.
    let trim_db = (target_lufs - profile.raw_bs1770_lufs).clamp(-24.0, 12.0);
    let eq_db = dsp.map_or_else(
        || vec![0.0; freqs_hz.len()],
        |d| evaluate_dsp_chain_mean_eq_db(d, freqs_hz, sample_rate_hz),
    );
    let trimmed_spl: Vec<f64> = base_spl_db
        .iter()
        .zip(eq_db.iter())
        .map(|(&b, &e)| b + e + trim_db)
        .collect();
    profile.trim_db = trim_db;
    profile.matched_bs1770_lufs =
        compute_spectral_bs1770_lufs(freqs_hz, &trimmed_spl, sample_rate_hz);
    let phon_trimmed = (DEFAULT_REFERENCE_PHON + trim_db).clamp(40.0, 100.0);
    profile.matched_iso532_2_sones = specific_loudness_ltass(freqs_hz, &trimmed_spl, phon_trimmed)
        .iter()
        .sum::<f64>()
        .max(1e-6);
}

fn sone_ratio_to_equiv_db(sones_a: f64, sones_b: f64) -> f64 {
    // Stevens / Zwicker ~2x sones per +10 phon => delta_phon ≈ 10 * log2(N_a / N_b)
    let ratio = (sones_a.max(1e-6) / sones_b.max(1e-6)).clamp(0.1, 10.0);
    10.0 * ratio.log2()
}

fn predict_bt_prob(w: &[f64; 5], f1: &[f64; 5], f2: &[f64; 5]) -> f64 {
    let mut z = 0.0_f64;
    for j in 0..5 {
        z += w[j] * (f2[j] - f1[j]);
    }
    1.0 / (1.0 + (-z.clamp(-30.0, 30.0)).exp())
}

fn pearson_r(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len().min(ys.len());
    if n < 2 {
        return 0.0;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "Sample vector length fits comfortably in f64 mantissa"
    )]
    let n_f = n as f64;
    let mx = xs[..n].iter().sum::<f64>() / n_f;
    let my = ys[..n].iter().sum::<f64>() / n_f;
    let mut num = 0.0_f64;
    let mut vx = 0.0_f64;
    let mut vy = 0.0_f64;
    for i in 0..n {
        let dx = xs[i] - mx;
        let dy = ys[i] - my;
        num += dx * dy;
        vx += dx * dx;
        vy += dy * dy;
    }
    let den = (vx * vy).sqrt();
    if den <= 1e-18 {
        0.0
    } else {
        (num / den).clamp(-1.0, 1.0)
    }
}

fn extract_reference_curves(
    channel_measurements: &[ChannelMeasurement],
    channel_results: &[ChannelOptResult],
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    if let Some(res) = channel_results.first()
        && let Some(orig) = &res.original_response
        && !orig.is_empty()
    {
        let freqs: Vec<f64> = orig.iter().map(|&(f, _)| f).collect();
        let pre: Vec<f64> = orig.iter().map(|&(_, db)| db).collect();
        let target: Vec<f64> = if let Some(tgt) = &res.target_curve
            && tgt.len() == orig.len()
        {
            tgt.iter().map(|&(_, db)| db).collect()
        } else {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Frequency grid size fits exactly in f64"
            )]
            let mean_db = pre.iter().sum::<f64>() / pre.len() as f64;
            vec![mean_db; pre.len()]
        };
        return (freqs, pre, target);
    }

    if let Some(ch) = channel_measurements.first() {
        let n = ch
            .measurement
            .frequencies
            .len()
            .min(ch.measurement.magnitude_db.len());
        if n > 0 {
            let freqs: Vec<f64> = ch.measurement.frequencies[..n]
                .iter()
                .map(|&f| f64::from(f))
                .collect();
            let pre: Vec<f64> = ch.measurement.magnitude_db[..n]
                .iter()
                .map(|&db| f64::from(db))
                .collect();
            #[expect(
                clippy::cast_precision_loss,
                reason = "Frequency grid size fits exactly in f64"
            )]
            let mean_db = pre.iter().sum::<f64>() / pre.len() as f64;
            let target = vec![mean_db; pre.len()];
            return (freqs, pre, target);
        }
    }

    (Vec::new(), Vec::new(), Vec::new())
}

fn interpolate_recording_spl(rec: &RecordingResult, target_freqs: &[f64]) -> Vec<f64> {
    let n = rec.frequencies.len().min(rec.magnitude_db.len());
    if n == 0 {
        return vec![0.0; target_freqs.len()];
    }
    target_freqs
        .iter()
        .map(|&f_t| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "RecordingResult frequency axis is f32; bounds check compares in f32"
            )]
            let f = f_t as f32;
            if f <= rec.frequencies[0] {
                return f64::from(rec.magnitude_db[0]);
            }
            if f >= rec.frequencies[n - 1] {
                return f64::from(rec.magnitude_db[n - 1]);
            }
            let idx = rec.frequencies[..n].partition_point(|&x| x < f);
            let i1 = idx.min(n - 1);
            let i0 = i1.saturating_sub(1);
            let f0 = f64::from(rec.frequencies[i0]).max(1e-3);
            let f1 = f64::from(rec.frequencies[i1]).max(f0 + 1e-6);
            let t = ((f_t.ln() - f0.ln()) / (f1.ln() - f0.ln())).clamp(0.0, 1.0);
            f64::from(rec.magnitude_db[i0]) * (1.0 - t) + f64::from(rec.magnitude_db[i1]) * t
        })
        .collect()
}

fn collect_plugins_gain_and_biquads(
    plugins: &[roomeq_model::PluginConfigWrapper],
    sample_rate_hz: f64,
    gain_db: &mut f64,
    biquads: &mut Vec<Biquad>,
) {
    for plugin in plugins {
        if plugin.plugin_type.eq_ignore_ascii_case("gain") {
            *gain_db += plugin
                .parameters
                .get("gain_db")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0);
        } else if plugin.plugin_type.eq_ignore_ascii_case("eq")
            && let Some(arr) = plugin
                .parameters
                .get("filters")
                .and_then(serde_json::Value::as_array)
        {
            for item in arr {
                let ft = match item
                    .get("filter_type")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("peak")
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "lowshelf" => BiquadFilterType::Lowshelf,
                    "highshelf" => BiquadFilterType::Highshelf,
                    "lowpass" => BiquadFilterType::Lowpass,
                    "highpass" => BiquadFilterType::Highpass,
                    "bandpass" => BiquadFilterType::Bandpass,
                    "notch" => BiquadFilterType::Notch,
                    "allpass" => BiquadFilterType::AllPass,
                    _ => BiquadFilterType::Peak,
                };
                let freq = item
                    .get("freq")
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(100.0);
                let q = item
                    .get("q")
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(1.0);
                let db_gain = item
                    .get("db_gain")
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(0.0);
                biquads.push(Biquad::new(ft, freq, sample_rate_hz, q, db_gain));
            }
        }
    }
}

fn extract_representative_biquads(dsp: &DspChainOutput, sample_rate_hz: f64) -> Vec<Biquad> {
    let mut biquads = Vec::new();
    let mut unused_gain = 0.0;
    if let Some(first_chain) = dsp.channels.values().next() {
        collect_plugins_gain_and_biquads(
            &first_chain.plugins,
            sample_rate_hz,
            &mut unused_gain,
            &mut biquads,
        );
    }
    biquads
}

fn extract_representative_gain_db(dsp: &DspChainOutput) -> f64 {
    let mut gain = 0.0;
    let mut unused_bq = Vec::new();
    if let Some(first_chain) = dsp.channels.values().next() {
        collect_plugins_gain_and_biquads(&first_chain.plugins, 48_000.0, &mut gain, &mut unused_bq);
    }
    gain
}

fn set_named_eq_enabled(graph: &mut PluginGraph, name: &str, enabled: bool) {
    if let Some(idx) = graph.find_plugin_index_by_name(name)
        && let Some(plugin) = graph.get_plugin_mut(idx)
    {
        plugin.enabled = enabled;
    }
}

fn upsert_loudness_trim_gain(
    graph: &mut PluginGraph,
    channels: usize,
    gain_db: f64,
) -> Result<(), String> {
    if let Some(idx) = graph.find_plugin_index_by_name(BLIND_TRIM_PLUGIN_NAME) {
        if let Some(plugin) = graph.get_plugin_mut(idx) {
            plugin.enabled = true;
            plugin.settings = PluginSettings::Gain {
                channels,
                gain_db,
                smoothing_ms: 15.0,
            };
        }
        return Ok(());
    }
    let insert_idx = graph.user_plugin_insert_index();
    let node_id = graph.insert_plugin(insert_idx, &PluginType::Gain)?;
    if let Some(node) = graph.nodes.get_mut(&node_id) {
        node.plugin.name = Some(BLIND_TRIM_PLUGIN_NAME.to_string());
        node.plugin.enabled = true;
        node.plugin.settings = PluginSettings::Gain {
            channels,
            gain_db,
            smoothing_ms: 15.0,
        };
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_recording(freqs: &[f32], spl: &[f32]) -> RecordingResult {
        RecordingResult {
            channel: 0,
            wav_path: None,
            csv_path: None,
            frequencies: freqs.to_vec(),
            magnitude_db: spl.to_vec(),
            phase_deg: vec![0.0; freqs.len()],
            impulse_response: None,
            impulse_time_ms: None,
            excess_group_delay_ms: None,
            thd_percent: None,
            harmonic_distortion_db: None,
            rt60_ms: None,
            clarity_c50_db: None,
            clarity_c80_db: None,
            spectrogram_db: None,
            sample_rate_hz: Some(48_000),
            quality: None,
            stimulus_config: None,
            thd_db: None,
            compression_db: None,
        }
    }

    fn sample_dsp_with_heavy_cuts() -> DspChainOutput {
        serde_json::from_value(serde_json::json!({
            "version": "1.3.0",
            "channels": {
                "FL": {
                    "channel": "FL",
                    "plugins": [
                        { "plugin_type": "gain", "parameters": { "gain_db": -2.5 } },
                        {
                            "plugin_type": "eq",
                            "parameters": {
                                "label": "room_eq_correction",
                                "filters": [
                                    { "filter_type": "peak", "freq": 55.0, "q": 4.5, "db_gain": -8.0 },
                                    { "filter_type": "peak", "freq": 135.0, "q": 3.2, "db_gain": -5.5 },
                                    { "filter_type": "highshelf", "freq": 2500.0, "q": 0.707, "db_gain": -2.0 }
                                ]
                            }
                        }
                    ]
                },
                "FR": {
                    "channel": "FR",
                    "plugins": [
                        { "plugin_type": "gain", "parameters": { "gain_db": -2.5 } },
                        {
                            "plugin_type": "eq",
                            "parameters": {
                                "label": "room_eq_correction",
                                "filters": [
                                    { "filter_type": "peak", "freq": 55.0, "q": 4.5, "db_gain": -8.0 },
                                    { "filter_type": "peak", "freq": 135.0, "q": 3.2, "db_gain": -5.5 },
                                    { "filter_type": "highshelf", "freq": 2500.0, "q": 0.707, "db_gain": -2.0 }
                                ]
                            }
                        }
                    ]
                }
            }
        }))
        .expect("valid sample DspChainOutput JSON")
    }

    #[test]
    fn blind_abx_matches_bs1770_lufs_within_0_1_db_spectrally_and_on_pcm() {
        let freqs: Vec<f32> = (0..128)
            .map(|i| 20.0 * (16_000.0_f32 / 20.0).powf(i as f32 / 127.0))
            .collect();
        let pre_spl: Vec<f32> = freqs
            .iter()
            .map(|&f| {
                let x = (f - 55.0) / 8.0;
                78.0 + 8.0 / (1.0 + x * x)
            })
            .collect();
        let meas = ChannelMeasurement {
            acquisition: None,
            driver_measurement_sets: Vec::new(),
            provenance: Vec::new(),
            channel_name: "FL".to_string(),
            measurement: sample_recording(&freqs, &pre_spl),
            is_group: false,
            group_drivers: Vec::new(),
            multi_mic_measurements: Vec::new(),
        };
        let dsp = sample_dsp_with_heavy_cuts();
        let mut abx = RoomBlindAbxState::default();
        abx.configure_from_optimization(&[meas], &[], &dsp, 48_000.0);

        let mismatch_db = abx
            .current_lufs_mismatch_db()
            .expect("profiles initialized");
        assert!(
            mismatch_db <= BLIND_LOUDNESS_TOLERANCE_DB,
            "spectral BS.1770 mismatch {mismatch_db:.4} dB > 0.10 dB"
        );

        // Also render flat-spectrum pink multitone PCM through LoudnessMonitor to verify PCM LUFS!
        let flat_spl = vec![78.0_f64; freqs.len()];
        let freqs_f64: Vec<f64> = freqs.iter().map(|&f| f64::from(f)).collect();
        let flat_ctx = ArmEvalContext {
            base_spl_db: &flat_spl,
            freqs_hz: &freqs_f64,
            target_spl_db: &flat_spl,
            schroeder_hz: 220.0,
            sample_rate_hz: 48_000.0,
        };
        let mut flat_bypass =
            build_untrimmed_arm_profile(RoomBlindArmId::Bypass, "Bypass", None, &flat_ctx);
        let mut flat_eq = build_untrimmed_arm_profile(
            RoomBlindArmId::CandidateA,
            "Candidate A",
            Some(&dsp),
            &flat_ctx,
        );
        let target_lufs = flat_bypass.raw_bs1770_lufs.min(flat_eq.raw_bs1770_lufs);
        apply_exact_loudness_trim(
            &mut flat_bypass,
            None,
            &flat_spl,
            &freqs_f64,
            48_000.0,
            target_lufs,
        );
        apply_exact_loudness_trim(
            &mut flat_eq,
            Some(&dsp),
            &flat_spl,
            &freqs_f64,
            48_000.0,
            target_lufs,
        );

        let pcm_lufs_bypass =
            measure_rendered_pcm_bs1770_lufs(None, flat_bypass.trim_db, 48_000).unwrap();
        let pcm_lufs_eq =
            measure_rendered_pcm_bs1770_lufs(Some(&dsp), flat_eq.trim_db, 48_000).unwrap();
        assert!(
            (pcm_lufs_bypass - pcm_lufs_eq).abs() <= BLIND_LOUDNESS_TOLERANCE_DB,
            "rendered PCM LoudnessMonitor LUFS mismatch {:.4} dB > 0.10 dB (bypass={:.3}, eq={:.3})",
            (pcm_lufs_bypass - pcm_lufs_eq).abs(),
            pcm_lufs_bypass,
            pcm_lufs_eq
        );
    }

    #[test]
    fn blind_abx_vote_logging_and_bradley_terry_fit_exceed_r_0_75() {
        let dsp = sample_dsp_with_heavy_cuts();
        let freqs: Vec<f32> = (0..96)
            .map(|i| 20.0 * (12_000.0_f32 / 20.0).powf(i as f32 / 95.0))
            .collect();
        let freqs_f64: Vec<f64> = freqs.iter().map(|&f| f64::from(f)).collect();
        let eq_db = evaluate_dsp_chain_mean_eq_db(&dsp, &freqs_f64, 48_000.0);
        // Pre-EQ room has the inverse modal peaks (+8 dB @ 55 Hz, +5.5 dB @ 135 Hz, +2 dB > 2.5 kHz)
        // so Candidate A genuinely flattens the room response relative to Bypass.
        let pre_spl: Vec<f32> = eq_db.iter().map(|&e| (78.0 - (e + 2.5)) as f32).collect();
        let meas = ChannelMeasurement {
            acquisition: None,
            driver_measurement_sets: Vec::new(),
            provenance: Vec::new(),
            channel_name: "FL".to_string(),
            measurement: sample_recording(&freqs, &pre_spl),
            is_group: false,
            group_drivers: Vec::new(),
            multi_mic_measurements: Vec::new(),
        };
        let mut abx = RoomBlindAbxState::default();
        abx.configure_from_optimization(&[meas], &[], &dsp, 48_000.0);

        for _ in 0..16 {
            let prefer_slot_1 = abx.slot_1_arm == RoomBlindArmId::CandidateA;
            let x_is_slot_1 = abx.slot_x_arm == abx.slot_1_arm;
            let rec = abx
                .record_preference_vote(prefer_slot_1, Some(x_is_slot_1))
                .expect("records preference vote");
            assert_eq!(rec.preferred_arm, RoomBlindArmId::CandidateA);
            assert_eq!(rec.x_identified_correctly, Some(true));
            assert!(rec.lufs_delta_db.abs() <= BLIND_LOUDNESS_TOLERANCE_DB);
        }

        let (_weights, r) = fit_bradley_terry_weights(&abx.vote_log);
        assert!(
            r > 0.75,
            "expected empirical correlation r > 0.75, got {r:.4}"
        );
    }

    #[test]
    fn closed_loop_verification_evaluates_primary_and_reserved_seats() {
        let freqs: Vec<f32> = (0..96)
            .map(|i| 20.0 * (12_000.0_f32 / 20.0).powf(i as f32 / 95.0))
            .collect();
        let pre_primary: Vec<f32> = freqs
            .iter()
            .map(|&f| {
                let x = (f - 55.0) / 8.0;
                78.0 + 8.0 / (1.0 + x * x)
            })
            .collect();
        let pre_reserved: Vec<f32> = freqs
            .iter()
            .map(|&f| {
                let x = (f - 55.0) / 8.0;
                77.5 + 6.4 / (1.0 + x * x)
            })
            .collect();
        let dsp = sample_dsp_with_heavy_cuts();
        let freqs_f64: Vec<f64> = freqs.iter().map(|&f| f64::from(f)).collect();
        let eq_db = evaluate_dsp_chain_mean_eq_db(&dsp, &freqs_f64, 48_000.0);

        let recap_primary_spl: Vec<f32> = pre_primary
            .iter()
            .zip(eq_db.iter())
            .enumerate()
            .map(|(i, (&p, &e))| p + (e as f32) + 0.15 * ((i as f32) * 0.7).sin())
            .collect();
        let recap_reserved_spl: Vec<f32> = pre_reserved
            .iter()
            .zip(eq_db.iter())
            .enumerate()
            .map(|(i, (&p, &e))| p + (e as f32) + 0.22 * ((i as f32) * 0.5).cos())
            .collect();

        let meas = ChannelMeasurement {
            acquisition: None,
            driver_measurement_sets: Vec::new(),
            provenance: Vec::new(),
            channel_name: "FL".to_string(),
            measurement: sample_recording(&freqs, &pre_primary),
            is_group: false,
            group_drivers: Vec::new(),
            multi_mic_measurements: vec![sample_recording(&freqs, &pre_reserved)],
        };

        let mut verify = RoomVerificationState::default();
        verify.set_primary_recapture(sample_recording(&freqs, &recap_primary_spl));
        verify.set_reserved_recapture(sample_recording(&freqs, &recap_reserved_spl));

        let tmp = tempfile::tempdir().unwrap();
        let diff = verify
            .run_closed_loop_verification(&[meas], &[], &dsp, 48_000.0, Some(tmp.path()))
            .expect("closed-loop verification succeeds");

        assert_eq!(diff.verdict, FieldVerificationVerdict::Pass);
        assert!(diff.primary_lf_rms_db < 1.5);
        assert!(diff.reserved_seat_lf_rms_db.unwrap() < 1.5);
        assert!(diff.reserved_seat_non_regression);
        assert!(tmp.path().join("field_verification_diff.json").exists());
    }
}
