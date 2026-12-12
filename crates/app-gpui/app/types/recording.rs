// ============================================================================
// Recording Screen Types
// ============================================================================
//
// Domain types are shared via the player crate. UI-specific state stays here.

use sotf_audio_player::ui_models::recording::RecordingScreenModel;
use std::ops::{Deref, DerefMut};

// Re-export shared domain types from player crate
pub use sotf_audio_player::recording_types::{
    BassAnchorCaptureState, BassAnchorCaptureStatus, ChannelMapping, ChannelRecording,
    ChannelRecordingState, CtcMatrixExportStrategy, PlaybackDeviceConfig, PlotSmoothing,
    ProbeCaptureState, ProbeCaptureStatus, RecordingDeviceConfig, RecordingResult,
    RecordingSignalType, RecordingStep, RoomDimensionUnit, SpeakerConfiguration,
    SplCalibrationCaptureState, SplCalibrationCaptureStatus, TransferMatrixLoopbackRecording,
};

/// Explicit physical routing for one imported source, bound to the selected devices.
#[derive(Debug, Clone, Default)]
pub struct ImportedRetakeRoute {
    pub output_device: (String, String),
    pub input_device: (String, String),
    pub input_channels: Vec<usize>,
    pub output_channel: Option<usize>,
    pub microphone_slot: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct PendingFieldRetake {
    pub request: sotf_report_host::FieldRetakeRequest,
    pub registry: sotf_report_host::retake::RetakeContext,
    pub index: usize,
    pub graph_path: std::path::PathBuf,
    pub report_path: std::path::PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFieldRegistration {
    pub request: sotf_report_host::FieldRetakeRequest,
    pub graph_path: std::path::PathBuf,
    pub report_path: std::path::PathBuf,
}

/// Complete recording screen state. Holds only GPUI-specific view state;
/// all domain state lives in the embedded [`RecordingScreenModel`].
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent UI options and status flags retain their existing state schema"
)]
pub struct RecordingState {
    /// Shared, UI-agnostic Recording wizard domain model.
    pub model: RecordingScreenModel,
    pub capture_inputs: Option<serde_json::Value>,
    /// Original topology and anchored references retained for imported-session saves.
    pub imported_session: Option<sotf_audio_player::recording_types::RecordingImport>,
    pub imported_retake_routes: std::collections::HashMap<usize, ImportedRetakeRoute>,
    pub pending_field_retake: Option<PendingFieldRetake>,
    pub pending_field_registration: Option<PendingFieldRegistration>,
    pub imported_route_dropdown: Option<(usize, bool)>,
    pub imported_route_highlight: Option<usize>,
    pub take_review: sotf_audio_player::ui_models::take_review::TakeReviewState,
    /// The user asked to edit acquisition settings while completed takes exist.
    /// Keep the warning visible until they enter settings or cancel.
    pub config_change_confirmation_pending: bool,

    // === UI State ===
    pub playback_device_dropdown_open: bool,
    pub recording_device_dropdown_open: bool,
    pub playback_sample_rate_dropdown_open: bool,
    pub recording_sample_rate_dropdown_open: bool,
    pub speaker_config_dropdown_open: bool,
    pub signal_type_dropdown_open: bool,
    pub duration_dropdown_open: bool,
    /// Track which channel name dropdown is open (by channel index)
    pub channel_name_dropdown_open: Option<usize>,
    /// Track which speaker mode dropdown is open (by speaker index)
    pub speaker_mode_dropdown_open: Option<usize>,
    /// Expanded accordion sections in config step
    pub config_accordion_expanded: Vec<gpui::SharedString>,

    /// Channel selector dropdown open
    pub plot_channel_dropdown_open: bool,
    /// Smoothing selector dropdown open
    pub plot_smoothing_dropdown_open: bool,

    /// Index of the channel-speaker row whose autocomplete suggestions
    /// are currently visible, or `None` when no dropdown is open.
    pub channel_speaker_autocomplete_open: Option<usize>,
    /// Semantic severity for the user-visible recording status.  Display
    /// text is translated independently, so it must never determine this.
    pub status_severity: RecordingStatusSeverity,
    /// Live level meter shared with the capture callback while a take
    /// records; `None` between takes.
    pub live_level_meter:
        Option<std::sync::Arc<sotf_audio_player::signal_recorder::CaptureLevelMeter>>,
    /// Latest polled level snapshot for the live meter bar.
    pub live_level: Option<sotf_audio_player::signal_recorder::CaptureLevelSnapshot>,
    /// Final level snapshot of the last finished take; drives the
    /// microphone-gain guidance until the next take starts.
    pub last_take_level: Option<sotf_audio_player::signal_recorder::CaptureLevelSnapshot>,
    /// Debug-only deterministic capture source. It configures the environment
    /// for a UI test; results are produced only after the visible Capture
    /// action is invoked.
    #[cfg(feature = "dev-api")]
    pub qa_fake_capture: Option<QaFakeCapture>,
    // NOTE: `capture_generation` / `is_current_capture` live on the shared
    // `RecordingScreenModel` (reached via Deref) so the TUI can use the same
    // stale-completion guard.
}

#[cfg(feature = "dev-api")]
#[derive(Debug, Clone)]
pub struct QaFakeCapture {
    pub points: usize,
    pub profile: QaFakeCaptureProfile,
    /// A one-shot deterministic failure injected after the visible Capture
    /// action. Taking it on the first attempt makes Retry exercise the same
    /// UI control and then succeed.
    pub fault: Option<QaFakeCaptureFault>,
}

/// Signal profile used by the dev-only emulated recording backend.
#[cfg(feature = "dev-api")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum QaFakeCaptureProfile {
    #[default]
    Clean,
    HighThd,
    LowSnr,
    UnknownEvidence,
    Clipping,
}

#[cfg(feature = "dev-api")]
impl QaFakeCaptureProfile {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "clean" => Some(Self::Clean),
            "high-thd" => Some(Self::HighThd),
            "low-snr" => Some(Self::LowSnr),
            "unknown-evidence" => Some(Self::UnknownEvidence),
            "clipping" => Some(Self::Clipping),
            _ => None,
        }
    }
}

/// Failure modes that the dev-only recording fixture can reproduce.
#[cfg(feature = "dev-api")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QaFakeCaptureFault {
    DeviceLost,
    Clipping,
    IoFailure,
}

#[cfg(feature = "dev-api")]
impl QaFakeCaptureFault {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "device-loss" => Some(Self::DeviceLost),
            "clipping" => Some(Self::Clipping),
            "io-failure" => Some(Self::IoFailure),
            _ => None,
        }
    }

    #[must_use]
    pub const fn status_message(self) -> &'static str {
        match self {
            Self::DeviceLost => "Recording error: capture device was disconnected",
            Self::Clipping => "Recording error: input clipped during capture",
            Self::IoFailure => "Recording error: unable to write capture data",
        }
    }
}

/// Severity associated with a recording workflow status message.
///
/// This deliberately lives in the GPUI wrapper rather than the shared player
/// model: it is presentation metadata, not recording-domain state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RecordingStatusSeverity {
    #[default]
    Idle,
    Working,
    Success,
    Warning,
    Error,
}

impl Default for RecordingState {
    fn default() -> Self {
        let (recording_base_directory, recording_directory) =
            crate::app::config::default_recording_paths();

        Self {
            capture_inputs: None,
            imported_session: None,
            imported_retake_routes: std::collections::HashMap::default(),
            pending_field_retake: None,
            pending_field_registration: None,
            imported_route_dropdown: None,
            imported_route_highlight: None,
            take_review: sotf_audio_player::ui_models::take_review::TakeReviewState::default(),
            config_change_confirmation_pending: false,
            model: RecordingScreenModel {
                recording_base_directory,
                recording_directory,
                ..Default::default()
            },
            playback_device_dropdown_open: false,
            recording_device_dropdown_open: false,
            playback_sample_rate_dropdown_open: false,
            recording_sample_rate_dropdown_open: false,
            speaker_config_dropdown_open: false,
            signal_type_dropdown_open: false,
            duration_dropdown_open: false,
            channel_name_dropdown_open: None,
            speaker_mode_dropdown_open: None,
            config_accordion_expanded: vec!["playback".into(), "output_dir".into()],
            plot_channel_dropdown_open: false,
            plot_smoothing_dropdown_open: false,
            channel_speaker_autocomplete_open: None,
            status_severity: RecordingStatusSeverity::Idle,
            live_level_meter: None,
            live_level: None,
            last_take_level: None,
            #[cfg(feature = "dev-api")]
            qa_fake_capture: None,
        }
    }
}

impl RecordingState {
    #[must_use]
    pub fn metadata_channel_names(&self) -> Vec<String> {
        if let Some(imported) = &self.imported_session {
            imported
                .channels
                .iter()
                .map(|channel| channel.channel_name.clone())
                .collect()
        } else {
            self.playback_config
                .channel_mappings
                .iter()
                .map(|mapping| mapping.group_name.clone())
                .collect()
        }
    }

    pub fn sync_channel_speakers_length(&mut self) {
        let count = self.metadata_channel_names().len();
        self.model.channel_speakers.resize(count, String::new());
    }

    pub fn select_imported_route(&mut self, index: usize, output: bool, channel: usize) {
        let output_device = (
            self.playback_config.device_id.clone(),
            self.playback_config.device_name.clone(),
        );
        let input_device = (
            self.recording_config.device_id.clone(),
            self.recording_config.device_name.clone(),
        );
        let input_channels = self.recording_config.channel_mappings.clone();
        let route = self.imported_retake_routes.entry(index).or_default();
        if route.output_device != output_device
            || route.input_device != input_device
            || route.input_channels != input_channels
        {
            *route = ImportedRetakeRoute {
                output_device,
                input_device,
                input_channels,
                ..Default::default()
            };
        }
        if output {
            route.output_channel = Some(channel);
        } else {
            route.microphone_slot = Some(channel);
        }
        self.imported_route_dropdown = None;
        self.imported_route_highlight = None;
    }

    #[must_use]
    pub fn imported_route(&self, index: usize) -> Option<&ImportedRetakeRoute> {
        let route = self.imported_retake_routes.get(&index)?;
        (route.output_device.0 == self.playback_config.device_id
            && route.output_device.1 == self.playback_config.device_name
            && route.input_device.0 == self.recording_config.device_id
            && route.input_device.1 == self.recording_config.device_name
            && route.input_channels == self.recording_config.channel_mappings)
            .then_some(route)
    }

    #[must_use]
    pub fn validated_imported_route(
        &self,
        index: usize,
        outputs: usize,
        inputs: usize,
    ) -> Option<(u16, usize)> {
        self.channel_recordings
            .get(index)?
            .imported_source
            .as_ref()?;
        self.imported_session.as_ref()?;
        let route = self.imported_route(index)?;
        let output = route.output_channel?;
        let microphone = route.microphone_slot?;
        let input = *self.recording_config.channel_mappings.get(microphone)?;
        if output >= outputs || input >= inputs || microphone >= self.recording_config.num_channels
        {
            return None;
        }
        Some((u16::try_from(output).ok()?, microphone))
    }

    #[must_use]
    pub fn capture_take_indices(&self, index: usize) -> Vec<usize> {
        let Some(selected) = self.channel_recordings.get(index) else {
            return Vec::new();
        };
        if selected.imported_source.is_some() {
            return vec![index];
        }
        self.channel_recordings
            .iter()
            .enumerate()
            .filter(|(_, take)| {
                take.imported_source.is_none()
                    && take.channel_index == selected.channel_index
                    && take.mic_position_index == selected.mic_position_index
            })
            .map(|(index, _)| index)
            .collect()
    }

    #[must_use]
    pub fn has_imported_takes(&self) -> bool {
        self.channel_recordings
            .iter()
            .any(|take| take.imported_source.is_some())
    }

    /// Keep absent imported capture indices distinct from an actual first input/seat.
    #[must_use]
    pub fn take_capture_indices(&self, take: &ChannelRecording) -> (Option<usize>, Option<usize>) {
        if let Some(source) = &take.imported_source {
            let provenance = self
                .imported_session
                .as_ref()
                .and_then(|session| session.source_provenance(source));
            (
                provenance.and_then(|value| value.mic_index),
                provenance.and_then(|value| value.mic_position_index),
            )
        } else {
            (Some(take.mic_index), Some(take.mic_position_index))
        }
    }

    /// Rebase a file only when it belongs to the directory the wizard moved.
    pub fn rebase_owned_path(path: &mut String, old_dir: &std::path::Path, dir: &std::path::Path) {
        if let Ok(relative) = std::path::Path::new(path).strip_prefix(old_dir) {
            // Stored recording paths are portable `/` strings.
            *path = dir.join(relative).to_string_lossy().replace('\\', "/");
        }
    }

    pub fn init_channel_recordings(&mut self) {
        self.imported_session = None;
        self.pending_field_retake = None;
        self.pending_field_registration = None;
        self.imported_retake_routes.clear();
        self.imported_route_dropdown = None;
        self.imported_route_highlight = None;
        self.take_review.clear();
        self.model.init_channel_recordings();
        self.capture_inputs = Some(self.model.capture_input_snapshot());
    }

    /// Compute the identity an explicit retake registry must bind.
    ///
    /// # Errors
    /// Returns an error if no saved imported recording is open or any take lacks a source address.
    pub fn field_retake_session_id(&self) -> Result<String, String> {
        if self.imported_session.is_none()
            || self
                .recording_directory
                .as_deref()
                .is_none_or(str::is_empty)
        {
            return Err("Open a saved imported recording before registering a field retake".into());
        }
        let sources: Vec<_> = self
            .channel_recordings
            .iter()
            .map(|take| take.imported_source.as_ref())
            .collect();
        if sources.is_empty() || sources.iter().any(Option::is_none) {
            return Err("The recording has unknown source addresses".into());
        }
        let snapshot = serde_json::json!({"inputs": self.model.capture_input_snapshot(), "directory": self.recording_directory, "sources": sources});
        Ok(sotf_report_host::retake::capture_session_identity(
            &snapshot,
        ))
    }

    /// Build a one-route registry from the explicitly selected acquisition.
    ///
    /// # Errors
    /// Returns an error if capture is busy, the preset mismatches, or routing/devices are incomplete.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "Public API matches validate_field_retake and stage_field_retake"
    )]
    pub fn field_retake_registration(
        &self,
        request: &sotf_report_host::FieldRetakeRequest,
        index: usize,
        outputs: usize,
        inputs: usize,
        preset_id: Option<String>,
    ) -> Result<sotf_report_host::retake::RetakeContext, String> {
        if self.workflow_is_busy() {
            return Err("A capture is already active".into());
        }
        if preset_id.as_deref() != Some(&request.preset_id) {
            return Err("The selected preset differs from the requested arm".into());
        }
        let (output_channel, microphone) = self
            .validated_imported_route(index, outputs, inputs)
            .ok_or("Choose the output and microphone for this acquisition first")?;
        let source = self
            .channel_recordings
            .get(index)
            .and_then(|take| take.imported_source.as_ref())
            .ok_or("The selected acquisition has no source address")?;
        let input_channel = *self
            .recording_config
            .channel_mappings
            .get(microphone)
            .ok_or("The selected microphone is unavailable")?;
        if self.playback_config.device_id.trim().is_empty()
            || self.recording_config.device_id.trim().is_empty()
        {
            return Err("Select the capture devices before registering".into());
        }
        Ok(sotf_report_host::retake::RetakeContext {
            rig_id: request.rig_id.clone(),
            capture_session_id: self.field_retake_session_id()?,
            active_preset_id: None,
            capture_active: false,
            acquisitions: vec![sotf_report_host::retake::RegisteredAcquisition {
                source_id: request.source_id.clone(),
                seat_id: request.seat_id.clone(),
                acquisition_id: serde_json::to_string(source).map_err(|error| error.to_string())?,
                output_device_id: self.playback_config.device_id.clone(),
                input_device_id: self.recording_config.device_id.clone(),
                output_channel,
                input_channel: u16::try_from(input_channel)
                    .map_err(|_err| "Input channel exceeds supported range")?,
            }],
        })
    }

    /// Validate the requested route against the current wizard without mutation.
    ///
    /// # Errors
    /// Returns an error if the session identity, devices, acquisition, or microphone mapping does not match.
    pub fn validate_field_retake(
        &self,
        request: &sotf_report_host::FieldRetakeRequest,
        registry: &sotf_report_host::retake::RetakeContext,
        preset_id: Option<String>,
    ) -> Result<(usize, usize, usize), String> {
        let actual_session = self.field_retake_session_id()?;
        if registry.capture_session_id != actual_session {
            return Err(format!(
                "The registry does not match the open capture session. Current session identity: {actual_session}"
            ));
        }
        let mut context = registry.clone();
        context.active_preset_id = preset_id;
        context.capture_active = self.workflow_is_busy();
        let target = sotf_report_host::retake::resolve_retake(request, &context)?;
        if target.acquisition.output_device_id != self.playback_config.device_id
            || target.acquisition.input_device_id != self.recording_config.device_id
        {
            return Err("The selected capture devices differ from the registered rig".into());
        }
        let matches: Vec<_> = self
            .channel_recordings
            .iter()
            .enumerate()
            .filter_map(|(index, take)| {
                let address = take.imported_source.as_ref()?;
                (serde_json::to_string(address).ok()?.as_str() == target.acquisition.acquisition_id)
                    .then_some(index)
            })
            .collect();
        if matches.len() != 1 {
            return Err(
                "The registered acquisition is missing or ambiguous in the open recording".into(),
            );
        }
        let inputs: Vec<_> = self
            .recording_config
            .channel_mappings
            .iter()
            .enumerate()
            .filter_map(|(slot, channel)| {
                (*channel == usize::from(target.acquisition.input_channel)).then_some(slot)
            })
            .collect();
        if inputs.len() != 1 {
            return Err("The registered microphone input is missing or ambiguous".into());
        }
        Ok((
            matches[0],
            usize::from(target.acquisition.output_channel),
            inputs[0],
        ))
    }

    /// Preselect one validated route; this never starts capture.
    ///
    /// # Errors
    /// Returns an error if route validation fails.
    pub fn stage_field_retake(
        &mut self,
        request: sotf_report_host::FieldRetakeRequest,
        registry: sotf_report_host::retake::RetakeContext,
        preset_id: Option<String>,
        graph_path: std::path::PathBuf,
        report_path: std::path::PathBuf,
    ) -> Result<(), String> {
        let (index, output, input) = self.validate_field_retake(&request, &registry, preset_id)?;
        self.select_imported_route(index, true, output);
        self.select_imported_route(index, false, input);
        self.auto_record_remaining = false;
        self.step = RecordingStep::Capture;
        self.pending_field_retake = Some(PendingFieldRetake {
            request,
            registry,
            index,
            graph_path,
            report_path,
        });
        Ok(())
    }

    #[must_use]
    pub fn capture_inputs_are_current(&self) -> bool {
        // Imported responses retain their own capture configuration. Changing
        // the next retake's settings does not invalidate untouched sources.
        if self.has_imported_takes() {
            return true;
        }
        self.capture_inputs
            .as_ref()
            .is_none_or(|inputs| *inputs == self.model.capture_input_snapshot())
            || self.capture_inputs_match_except_level()
    }

    /// Gain changes affect only future captures. Existing physical takes keep
    /// their own captured stimulus snapshot, so they remain reviewable after a
    /// level-only adjustment. Older sessions without provenance stay strict.
    fn capture_inputs_match_except_level(&self) -> bool {
        let captured_takes = self
            .model
            .channel_recordings
            .iter()
            .filter(|take| take.result.is_some())
            .collect::<Vec<_>>();
        if captured_takes.is_empty()
            || !captured_takes.iter().all(|take| {
                take.result
                    .as_ref()
                    .is_some_and(|result| result.stimulus_config.is_some())
            })
        {
            return false;
        }
        let Some(previous) = self
            .capture_inputs
            .as_ref()
            .and_then(serde_json::Value::as_object)
        else {
            return false;
        };
        let current = self.model.capture_input_snapshot();
        let Some(current) = current.as_object() else {
            return false;
        };
        previous
            .iter()
            .filter(|(key, _)| key.as_str() != "level")
            .eq(current.iter().filter(|(key, _)| key.as_str() != "level"))
    }

    #[must_use]
    pub fn has_captured_takes(&self) -> bool {
        self.model.channel_recordings.iter().any(|take| {
            matches!(
                take.state,
                ChannelRecordingState::Done | ChannelRecordingState::ReviewNeeded
            ) && take.result.is_some()
        })
    }

    /// True when all acquisition inputs except output level still match the
    /// configuration under which this set of takes was initialized.
    pub fn capture_structure_is_current(&self) -> bool {
        if self.has_imported_takes() {
            return true;
        }
        self.capture_inputs
            .as_ref()
            .and_then(serde_json::Value::as_object)
            .is_some_and(|previous| {
                let current = self.model.capture_input_snapshot();
                current.as_object().is_some_and(|current| {
                    previous
                        .iter()
                        .filter(|(key, _)| key.as_str() != "level")
                        .eq(current.iter().filter(|(key, _)| key.as_str() != "level"))
                })
            })
    }

    #[must_use]
    pub fn all_channels_recorded(&self) -> bool {
        self.capture_inputs_are_current() && self.model.all_channels_recorded()
    }

    #[must_use]
    pub fn save_status(&self) -> sotf_audio_player::ui_models::take_review::RecordingSaveStatus {
        if self.take_review.saved_to.is_none() {
            return sotf_audio_player::ui_models::take_review::RecordingSaveStatus::NotSaved;
        }
        self.take_review
            .save_status(&self.model.save_input_snapshot())
    }

    #[must_use]
    pub fn all_takes_accepted(&self) -> bool {
        self.capture_inputs_are_current()
            && self
                .take_review
                .all_accepted(&self.model.channel_recordings)
    }

    pub fn accept_take(&mut self, index: usize) -> bool {
        if !self.capture_inputs_are_current() || self.model.workflow_is_busy() {
            return false;
        }
        self.model
            .channel_recordings
            .get_mut(index)
            .is_some_and(|take| self.take_review.accept(take))
    }

    pub fn invalidate_take(&mut self, index: usize) {
        if let Some(take) = self.model.channel_recordings.get(index) {
            self.take_review.invalidate(take);
        }
    }

    pub fn accept_review_needed_for(&mut self, channel_index: usize, position: usize) -> usize {
        let indices: Vec<_> = self
            .model
            .channel_recordings
            .iter()
            .enumerate()
            .filter(|(_, take)| {
                take.channel_index == channel_index
                    && take.mic_position_index == position
                    && take.state == ChannelRecordingState::ReviewNeeded
            })
            .map(|(index, _)| index)
            .collect();
        indices
            .into_iter()
            .filter(|index| self.accept_take(*index))
            .count()
    }

    pub fn prepare_capture_inputs(&mut self) {
        if !self.capture_inputs_are_current() {
            self.model
                .reinitialize_channel_recordings_preserving_ranges();
            self.take_review.clear();
            self.capture_inputs = Some(self.model.capture_input_snapshot());
        } else if self.capture_inputs.is_none() {
            self.capture_inputs = Some(self.model.capture_input_snapshot());
        }
    }

    /// Set the presentation status and its semantic severity together.
    ///
    /// Keeping these in one operation prevents translated display text from
    /// becoming an implicit source of truth for success or failure styling.
    pub fn set_status(&mut self, message: impl Into<String>, severity: RecordingStatusSeverity) {
        self.status_message = message.into();
        self.status_severity = severity;
    }

    /// Clear a transient status when a workflow returns to its idle state.
    pub fn clear_status(&mut self) {
        self.status_message.clear();
        self.status_severity = RecordingStatusSeverity::Idle;
    }
}

impl Deref for RecordingState {
    type Target = RecordingScreenModel;

    fn deref(&self) -> &Self::Target {
        &self.model
    }
}

impl DerefMut for RecordingState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.model
    }
}
