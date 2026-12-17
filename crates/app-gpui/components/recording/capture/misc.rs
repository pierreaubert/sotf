// intentional-file: fixed pixel values here are graph and plugin control geometry.
use crate::app::i18n::RecordingTranslations;
use crate::app::types::{ChannelRecordingState, RecordingResult, RecordingSignalType};
use crate::components::design::Ds;
use crate::components::icons::{Icon, IconName, IconSize};
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{AnyElement, Entity, FontWeight, Result, SharedString, div, px};
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, HStack, Heading, NumberInput, NumberInputSize,
    Progress, ProgressSize, ProgressVariant, Select, SelectOption, StackAlign, StackJustify,
    StackSpacing, Text, TextSize, VStack,
};
use sotf_audio_player::ui_models::recording::BatchNextAction;
use std::fmt::Write as _;

macro_rules! dev_track {
    ($element:expr, $selector:expr) => {{
        #[cfg(feature = "dev-api")]
        {
            use crate::app::dev_api::DevTrackExt;
            $element.dev_track($selector)
        }
        #[cfg(not(feature = "dev-api"))]
        {
            $element
        }
    }};
}

#[cfg(feature = "dev-api")]
#[derive(Clone, Copy)]
struct QaCaptureRun {
    profile: crate::app::types::recording::QaFakeCaptureProfile,
    fault: Option<crate::app::types::recording::QaFakeCaptureFault>,
}

impl PlayerView {
    /// Render the capture step UI
    pub(crate) fn render_recording_capture_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let workflow_text =
            crate::app::i18n::WorkflowTranslations::for_language(state.app.ui_state.language);
        VStack::new()
            .spacing(StackSpacing::Md)
            .child(
                // Header
                VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(Heading::h4(workflow_text.signal_recording))
                    .child(Text::new(translations.recording_capture_desc).size(TextSize::Xs)),
            )
            .child(self.render_signal_config_section(cx))
            .child(self.render_channel_config_section(cx))
            .child(self.render_channel_status_section(cx))
            .child(self.render_channel_metrics_section(cx))
            .child(self.render_capture_redo_actions(cx))
    }

    /// Render signal configuration section
    pub(super) fn render_signal_config_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let recording_text = crate::app::i18n::RecordingWorkflowTranslations::for_language(
            state.app.ui_state.language,
        );
        // Task 10: the duration knob is ignored for sweeps (the octave-scaled
        // sweep is self-timed) — show a hint so users are not misled. The
        // field stays: it still applies to non-sweep signal types.
        let is_sweep =
            state.app.measurement_state.recording_state.signal_type == RecordingSignalType::Sweep;
        let _ = state;

        let fields = HStack::new()
            .spacing(StackSpacing::Md)
            .align(StackAlign::Center)
            .child(
                HStack::new()
                    .spacing(StackSpacing::Sm)
                    .align(StackAlign::Center)
                    .child(Text::label(translations.recording_signal_type_label))
                    .child(self.render_signal_type_dropdown(cx)),
            )
            .child(
                HStack::new()
                    .spacing(StackSpacing::Sm)
                    .align(StackAlign::Center)
                    .child(Text::label(translations.recording_duration_label))
                    .child(self.render_duration_dropdown(cx)),
            );

        Card::new().content(if is_sweep {
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(fields)
                .child(Text::caption(recording_text.duration_ignored_for_sweeps))
                .into_any_element()
        } else {
            fields.into_any_element()
        })
    }

    /// Render signal type dropdown
    pub(super) fn render_signal_type_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let recording_state = &state.app.measurement_state.recording_state;
        let view = cx.entity().clone();

        let options: Vec<SelectOption> = RecordingSignalType::all()
            .iter()
            .map(|t| SelectOption::new(t.as_str(), t.as_str()))
            .collect();

        Select::new("signal_type")
            .size(gpui_ui_kit::SelectSize::Md)
            .options(options)
            .selected(recording_state.signal_type.as_str())
            .is_open(recording_state.signal_type_dropdown_open)
            .theme(theme.to_select_theme())
            .on_toggle({
                let view = view.clone();
                move |is_open, _window, cx| {
                    view.update(cx, |this, cx| {
                        this.state.update(cx, |state, _| {
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .signal_type_dropdown_open = is_open;
                        });
                        cx.notify();
                    });
                }
            })
            .on_change({
                let view = view.clone();
                move |value, _window, cx| {
                    view.update(cx, |this, cx| {
                        this.state.update(cx, |state, _| {
                            state.app.measurement_state.recording_state.signal_type =
                                match value.as_ref() {
                                    "Synchronized Sweep" => RecordingSignalType::SynchronizedSweep,
                                    "White Noise" => RecordingSignalType::WhiteNoise,
                                    "Pink Noise" => RecordingSignalType::PinkNoise,
                                    "MLS" => RecordingSignalType::Mls,
                                    "Dirac" => RecordingSignalType::Dirac,
                                    _ => RecordingSignalType::Sweep,
                                };
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .signal_type_dropdown_open = false;
                        });
                        cx.notify();
                    });
                }
            })
    }

    /// Render duration dropdown
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The duration selector edits whole seconds within its bounded range"
    )]
    pub(super) fn render_duration_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let recording_text = crate::app::i18n::RecordingWorkflowTranslations::for_language(
            state.app.ui_state.language,
        );
        let recording_state = &state.app.measurement_state.recording_state;
        let view = cx.entity().clone();

        let options = vec![
            SelectOption::new("5", recording_text.seconds(5)),
            SelectOption::new("10", recording_text.seconds(10)),
            SelectOption::new("15", recording_text.seconds(15)),
            SelectOption::new("20", recording_text.seconds(20)),
        ];

        let current_duration = recording_state.signal_duration_secs as i32;

        Select::new("signal_duration")
            .size(gpui_ui_kit::SelectSize::Md)
            .options(options)
            .selected(current_duration.to_string())
            .is_open(recording_state.duration_dropdown_open)
            .theme(theme.to_select_theme())
            .on_toggle({
                let view = view.clone();
                move |is_open, _window, cx| {
                    view.update(cx, |this, cx| {
                        this.state.update(cx, |state, _| {
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .duration_dropdown_open = is_open;
                        });
                        cx.notify();
                    });
                }
            })
            .on_change({
                let view = view.clone();
                move |value, _window, cx| {
                    view.update(cx, |this, cx| {
                        this.state.update(cx, |state, _| {
                            if let Ok(duration) = value.parse::<f32>() {
                                state
                                    .app
                                    .measurement_state
                                    .recording_state
                                    .signal_duration_secs = duration;
                            }
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .duration_dropdown_open = false;
                        });
                        cx.notify();
                    });
                }
            })
    }

    /// Render per-channel sweep frequency configuration
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_channel_config_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_text = crate::app::i18n::RecordingWorkflowTranslations::for_language(
            state.app.ui_state.language,
        );
        let recording_state = &state.app.measurement_state.recording_state;
        let is_sweep = recording_state.signal_type == RecordingSignalType::Sweep;

        if !is_sweep || recording_state.channel_recordings.is_empty() {
            return Card::new()
                .content(Text::caption(recording_text.sweep_frequency_range_only))
                .into_any_element();
        }

        // Group by speaker (channel_index), show 1 row per speaker.
        // With multi-mic setups, multiple ChannelRecording entries share the same
        // channel_index — freq range is a speaker property, not per-mic.
        let mut seen_speakers = std::collections::HashSet::new();
        let channel_data: Vec<(usize, String, f32, f32)> = recording_state
            .channel_recordings
            .iter()
            .enumerate()
            .filter(|&(_vec_idx, r)| seen_speakers.insert(r.channel_index))
            .map(|(vec_idx, r)| {
                // Use the speaker name (strip " (Mic N)" suffix if present)
                let speaker_name = r.channel_name.find(" (Mic ").map_or_else(
                    || r.channel_name.clone(),
                    |pos| r.channel_name[..pos].to_string(),
                );
                (vec_idx, speaker_name, r.sweep_start_freq, r.sweep_end_freq)
            })
            .collect();
        let _ = state;
        let view = cx.entity().clone();

        Card::new()
            .content(
                VStack::new()
                    .spacing(StackSpacing::Sm)
                    .child(
                        Text::eyebrow(translations.recording_channel_frequency_range)
                            .color(theme.accent),
                    )
                    .children(
                        channel_data
                            .iter()
                            .map(|(idx, name, start_freq, end_freq)| {
                                let idx = *idx;
                                let view_start = view.clone();
                                let view_end = view.clone();
                                HStack::new()
                                    .spacing(StackSpacing::Sm)
                                    .align(StackAlign::Center)
                                    .child(div().w(px(100.0)).child(
                                        // intentional: channel-label column
                                        Text::label(format!("{name}:")).color(theme.text_primary),
                                    ))
                                    .child(
                                        HStack::new()
                                            .spacing(StackSpacing::Xs)
                                            .align(StackAlign::Center)
                                            .child(
                                                Text::new(translations.recording_start_label)
                                                    .size(TextSize::Xs)
                                                    .color(theme.text_secondary),
                                            )
                                            .child(
                                                NumberInput::new(SharedString::from(format!(
                                                    "ch_start_freq_{idx}"
                                                )))
                                                .value(f64::from(*start_freq))
                                                .min(1.0)
                                                .max(20000.0)
                                                .step(1.0)
                                                .decimals(0)
                                                .unit("Hz")
                                                .size(NumberInputSize::Xs)
                                                .width(90.0)
                                                .on_change(move |val, _window, cx| {
                                                    view_start.update(cx, |this, cx| {
                                                        this.state.update(cx, |state, _| {
                                                            // Update all mic entries for this speaker
                                                            let speaker_idx = state
                                                                .app
                                                                .measurement_state
                                                                .recording_state
                                                                .channel_recordings
                                                                .get(idx)
                                                                .map(|r| r.channel_index);
                                                            if let Some(si) = speaker_idx {
                                                                for rec in &mut state
                                                                    .app
                                                                    .measurement_state
                                                                    .recording_state
                                                                    .channel_recordings
                                                                {
                                                                    if rec.channel_index == si {
                                                                        rec.sweep_start_freq =
                                                                            val as f32;
                                                                    }
                                                                }
                                                            }
                                                        });
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .child(
                                        HStack::new()
                                            .spacing(StackSpacing::Xs)
                                            .align(StackAlign::Center)
                                            .child(
                                                Text::new(translations.recording_end_label)
                                                    .size(TextSize::Xs)
                                                    .color(theme.text_secondary),
                                            )
                                            .child(
                                                NumberInput::new(SharedString::from(format!(
                                                    "ch_end_freq_{idx}"
                                                )))
                                                .value(f64::from(*end_freq))
                                                .min(100.0)
                                                .max(48000.0)
                                                .step(100.0)
                                                .decimals(0)
                                                .unit("Hz")
                                                .size(NumberInputSize::Xs)
                                                .width(90.0)
                                                .on_change(move |val, _window, cx| {
                                                    view_end.update(cx, |this, cx| {
                                                        this.state.update(cx, |state, _| {
                                                            // Update all mic entries for this speaker
                                                            let speaker_idx = state
                                                                .app
                                                                .measurement_state
                                                                .recording_state
                                                                .channel_recordings
                                                                .get(idx)
                                                                .map(|r| r.channel_index);
                                                            if let Some(si) = speaker_idx {
                                                                for rec in &mut state
                                                                    .app
                                                                    .measurement_state
                                                                    .recording_state
                                                                    .channel_recordings
                                                                {
                                                                    if rec.channel_index == si {
                                                                        rec.sweep_end_freq =
                                                                            val as f32;
                                                                    }
                                                                }
                                                            }
                                                        });
                                                        cx.notify();
                                                    });
                                                }),
                                            ),
                                    )
                                    .into_any_element()
                            }),
                    ),
            )
            .into_any_element()
    }

    /// Render per-channel recording metrics (avg SPL and noise floor)
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_channel_metrics_section(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_state = &state.app.measurement_state.recording_state;

        // Collect metrics for channels that have results
        let metrics: Vec<(String, usize, f32, f32)> = recording_state
            .channel_recordings
            .iter()
            .filter_map(|rec| {
                let result = rec.result.as_ref()?;
                if result.frequencies.is_empty() {
                    return None;
                }

                // Compute avg SPL, excluding noise-floor sentinels (-200 dB)
                // from narrow-band sweeps (e.g., LFE 20-500 Hz)
                let mut sum = 0.0_f32;
                let mut count = 0usize;
                for (&freq, &mag) in result.frequencies.iter().zip(result.magnitude_db.iter()) {
                    if (20.0..=20000.0).contains(&freq) && mag > -150.0 {
                        sum += mag;
                        count += 1;
                    }
                }
                let avg_spl = if count > 0 { sum / count as f32 } else { 0.0 };

                // Estimate noise floor from the lowest 5% of valid magnitude values
                // (exclude -200 dB sentinels from out-of-band frequencies)
                let mut sorted_mags: Vec<f32> = result
                    .magnitude_db
                    .iter()
                    .copied()
                    .filter(|&m| m > -150.0)
                    .collect();
                sorted_mags.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let bottom_count = (sorted_mags.len() / 20).max(1);
                let noise_floor: f32 = if sorted_mags.is_empty() {
                    -100.0
                } else {
                    sorted_mags[..bottom_count].iter().sum::<f32>() / bottom_count as f32
                };

                // Mic input channel used for this recording
                let mic_ch = recording_state
                    .recording_config
                    .channel_mappings
                    .get(rec.mic_index)
                    .copied()
                    .unwrap_or(0);

                Some((rec.channel_name.clone(), mic_ch, avg_spl, noise_floor))
            })
            .collect();

        if metrics.is_empty() {
            return div().into_any_element();
        }

        Card::new()
            .content(
                VStack::new()
                    .spacing(StackSpacing::Sm)
                    .child(
                        Text::eyebrow(translations.recording_channel_metrics).color(theme.accent),
                    )
                    // Header row
                    .child(
                        HStack::new()
                            .spacing(StackSpacing::Sm)
                            .align(StackAlign::Center)
                            .child(
                                div().w(px(100.0)).child(
                                    // intentional: metrics-table column width
                                    Text::label(translations.recording_channel_column)
                                        .color(theme.text_secondary),
                                ),
                            )
                            .child(
                                div().w(px(60.0)).child(
                                    // intentional: metrics-table column width
                                    Text::label(translations.recording_mic_in)
                                        .color(theme.text_secondary),
                                ),
                            )
                            .child(
                                div().w(px(80.0)).child(
                                    // intentional: metrics-table column width
                                    Text::label(translations.recording_avg_spl)
                                        .color(theme.text_secondary),
                                ),
                            )
                            .child(
                                div().w(px(80.0)).child(
                                    // intentional: metrics-table column width
                                    Text::label(translations.recording_noise_floor)
                                        .color(theme.text_secondary),
                                ),
                            ),
                    )
                    // Data rows
                    .children(metrics.iter().map(|(name, mic_ch, avg_spl, noise_floor)| {
                        let spl_color = if *avg_spl < -50.0 {
                            theme.warning
                        } else {
                            theme.text_primary
                        };
                        HStack::new()
                            .spacing(StackSpacing::Sm)
                            .align(StackAlign::Center)
                            .child(
                                div().w(px(100.0)).child(
                                    // intentional: metrics-table column width
                                    Text::new(format!("{name}:"))
                                        .size(TextSize::Xs)
                                        .color(theme.text_primary),
                                ),
                            )
                            .child(
                                div().w(px(60.0)).child(
                                    // intentional: metrics-table column width
                                    Text::new(format!("Ch {}", mic_ch + 1))
                                        .size(TextSize::Xs)
                                        .color(theme.text_secondary),
                                ),
                            )
                            .child(
                                div().w(px(80.0)).child(
                                    // intentional: metrics-table column width
                                    Text::new(format!("{avg_spl:.1} dB"))
                                        .size(TextSize::Xs)
                                        .color(spl_color),
                                ),
                            )
                            .child(div().w(px(80.0)).child(
                                // intentional: metrics-table column width
                                Text::caption(format!("{noise_floor:.1} dB")),
                            ))
                            .into_any_element()
                    })),
            )
            .into_any_element()
    }

    /// Render channel status section with recording controls
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(super) fn render_channel_status_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let is_recording = state.app.measurement_state.recording_state.is_recording();
        let status_message =
            crate::app::i18n::RuntimeMessageTranslations::for_language(state.app.ui_state.language)
                .translate(&state.app.measurement_state.recording_state.status_message)
                .into_owned();
        let status_severity = state.app.measurement_state.recording_state.status_severity;
        let recording_progress = state
            .app
            .measurement_state
            .recording_state
            .recording_progress;
        let noise_floor_warning = state
            .app
            .measurement_state
            .recording_state
            .noise_floor_warning
            .clone();
        let recording_text = crate::app::i18n::RecordingWorkflowTranslations::for_language(
            state.app.ui_state.language,
        );
        // Per-take quality recap (engine CaptureAnalysis summaries); empty
        // until at least one take carries quality data. Structured (line,
        // kind) pairs so the panel colors by verdict instead of substring-
        // matching the rendered text (task-9 review B3).
        let quality_lines = state
            .app
            .measurement_state
            .recording_state
            .session_quality_lines();
        let recording = &state.app.measurement_state.recording_state;
        let pending_retake = recording.pending_field_retake.clone();
        let (captured_label, unknown_label, next_label) = match state.app.ui_state.language {
            crate::app::i18n::Language::French => (
                "Niveau enregistré",
                "niveau indisponible",
                "Niveau de la prochaine prise",
            ),
            crate::app::i18n::Language::German => (
                "Aufnahmepegel",
                "Pegel nicht verfügbar",
                "Pegel der nächsten Aufnahme",
            ),
            crate::app::i18n::Language::Spanish => (
                "Nivel grabado",
                "nivel no disponible",
                "Nivel de la próxima toma",
            ),
            _ => ("Captured level", "level unavailable", "Next capture level"),
        };
        let captured_level_lines = recording
            .channel_recordings
            .iter()
            .filter_map(|take| {
                let result = take.result.as_ref()?;
                let level = result
                    .stimulus_config
                    .as_ref()
                    .and_then(|config| config.level_dbfs)
                    .map_or_else(
                        || unknown_label.to_string(),
                        |level| format!("{level:.1} dBFS"),
                    );
                Some(format!("{}: {captured_label} {level}", take.channel_name))
            })
            .collect::<Vec<_>>();
        let next_capture_level = format!("{next_label}: {:.1} dBFS", recording.signal_level_db);
        let live_level = recording.live_level;
        let last_take_level = recording.last_take_level;
        let language = state.app.ui_state.language;
        let spl_offset_db = recording
            .spl_calibration_capture
            .to_spl_calibration()
            .map(|cal| cal.spl_offset_db);
        let _ = state;

        let view = cx.entity().clone();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .when_some(pending_retake, |stack, pending| {
                    let index = pending.index;
                    let label = format!("Rig {} · source {} · seat {} · {:?}. Confirm preset {} is applied before starting.", pending.request.rig_id, pending.request.source_id, pending.request.seat_id, pending.request.role, pending.request.preset_id);
                    let start = view.clone();
                    let cancel = view.clone();
                    let runtime_text =
                        crate::app::i18n::RuntimeMessageTranslations::for_language(language);
                    stack.child(Text::new(label).size(TextSize::Xs).color(theme.text_primary))
                        .child(HStack::new().spacing(StackSpacing::Xs)
                        .child(Button::new("start-field-retake", runtime_text.translate("Start retake").into_owned()).variant(ButtonVariant::Primary).size(ButtonSize::Sm)
                            .theme(theme.to_button_theme()).disabled(is_recording).on_click(move |_, cx| {
                                start.update(cx, |view, cx| view.start_recording_channel(index, cx));
                            }))
                        .child(Button::new("cancel-field-retake", runtime_text.translate("Cancel retake").into_owned()).variant(ButtonVariant::Secondary).size(ButtonSize::Sm)
                            .theme(theme.to_button_theme()).on_click(move |_, cx| {
                                cancel.update(cx, |view, cx| view.state.update(cx, |state, cx| {
                                    state.app.measurement_state.recording_state.pending_field_retake = None;
                                    cx.notify();
                                }));
                            })))
                })
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Sm)
                        .justify(StackJustify::SpaceBetween)
                        .align(StackAlign::Center)
                        .child(
                            Text::eyebrow(translations.recording_channel_status)
                                .color(theme.accent),
                        )
                        .child(
                            HStack::new()
                                .spacing(StackSpacing::Xs)
                                .when(!is_recording, |stack| {
                                    let view = view.clone();
                                    let theme = theme.clone();
                                    let label = translations.recording_record_all_channels;
                                    stack.child(dev_track!(
                                        Button::new("record_all", label)
                                            .variant(ButtonVariant::Primary)
                                            .size(ButtonSize::Sm)
                                            .theme(theme.to_button_theme())
                                            .on_click({
                                                let view = view.clone();
                                                move |_, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.start_recording_all_channels(cx);
                                                    });
                                                }
                                            }),
                                        "recording.capture_all"
                                    ))
                                })
                                .when(is_recording, |stack| {
                                    let view = view.clone();
                                    let theme = theme.clone();
                                    let label = translations.recording_stop_recording;
                                    stack.child(dev_track!(
                                        Button::new("stop_recording", label)
                                            .variant(ButtonVariant::Destructive)
                                            .size(ButtonSize::Sm)
                                            .theme(theme.to_button_theme())
                                            .on_click({
                                                let view = view.clone();
                                                move |_, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.stop_recording(cx);
                                                    });
                                                }
                                            }),
                                        "recording.stop"
                                    ))
                                }),
                        ),
                )
                .child(self.render_channel_list(cx))
                .when(!quality_lines.is_empty() || !captured_level_lines.is_empty(), |stack| {
                    let theme = theme.clone();
                    stack.child(
                        div()
                            .p(d.pad_x)
                            .rounded(d.r_md)
                            .bg(theme.background)
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                VStack::new()
                                    .spacing(StackSpacing::Xs)
                                    .child(
                                        Text::label(recording_text.session_quality_title)
                                            .color(theme.text_secondary),
                                    )
                                    .children(quality_lines.iter().map(|(line, kind)| {
                                        let color = match kind {
                                            sotf_audio_player::recording_helpers::SessionQualityLineKind::Review => {
                                                theme.warning
                                            }
                                            _ => theme.text_secondary,
                                        };
                                        Text::caption(line.clone()).color(color)
                                    }))
                                    .children(
                                        captured_level_lines
                                            .iter()
                                            .cloned()
                                            .map(Text::caption),
                                    )
                                    .child(Text::caption(next_capture_level.clone())),
                            ),
                    )
                })
                .when(!status_message.is_empty(), |stack| {
                    stack.child(Text::new(status_message.clone()).size(TextSize::Xs).color(
                        match status_severity {
                            crate::app::types::recording::RecordingStatusSeverity::Idle => {
                                theme.text_secondary
                            }
                            crate::app::types::recording::RecordingStatusSeverity::Working => {
                                theme.accent
                            }
                            crate::app::types::recording::RecordingStatusSeverity::Success => {
                                theme.success
                            }
                            crate::app::types::recording::RecordingStatusSeverity::Warning => {
                                theme.warning
                            }
                            crate::app::types::recording::RecordingStatusSeverity::Error => {
                                theme.error
                            }
                        },
                    ))
                })
                .when(noise_floor_warning.is_some(), |stack| {
                    let warning_msg = noise_floor_warning.clone().unwrap_or_default();
                    let warning_bg = theme.feedback.warning_background;
                    stack.child(
                        div()
                            .p(d.pad_x)
                            .rounded(d.r_md)
                            .bg(warning_bg)
                            .border_1()
                            .border_color(theme.warning)
                            .child(
                                HStack::new()
                                    .spacing(StackSpacing::Xs)
                                    .align(StackAlign::Center)
                                    .child(Text::new("⚠").size(TextSize::Sm).color(theme.warning))
                                    .child(
                                        Text::new(warning_msg)
                                            .size(TextSize::Xs)
                                            .color(theme.warning),
                                    ),
                            ),
                    )
                })
                .when(is_recording, |stack| {
                    stack.child(
                        Progress::new(recording_progress)
                            .size(ProgressSize::Sm)
                            .variant(ProgressVariant::Default),
                    )
                })
                .when(is_recording, |stack| {
                    let theme = theme.clone();
                    stack.child(Self::render_live_level_meter(
                        d,
                        live_level,
                        spl_offset_db,
                        language,
                        &theme,
                    ))
                })
                .when(!is_recording, |stack| {
                    let theme = theme.clone();
                    let guidance = last_take_level.and_then(|snapshot| {
                        snapshot
                            .gain_advice()
                            .map(|advice| (advice, snapshot))
                    });
                    match guidance {
                        Some((advice, snapshot)) => stack.child(
                            div()
                                .p(d.pad_x)
                                .rounded(d.r_md)
                                .bg(theme.feedback.warning_background)
                                .border_1()
                                .border_color(theme.warning)
                                .child(
                                    HStack::new()
                                        .spacing(StackSpacing::Xs)
                                        .align(StackAlign::Center)
                                        .child(
                                            Text::new("⚠").size(TextSize::Sm).color(theme.warning),
                                        )
                                        .child(
                                            Text::new(Self::gain_guidance_text(
                                                advice,
                                                &snapshot,
                                                language,
                                            ))
                                            .size(TextSize::Xs)
                                            .color(theme.warning),
                                        ),
                                ),
                        ),
                        None => stack,
                    }
                }),
        )
    }

    /// Classical green/yellow/red input level bar for the running take.
    ///
    /// The bar shows the latest block peak on a −60…0 dBFS scale: green
    /// with healthy headroom, yellow when hot, red when there is no
    /// headroom left (peak ≥ −1 dBFS or clipped samples). When an SPL
    /// calibration exists, the peak is also shown in dB SPL.
    pub(super) fn render_live_level_meter(
        d: Ds,
        snapshot: Option<sotf_audio_player::signal_recorder::CaptureLevelSnapshot>,
        spl_offset_db: Option<f32>,
        language: crate::app::i18n::Language,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        use sotf_audio_player::signal_recorder::LevelZone;

        let peak_dbfs = snapshot.and_then(|snap| snap.peak_dbfs);
        let rms_dbfs = snapshot.and_then(|snap| snap.rms_dbfs);
        let hold_dbfs = snapshot.and_then(|snap| snap.peak_hold_dbfs);
        let clipped_samples = snapshot.map_or(0, |snap| snap.clipped_samples);
        let zone = snapshot.map_or(LevelZone::Silence, |snap| snap.zone);

        let bar_color = match zone {
            LevelZone::Clipping => theme.error,
            LevelZone::Hot => theme.warning,
            LevelZone::Good | LevelZone::Low => theme.success,
            LevelZone::Silence => theme.text_muted,
        };
        let (input_level_label, clipping_hint) = match language {
            crate::app::i18n::Language::French => (
                "Niveau d'entrée",
                "Aucune marge — écrêtage. Baissez le gain du microphone ; cette prise doit être refaite.",
            ),
            crate::app::i18n::Language::German => (
                "Eingangspegel",
                "Keine Aussteuerungsreserve — Übersteuerung. Mikrofonverstärkung senken; diese Aufnahme wiederholen.",
            ),
            crate::app::i18n::Language::Spanish => (
                "Nivel de entrada",
                "Sin margen — saturación. Baje la ganancia del micrófono; repita esta toma.",
            ),
            _ => (
                "Input level",
                "No headroom — clipping. Lower the microphone gain; this take should be re-recorded.",
            ),
        };

        // −60 dBFS (left) to 0 dBFS (right, no headroom).
        let fraction = peak_dbfs.map_or(0.0, |peak| ((peak + 60.0) / 60.0).clamp(0.0, 1.0));

        let fmt_level = |value: Option<f32>| match value {
            Some(level) => format!("{level:.1}"),
            None => "—".to_string(),
        };
        let mut readout = format!(
            "Peak {} dBFS · RMS {} dBFS · Hold {} dBFS",
            fmt_level(peak_dbfs),
            fmt_level(rms_dbfs),
            fmt_level(hold_dbfs),
        );
        if let (Some(peak), Some(offset)) = (peak_dbfs, spl_offset_db) {
            let _ = write!(readout, " · ≈ {:.0} dB SPL", peak + offset);
        }
        if clipped_samples > 0 {
            let _ = write!(readout, " · CLIPPING ({clipped_samples} samples)");
        }

        let meter = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(d.grid)
            .child(
                HStack::new()
                    .spacing(StackSpacing::Xs)
                    .align(StackAlign::Center)
                    .child(Text::label(input_level_label).color(theme.text_secondary))
                    .child(
                        Text::caption(readout).color(if zone == LevelZone::Clipping {
                            theme.error
                        } else {
                            theme.text_secondary
                        }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .h(px(12.0))
                    .rounded(d.r_md)
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(fraction))
                            .rounded(d.r_md)
                            .bg(bar_color),
                    ),
            );
        let meter = if zone == LevelZone::Clipping {
            meter.child(Text::caption(clipping_hint).color(theme.error))
        } else {
            meter
        };
        dev_track!(meter, "recording.level_meter")
    }

    /// Post-take microphone-gain guidance from the final level verdict.
    pub(super) fn gain_guidance_text(
        advice: sotf_audio_player::signal_recorder::GainAdvice,
        snapshot: &sotf_audio_player::signal_recorder::CaptureLevelSnapshot,
        language: crate::app::i18n::Language,
    ) -> String {
        use sotf_audio_player::signal_recorder::GainAdvice;
        let peak = snapshot
            .peak_hold_dbfs
            .map_or_else(|| "—".to_string(), |level| format!("{level:.1}"));
        match (language, advice) {
            (crate::app::i18n::Language::French, GainAdvice::LowerMicrophoneGain) => format!(
                "Gain du microphone trop élevé : écrêtage pendant la mesure (crête {peak} dBFS, aucune marge). Baissez le gain du microphone et réenregistrez."
            ),
            (crate::app::i18n::Language::French, GainAdvice::RaiseMicrophoneGain) => format!(
                "Gain du microphone trop faible : la mesure n'a culminé qu'à {peak} dBFS. Augmentez le gain du microphone et réenregistrez."
            ),
            (crate::app::i18n::Language::German, GainAdvice::LowerMicrophoneGain) => format!(
                "Mikrofonverstärkung zu hoch: Übersteuerung während der Messung (Spitze {peak} dBFS, keine Reserve). Mikrofonverstärkung senken und erneut aufnehmen."
            ),
            (crate::app::i18n::Language::German, GainAdvice::RaiseMicrophoneGain) => format!(
                "Mikrofonverstärkung zu niedrig: Die Messung erreichte nur {peak} dBFS Spitze. Mikrofonverstärkung erhöhen und erneut aufnehmen."
            ),
            (crate::app::i18n::Language::Spanish, GainAdvice::LowerMicrophoneGain) => format!(
                "Ganancia del micrófono demasiado alta: saturación durante la medición (pico {peak} dBFS, sin margen). Baje la ganancia del micrófono y vuelva a grabar."
            ),
            (crate::app::i18n::Language::Spanish, GainAdvice::RaiseMicrophoneGain) => format!(
                "Ganancia del micrófono demasiado baja: la medición solo alcanzó {peak} dBFS de pico. Aumente la ganancia del micrófono y vuelva a grabar."
            ),
            (_, GainAdvice::LowerMicrophoneGain) => format!(
                "Microphone gain too high: clipping occurred during the measurement (peak {peak} dBFS, no headroom). Lower the microphone gain and re-record."
            ),
            (_, GainAdvice::RaiseMicrophoneGain) => format!(
                "Microphone gain too low: the measurement peaked at only {peak} dBFS. Increase the microphone gain and re-record."
            ),
        }
    }

    /// Render the list of channels with their recording status.
    ///
    /// Groups by speaker (`channel_index`). With multi-mic, shows mic sub-statuses
    /// within each speaker row.
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(super) fn render_channel_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        type SpeakerGroup = (
            String,
            usize,
            usize,
            usize,
            Vec<(usize, ChannelRecordingState)>,
        );

        let d = crate::components::design::Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_text = crate::app::i18n::RecordingWorkflowTranslations::for_language(
            state.app.ui_state.language,
        );
        let recording_state = &state.app.measurement_state.recording_state;
        let view = cx.entity().clone();
        let is_recording = recording_state.is_recording();
        let num_mics = recording_state
            .recording_config
            .channel_mappings
            .len()
            .max(1);

        if recording_state.channel_recordings.is_empty() {
            return VStack::new()
                .spacing(StackSpacing::Sm)
                .child(
                    div()
                        .p(d.card)
                        .rounded(d.r_md)
                        .bg(theme.surface)
                        .child(Text::caption(recording_text.no_channels_configured)),
                )
                .into_any_element();
        }

        // Build grouped data:
        // Vec<(speaker_name, speaker_idx, mic_position, first_vec_idx, Vec<(mic_idx, state)>)>
        let mut speaker_groups: Vec<SpeakerGroup> = Vec::new();
        for (vec_idx, rec) in recording_state.channel_recordings.iter().enumerate() {
            if let Some(group) = speaker_groups.iter_mut().find(|(_, si, pos, _, _)| {
                *si == rec.channel_index && *pos == rec.mic_position_index
            }) {
                group.4.push((rec.mic_index, rec.state));
            } else {
                let speaker_name = rec.channel_name.find(" (Mic ").map_or_else(
                    || rec.channel_name.clone(),
                    |pos| rec.channel_name[..pos].to_string(),
                );
                speaker_groups.push((
                    speaker_name,
                    rec.channel_index,
                    rec.mic_position_index,
                    vec_idx,
                    vec![(rec.mic_index, rec.state)],
                ));
            }
        }

        VStack::new()
            .spacing(StackSpacing::Xs)
            .children(speaker_groups.into_iter().map(
                move |(speaker_name, speaker_idx, mic_position, first_vec_idx, mic_states)| {
                    let theme = theme.clone();
                    let view = view.clone();

                    // Aggregate state across all mics for this speaker
                    let all_done = mic_states
                        .iter()
                        .all(|(_, s)| *s == ChannelRecordingState::Done);
                    let any_recording = mic_states
                        .iter()
                        .any(|(_, s)| *s == ChannelRecordingState::Recording);
                    let any_review = mic_states
                        .iter()
                        .any(|(_, s)| *s == ChannelRecordingState::ReviewNeeded);
                    let any_error = mic_states
                        .iter()
                        .any(|(_, s)| *s == ChannelRecordingState::Error);

                    let (state_text, state_color) = if any_recording {
                        (translations.recording_state_recording, theme.warning)
                    } else if any_review {
                        (recording_text.needs_review, theme.warning)
                    } else if all_done {
                        (translations.recording_state_complete, theme.success)
                    } else if any_error {
                        (translations.recording_state_error, theme.error)
                    } else {
                        (translations.recording_state_not_recorded, theme.text_muted)
                    };
                    let state_icon: AnyElement = if any_recording {
                        // intentional: 8px dot status indicator, not a scaling icon
                        div()
                            .size(px(8.0))
                            .rounded_full()
                            .bg(theme.warning)
                            .into_any_element()
                    } else if any_review {
                        // intentional: 8px hollow dot — parked take awaiting
                        // review (filled warning dot means "recording").
                        div()
                            .size(px(8.0))
                            .rounded_full()
                            .border_1()
                            .border_color(theme.warning)
                            .into_any_element()
                    } else if all_done {
                        Icon::new(IconName::Check)
                            .size(IconSize::Xs)
                            .color(theme.success)
                            .into_any_element()
                    } else if any_error {
                        Icon::new(IconName::X)
                            .size(IconSize::Xs)
                            .color(theme.error)
                            .into_any_element()
                    } else {
                        // intentional: 8px dot status indicator, not a scaling icon
                        div()
                            .size(px(8.0))
                            .rounded_full()
                            .border_1()
                            .border_color(theme.text_muted)
                            .into_any_element()
                    };

                    let button_label = if all_done {
                        translations.recording_re_record
                    } else {
                        translations.recording_record
                    };

                    let mut row = div()
                        .flex()
                        .flex_col()
                        .gap(d.grid)
                        .p(d.pad_y)
                        .rounded(d.r_md)
                        .bg(theme.surface)
                        .child(
                            // Main speaker row
                            div()
                                .flex()
                                .items_center()
                                .gap(d.gap_md)
                                .child(
                                    div().w(px(100.0)).child(
                                        // intentional: speaker-label column
                                        Text::label(format!("{speaker_name}:"))
                                            .color(theme.text_primary),
                                    ),
                                )
                                .child(
                                    HStack::new()
                                        .spacing(StackSpacing::Xs)
                                        .align(StackAlign::Center)
                                        .child(state_icon)
                                        .child(
                                            Text::new(state_text)
                                                .size(TextSize::Xs)
                                                .color(state_color),
                                        ),
                                )
                                .child(div().flex_1())
                                .child(
                                    dev_track!(
                                        Button::new(
                                            SharedString::from(format!(
                                                "record_speaker_{first_vec_idx}"
                                            )),
                                            button_label,
                                        )
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Xs)
                                        .disabled(is_recording || any_recording)
                                        .theme(theme.to_button_theme())
                                        .on_click({
                                            let view = view.clone();
                                            move |_, cx| {
                                                view.update(cx, |this, cx| {
                                                    this.start_recording_channel(first_vec_idx, cx);
                                                });
                                            }
                                        }),
                                        format!("recording.record_speaker_{first_vec_idx}")
                                    ),
                                )
                                .when(any_review, |row| {
                                    row.child(
                                        dev_track!(
                                            Button::new(
                                                SharedString::from(format!(
                                                    "accept_take_{first_vec_idx}"
                                                )),
                                                recording_text.accept_anyway,
                                            )
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Xs)
                                            .disabled(is_recording || any_recording)
                                            .theme(theme.to_button_theme())
                                            .on_click({
                                                let view = view.clone();
                                                move |_, cx| {
                                                    view.update(cx, |this, cx| {
                                                        let accepted = this.state.update(
                                                            cx,
                                                            |state, _cx| {
                                                                let accepted = state
                                                                    .app
                                                                    .measurement_state
                                                                    .recording_state
                                                                    .accept_review_needed_for(
                                                                        speaker_idx,
                                                                        mic_position,
                                                                    );
                                                                if accepted > 0 {
                                                                    state
                                                                        .app
                                                                        .measurement_state
                                                                        .recording_state
                                                                        .status_message.clone_from(&recording_text
                                                                            .accepted_takes(
                                                                                accepted,
                                                                            ));
                                                                    state.app.measurement_state.recording_state.status_severity =
                                                                        crate::app::types::recording::RecordingStatusSeverity::Success;
                                                                }
                                                                accepted
                                                            },
                                                        );
                                                        if accepted > 0 {
                                                            // Resume a batch parked by the
                                                            // quality gate (task-9 review R1).
                                                            this.resume_batch_after_review_accept(
                                                                mic_position,
                                                                cx,
                                                            );
                                                        }
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                            format!("recording.accept_take_{first_vec_idx}")
                                        ),
                                    )
                                }),
                        );

                    // Show per-mic sub-statuses when multi-mic and at least one is done
                    if num_mics > 1 {
                        let has_any_result = mic_states
                            .iter()
                            .any(|(_, s)| *s != ChannelRecordingState::Empty);
                        if has_any_result {
                            row = row.child(div().pl_6().child(
                                HStack::new().spacing(StackSpacing::Sm).children(
                                    mic_states.iter().map(|(mic_idx, mic_state)| {
                                        let icon_el: AnyElement = match mic_state {
                                            ChannelRecordingState::Empty => {
                                                // intentional: 8px dot status indicator
                                                div()
                                                    .size(px(8.0))
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(theme.text_muted)
                                                    .into_any_element()
                                            }
                                            ChannelRecordingState::Recording => {
                                                // intentional: 8px dot status indicator
                                                div()
                                                    .size(px(8.0))
                                                    .rounded_full()
                                                    .bg(theme.warning)
                                                    .into_any_element()
                                            }
                                            ChannelRecordingState::Done => {
                                                Icon::new(IconName::Check)
                                                    .size(IconSize::Xs)
                                                    .color(theme.success)
                                                    .into_any_element()
                                            }
                                            ChannelRecordingState::ReviewNeeded => {
                                                // intentional: 8px hollow dot — take
                                                // parked for review
                                                div()
                                                    .size(px(8.0))
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(theme.warning)
                                                    .into_any_element()
                                            }
                                            ChannelRecordingState::Error => Icon::new(IconName::X)
                                                .size(IconSize::Xs)
                                                .color(theme.error)
                                                .into_any_element(),
                                        };
                                        HStack::new()
                                            .spacing(StackSpacing::Xs)
                                            .align(StackAlign::Center)
                                            .child(
                                                Text::new(format!("Mic {}:", mic_idx + 1))
                                                    .size(TextSize::Xs)
                                                    .color(theme.text_secondary),
                                            )
                                            .child(icon_el)
                                            .into_any_element()
                                    }),
                                ),
                            ));
                        }
                    }

                    row.into_any_element()
                },
            ))
            .into_any_element()
    }

    /// Render capture action buttons (redo and load from file)
    pub(super) fn render_capture_redo_actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_state = &state.app.measurement_state.recording_state;
        let is_recording = recording_state.is_recording();
        let view = cx.entity().clone();

        let has_recordings = recording_state
            .channel_recordings
            .iter()
            .any(|r| r.state == ChannelRecordingState::Done);

        HStack::new()
            .spacing(StackSpacing::Sm)
            .child(
                Button::new("redo_recordings", translations.recording_redo_all)
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .disabled(!has_recordings || is_recording)
                    .theme(theme.to_button_theme())
                    .on_click({
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.reset_all_recordings(cx);
                            });
                        }
                    }),
            )
            .child(
                Button::new("load_from_file", translations.recording_load_from_file)
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .disabled(is_recording)
                    .theme(theme.to_button_theme())
                    .on_click({
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.load_recordings_from_file(cx);
                            });
                        }
                    }),
            )
    }

    // ==========================================================================
    // Recording control methods
    // ==========================================================================

    pub(crate) fn imported_retake_device_channels(&self, cx: &Context<Self>) -> (usize, usize) {
        let state = self.state.read(cx);
        let rec = &state.app.measurement_state.recording_state;
        let outputs = state
            .app
            .audio_device_state
            .output_devices
            .iter()
            .find(|device| device.name == rec.playback_config.device_name)
            .and_then(|device| device.default_config.as_ref())
            .map_or(0, |config| config.channels as usize);
        let inputs = state
            .app
            .audio_device_state
            .input_devices
            .iter()
            .find(|device| device.name == rec.recording_config.device_name)
            .and_then(|device| device.default_config.as_ref())
            .map_or(0, |config| config.channels as usize);
        (outputs, inputs)
    }

    /// Imported sources require an explicit, still-valid physical route.
    fn require_capture_routing(&mut self, index: Option<usize>, cx: &mut Context<Self>) -> bool {
        let (outputs, inputs) = self.imported_retake_device_channels(cx);
        self.state.update(cx, |state, cx| {
            let text =
                crate::app::i18n::TakeReviewTranslations::for_language(state.app.ui_state.language);
            let rec = &mut state.app.measurement_state.recording_state;
            if rec.has_imported_takes()
                && index
                    .and_then(|index| rec.validated_imported_route(index, outputs, inputs))
                    .is_none()
            {
                rec.auto_record_remaining = false;
                rec.set_status(
                    text.imported_routing_required,
                    crate::app::types::recording::RecordingStatusSeverity::Warning,
                );
                cx.notify();
                false
            } else {
                if rec.has_imported_takes() {
                    rec.auto_record_remaining = false;
                }
                true
            }
        })
    }

    /// Start recording all channels sequentially
    pub fn start_recording_all_channels(&mut self, cx: &mut Context<Self>) {
        if self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .pending_field_retake
            .is_some()
            || self
                .state
                .read(cx)
                .app
                .measurement_state
                .recording_state
                .pending_field_registration
                .is_some()
        {
            return;
        }
        if !self.require_capture_routing(None, cx) {
            return;
        }

        // Enable auto-record mode and clear all previous results upfront
        // so the evaluating graphs don't show stale data from a prior session.
        self.state.update(cx, |state, _| {
            state
                .app
                .measurement_state
                .recording_state
                .auto_record_remaining = true;
            for rec in &mut state
                .app
                .measurement_state
                .recording_state
                .channel_recordings
            {
                rec.state = ChannelRecordingState::Empty;
                rec.result = None;
            }
        });

        // Start with the first channel
        self.start_recording_channel(0, cx);

        log::info!("Starting auto-record mode - all channels will be recorded sequentially");
    }

    /// Start recording a speaker (all mics captured simultaneously).
    ///
    /// `channel_idx` is a vec index into `channel_recordings` — any entry belonging
    /// to the target speaker works (typically the first one for that speaker).
    /// With a single mic this behaves exactly as before; with N mics it captures
    /// all N input channels in one pass and populates every mic entry for the speaker.
    #[allow(
        clippy::type_complexity,
        reason = "Widget callbacks retain their typed GPUI handler signatures"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub fn start_recording_channel(&mut self, channel_idx: usize, cx: &mut Context<Self>) {
        struct RecParams {
            signal_type: SignalType,
            duration_secs: f32,
            level_db: f32,
            sweep_start_freq: f32,
            sweep_end_freq: f32,
            bass_octave_duration_s: f32,
            pre_silence_s: f32,
            post_silence_s: Option<f32>,
            output_device: String,
            input_device: String,
            output_channel: u16,
            output_stream_width: Option<u16>,
            sample_rate: u32,
            speaker_name: String,
            recording_directory: Option<String>,
            mics: Vec<MicInfo>,
            ctc_strategy: crate::app::types::CtcMatrixExportStrategy,
            num_sweeps: u16,
            #[cfg(feature = "dev-api")]
            qa_capture: Option<QaCaptureRun>,
        }

        #[derive(Clone)]
        struct MicInfo {
            vec_idx: Option<usize>,
            #[allow(
                dead_code,
                reason = "UI hooks and feature-gated state are retained across application configurations"
            )]
            mic_index: usize,
            is_loopback: bool,
            speaker_index: usize,
            mic_position_index: usize,
            input_channel: u16,
            calibration: Option<String>,
            safe_name: String,
        }

        use sotf_audio_player::recording_helpers::{
            resolve_mic_calibration, sanitize_recording_name, signal_type_for,
        };

        use sotf_audio_player::signal_recorder::SignalType;

        if self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .pending_field_registration
            .is_some()
        {
            return;
        }

        let pending = self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .pending_field_retake
            .clone();
        if let Some(pending) = pending {
            let preset = self.field_retake_preset_id(cx);
            let (outputs, inputs) = self.imported_retake_device_channels(cx);
            let report_valid = sotf_report_host::load_saved_bundle(&pending.graph_path)
                .map_err(|error| error.to_string())
                .and_then(|bundle| {
                    bundle
                        .field_retake_requests(&pending.report_path)
                        .map_err(|error| error.to_string())
                })
                .and_then(|requests| {
                    if requests.contains(&pending.request) {
                        Ok(())
                    } else {
                        Err("The report or retake is stale".into())
                    }
                });
            let validation = report_valid.and_then(|()| {
                let state = self.state.read(cx);
                let rec = &state.app.measurement_state.recording_state;
                rec.validate_field_retake(&pending.request, &pending.registry, preset)
                    .and_then(|(index, output, microphone)| {
                        if index != channel_idx
                            || u16::try_from(output).ok().is_none_or(|out| {
                                rec.validated_imported_route(index, outputs, inputs)
                                    != Some((out, microphone))
                            })
                        {
                            return Err(
                                "The selected capture no longer matches the registered retake"
                                    .into(),
                            );
                        }
                        Ok(())
                    })
            });
            if let Err(error) = validation {
                self.state.update(cx, |state, cx| {
                    state.app.measurement_state.recording_state.set_status(
                        error,
                        crate::app::types::recording::RecordingStatusSeverity::Error,
                    );
                    cx.notify();
                });
                return;
            }
            self.state.update(cx, |state, _| {
                state
                    .app
                    .measurement_state
                    .recording_state
                    .pending_field_retake = None;
            });
        }

        if !self.require_capture_routing(Some(channel_idx), cx) {
            return;
        }
        if self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .workflow_is_busy()
        {
            return;
        }
        let (outputs, inputs) = self.imported_retake_device_channels(cx);
        let imported_route = self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .validated_imported_route(channel_idx, outputs, inputs);
        if imported_route.is_some()
            && let Err(error) = self.ensure_named_recording_directory(cx)
        {
            self.state.update(cx, |state, cx| {
                state.app.measurement_state.recording_state.set_status(
                    format!("Failed to prepare output directory: {error}"),
                    crate::app::types::recording::RecordingStatusSeverity::Error,
                );
                cx.notify();
            });
            return;
        }

        self.state.update(cx, |state, _| {
            state
                .app
                .measurement_state
                .recording_state
                .prepare_capture_inputs();
        });

        // --- Gather parameters from state ---

        #[cfg(feature = "dev-api")]
        let qa_capture = self.state.update(cx, |state, _| {
            let recording = &mut state.app.measurement_state.recording_state;
            let fixture = recording.qa_fake_capture.as_mut()?;
            Some(QaCaptureRun {
                profile: fixture.profile,
                fault: fixture.fault.take(),
            })
        });

        let channels_valid = {
            let state = self.state.read(cx);
            let recording = &state.app.measurement_state.recording_state;
            recording
                .playback_config
                .channel_mappings
                .iter()
                .all(|mapping| u16::try_from(mapping.interface_channel()).is_ok())
                && recording
                    .recording_config
                    .channel_mappings
                    .iter()
                    .all(|&channel| u16::try_from(channel).is_ok())
                && recording
                    .recording_config
                    .ctc_loopback_input_channel
                    .is_none_or(|channel| u16::try_from(channel).is_ok())
        };
        if !channels_valid {
            self.state.update(cx, |state, cx| {
                state.app.measurement_state.recording_state.set_status(
                    "Channel exceeds the capture channel range".to_string(),
                    crate::app::types::recording::RecordingStatusSeverity::Error,
                );
                cx.notify();
            });
            return;
        }
        let params = {
            let state = self.state.read(cx);
            let rec_state = &state.app.measurement_state.recording_state;

            let Some(channel) = rec_state.channel_recordings.get(channel_idx) else {
                log::error!("Invalid channel index: {channel_idx}");
                return;
            };

            let speaker_idx = channel.channel_index;
            let position_idx = channel.mic_position_index;
            let sweep_start = channel.sweep_start_freq;
            let sweep_end = channel.sweep_end_freq;

            // Collect all ear-mic entries for this speaker at the current
            // position. Other positions are separate physical mic placements.
            let mut mics: Vec<MicInfo> = rec_state
                .capture_take_indices(channel_idx)
                .into_iter()
                .map(|vi| {
                    let r = &rec_state.channel_recordings[vi];
                    let mic_index = imported_route.map_or(r.mic_index, |(_, mic)| mic);
                    let input_ch = u16::try_from(
                        rec_state
                            .recording_config
                            .channel_mappings
                            .get(mic_index)
                            .or_else(|| rec_state.recording_config.channel_mappings.first())
                            .copied()
                            .unwrap_or(0),
                    )
                    .unwrap_or(0);
                    // Per-mic calibration indexed by mic slot, falling back
                    // to the session-global path (B3) — shared helper.
                    let calibration = resolve_mic_calibration(
                        &rec_state.mic_calibration_paths,
                        mic_index,
                        rec_state.mic_calibration_path.as_deref(),
                    );
                    let safe_name = if imported_route.is_some() {
                        format!("imported-{vi}-{}", sanitize_recording_name(&r.channel_name))
                    } else {
                        sanitize_recording_name(&r.channel_name)
                    };
                    MicInfo {
                        vec_idx: Some(vi),
                        mic_index,
                        is_loopback: false,
                        speaker_index: speaker_idx,
                        mic_position_index: position_idx,
                        input_channel: input_ch,
                        calibration,
                        safe_name,
                    }
                })
                .collect();

            if imported_route.is_none()
                && rec_state.recording_config.ctc_matrix_strategy
                    == crate::app::types::CtcMatrixExportStrategy::RawSweep
                && let Some(loopback_input) = rec_state.recording_config.ctc_loopback_input_channel
            {
                let safe_speaker = sanitize_recording_name(&channel.channel_name);
                mics.push(MicInfo {
                    vec_idx: None,
                    mic_index: usize::MAX,
                    is_loopback: true,
                    speaker_index: speaker_idx,
                    mic_position_index: position_idx,
                    input_channel: u16::try_from(loopback_input).unwrap_or(0),
                    calibration: None,
                    safe_name: format!("{}_Pos_{}_Loopback", safe_speaker, position_idx + 1),
                });
            }

            // Map signal type via the shared helper (DelayProbe falls back
            // to Sweep with a warning).
            let signal_type = signal_type_for(rec_state.signal_type);

            // Translate the speaker's interface patch into the stream
            // route for this output device: on PipeWire/Pulse sinks the
            // raw index names whatever position ALSA assigns by stream
            // width, not the speaker (sotf#258). Physical devices keep
            // the patch verbatim.
            let mapping_pairs: Vec<(String, u16)> = rec_state
                .playback_config
                .channel_mappings
                .iter()
                .map(|m| {
                    (
                        m.group_name.clone(),
                        u16::try_from(m.interface_channel()).unwrap_or(0),
                    )
                })
                .collect();
            let (route_indices, route_width) = sotf_audio_player::measurement_output_routes(
                &mapping_pairs,
                &rec_state.playback_config.device_name,
            );
            let output_ch = route_indices.get(speaker_idx).copied().unwrap_or(0);

            let speaker_name = channel.channel_name.find(" (Mic ").map_or_else(
                || channel.channel_name.clone(),
                |pos| channel.channel_name[..pos].to_string(),
            );

            RecParams {
                signal_type,
                duration_secs: rec_state.signal_duration_secs,
                level_db: rec_state.signal_level_db,
                sweep_start_freq: sweep_start,
                sweep_end_freq: sweep_end,
                // GD-Opt sweep shaping (B1): the same model values
                // `build_recording_configuration` persists at save time, so
                // the saved metadata describes the stimulus actually played.
                bass_octave_duration_s: rec_state.bass_octave_duration_s,
                pre_silence_s: rec_state.pre_silence_s,
                post_silence_s: rec_state.post_silence_s,
                output_device: rec_state.playback_config.device_name.clone(),
                input_device: rec_state.recording_config.device_name.clone(),
                output_channel: imported_route.map_or(output_ch, |(output, _)| output),
                output_stream_width: route_width,
                sample_rate: rec_state.playback_config.sample_rate,
                speaker_name,
                recording_directory: rec_state.recording_directory.clone(),
                mics,
                ctc_strategy: if imported_route.is_some() {
                    crate::app::types::CtcMatrixExportStrategy::ImpulseResponse
                } else {
                    rec_state.recording_config.ctc_matrix_strategy
                },
                num_sweeps: rec_state.num_sweeps,
                #[cfg(feature = "dev-api")]
                qa_capture,
            }
        };

        let recording_dir = if let Some(ref dir) = params.recording_directory {
            std::path::PathBuf::from(dir)
        } else {
            let (_, fallback_dir) = crate::app::config::default_recording_paths();
            let Some(fallback_dir) = fallback_dir else {
                log::error!("No recording directory selected");
                self.state.update(cx, |state, _| {
                    let rec_state = &mut state.app.measurement_state.recording_state;
                    rec_state.status_message =
                        "Please select a recording directory in the Configuration step".to_string();
                    rec_state.status_severity =
                        crate::app::types::recording::RecordingStatusSeverity::Error;
                    // Hard failure before spawn: end the batch, mirroring
                    // the async error arms (task-9 review C8).
                    rec_state.auto_record_remaining = false;
                });
                cx.notify();
                return;
            };
            let recording_dir = std::path::PathBuf::from(&fallback_dir);
            self.state.update(cx, |state, _| {
                state
                    .app
                    .measurement_state
                    .recording_state
                    .recording_directory = Some(fallback_dir);
            });
            recording_dir
        };

        // Ensure the recording directory exists before writing WAV/CSV files
        if let Err(e) = std::fs::create_dir_all(&recording_dir) {
            log::error!(
                "Failed to create recording directory {}: {e}",
                recording_dir.display()
            );
            self.state.update(cx, |state, _| {
                let rec_state = &mut state.app.measurement_state.recording_state;
                rec_state.status_message = format!("Cannot create recording directory: {e}");
                rec_state.status_severity =
                    crate::app::types::recording::RecordingStatusSeverity::Error;
                // Hard failure before spawn: end the batch (task-9 review C8).
                rec_state.auto_record_remaining = false;
            });
            cx.notify();
            return;
        }

        // Mark all mic entries for this speaker as Recording and clear old results
        // so the evaluating graphs reset immediately (not showing stale data).
        // R8: reset the cancel flag so a stale request cannot abort this
        // run, and hand a clone to the capture task (mirrors the probe /
        // bass-anchor / SPL cancel pattern).
        let mic_vec_indices: Vec<usize> = params.mics.iter().filter_map(|m| m.vec_idx).collect();
        let cancel_flag = self.state.update(cx, |state, _| {
            let rec_state = &mut state.app.measurement_state.recording_state;
            rec_state.reset_sweep_cancel();
            for &vi in &mic_vec_indices {
                rec_state.invalidate_take(vi);
                if let Some(recording) = rec_state.channel_recordings.get_mut(vi) {
                    recording.state = ChannelRecordingState::Recording;
                    recording.result = None; // Clear old result so graphs reset
                }
            }
            std::sync::Arc::clone(&rec_state.sweep_cancel_requested)
        });
        let (capture_generation, level_meter) = self.state.update(cx, |state, _| {
            let rec_state = &mut state.app.measurement_state.recording_state;
            // Task 10: bump the capture generation so a still-finishing OLD
            // capture task (cancel-poll window) cannot apply its results to
            // THIS capture's channels.
            rec_state.capture_generation += 1;
            rec_state.current_recording_channel = Some(channel_idx);
            rec_state.status_message = format!("Recording {}...", params.speaker_name);
            rec_state.status_severity =
                crate::app::types::recording::RecordingStatusSeverity::Working;
            rec_state.recording_progress = 0.0;
            // Fresh live level meter for this take; the capture callback
            // feeds it and the UI poll task below renders it.
            let level_meter =
                std::sync::Arc::new(sotf_audio_player::signal_recorder::CaptureLevelMeter::new());
            rec_state.live_level_meter = Some(std::sync::Arc::clone(&level_meter));
            rec_state.live_level = None;
            rec_state.last_take_level = None;
            (rec_state.capture_generation, level_meter)
        });
        cx.notify();

        // Log the exact parameters for diagnostics
        log::warn!(
            "Recording params: speaker={}, speaker_idx={}, output_ch={}, sweep={:.0}-{:.0}Hz, sr={}, level={:.1}dB, mics={}, mic_vec_indices={:?}",
            params.speaker_name,
            // Re-read speaker_idx from the first mic entry
            params.mics.first().map_or(999, |m| { m.speaker_index }),
            params.output_channel,
            params.sweep_start_freq,
            params.sweep_end_freq,
            params.sample_rate,
            params.level_db,
            params.mics.len(),
            mic_vec_indices,
        );

        // Build per-mic paths
        let wav_paths: Vec<std::path::PathBuf> = params
            .mics
            .iter()
            .map(|m| recording_dir.join(format!("{}.wav", m.safe_name)))
            .collect();
        let csv_paths: Vec<std::path::PathBuf> = params
            .mics
            .iter()
            .map(|m| recording_dir.join(format!("{}.csv", m.safe_name)))
            .collect();
        let input_channels: Vec<u16> = params.mics.iter().map(|m| m.input_channel).collect();
        let mic_calibrations: Vec<Option<String>> =
            params.mics.iter().map(|m| m.calibration.clone()).collect();

        let weak_state = self.state.downgrade();
        let weak_view = cx.weak_entity();
        let duration_secs = params.duration_secs;
        let level_db = params.level_db;
        let bass_octave_duration_s = params.bass_octave_duration_s;
        let pre_silence_s = params.pre_silence_s;
        let post_silence_s = params.post_silence_s;
        let ctc_strategy = params.ctc_strategy;
        let capture_recording_dir = recording_dir.clone();
        let mics = params.mics.clone();
        let speaker_name = params.speaker_name.clone();
        let signal_type = params.signal_type;
        let sweep_start_freq = params.sweep_start_freq;
        let sweep_end_freq = params.sweep_end_freq;
        let output_channel = params.output_channel;
        let output_stream_width = params.output_stream_width;
        let output_device = params.output_device.clone();
        let input_device = params.input_device.clone();
        let sample_rate = params.sample_rate;
        let num_sweeps = params.num_sweeps;
        let capture_level_meter = std::sync::Arc::clone(&level_meter);
        #[cfg(feature = "dev-api")]
        let qa_capture = params.qa_capture;

        cx.spawn(async move |_, cx| {
            use sotf_audio_player::recording_helpers::{
                check_low_measured_level, dropout_warning, low_measured_level_warning,
                summarize_take_quality, take_verdict_text,
            };
            let capture_mics = mics.clone();
            let capture_wav_paths = wav_paths.clone();
            let capture_csv_paths = csv_paths.clone();
            let capture_speaker_name = speaker_name.clone();
            let capture_sweep_start_freq = sweep_start_freq;
            let capture_sweep_end_freq = sweep_end_freq;
            let capture_executor = cx.background_executor();
            let executor_level_meter = std::sync::Arc::clone(&capture_level_meter);
            let results = capture_executor
                .spawn(async move {


                    // Preparation runs on this executor thread, not the
                    // UI thread: stimulus synthesis, the effective
                    // acquisition snapshot, the temp WAV write, and the
                    // CTC reference sweep persistence. Failures return
                    // through the same error path as capture failures.
                    use sotf_audio_player::recording_helpers::{
                        capture_signal_params, effective_acquisition_config,
                        measurement_amplitude,
                    };
                    use sotf_audio_player::signal_recorder::{
                        prepare_measurement_signal, write_temp_wav,
                    };
                    let amplitude = measurement_amplitude(f64::from(level_db));
                    let sig_params = capture_signal_params(
                        signal_type,
                        capture_sweep_start_freq,
                        capture_sweep_end_freq,
                        amplitude,
                        Some(bass_octave_duration_s),
                        Some(pre_silence_s),
                        post_silence_s,
                    );
                    let reference_signal = match prepare_measurement_signal(
                        signal_type,
                        &sig_params,
                        duration_secs,
                        sample_rate,
                    ) {
                        Ok(signal) => signal,
                        Err(error) => return Err(error),
                    };
                    let captured_stimulus_config = effective_acquisition_config(
                        signal_type,
                        &sig_params,
                        duration_secs,
                        sample_rate,
                    )
                    .map_err(|error| {
                        log::warn!(
                            "Could not snapshot effective recording stimulus: {error}"
                        );
                        error
                    })
                    .ok();
                    let temp_wav = match write_temp_wav(&reference_signal, sample_rate, 1) {
                        Ok(file) => file,
                        Err(error) => return Err(error),
                    };
                    let temp_wav_path = temp_wav.path().to_path_buf();
                    // Kept alive until the capture calls below finish.
                    let temp_wav_guard = &temp_wav;
                    let _ = temp_wav_guard;
                    let ctc_reference = if ctc_strategy
                        == crate::app::types::CtcMatrixExportStrategy::RawSweep
                    {
                        let reference_path =
                            capture_recording_dir.join("ctc_reference_sweep.wav");
                        match sotf_audio_player::signal_recorder::write_wav_file(
                            &reference_path,
                            &reference_signal,
                            sample_rate,
                            1,
                        ) {
                            Ok(()) => Some((
                                reference_path.to_string_lossy().to_string(),
                                reference_signal.len() as f32 / sample_rate as f32,
                            )),
                            Err(error) => {
                                log::warn!(
                                    "Failed to persist CTC reference sweep: {error}"
                                );
                                None
                            }
                        }
                    } else {
                        None
                    };

                    let sweep_range = (signal_type == SignalType::Sweep).then_some((capture_sweep_start_freq, capture_sweep_end_freq));
                    let out_dev = if output_device.is_empty() {
                        None
                    } else {
                        Some(output_device.as_str())
                    };
                    let in_dev = if input_device.is_empty() {
                        None
                    } else {
                        Some(input_device.as_str())
                    };
                    let num_mics = capture_mics.len();
                    log::info!(
                        "Starting recording: speaker={capture_speaker_name}, output_ch={output_channel}, {num_mics} mics, input_chs={input_channels:?}",
                    );

                    // Keep production and QA runs on the same analysis path.
                    // The feature-gated wire replaces only the device boundary.
                    macro_rules! capture_with_native_devices {
                        () => {{
                            if num_mics <= 1 {
                                use sotf_audio_player::MeasurementPlayback;
                                use sotf_audio_player::signal_recorder::{
                                    CpalRecorder, SweepRecorder as _,
                                    record_and_analyze_with_recorder,
                                };
                                let mut recorder = CpalRecorder::new("record_and_analyze");
                                recorder.set_level_meter(executor_level_meter.clone());
                                record_and_analyze_with_recorder(
                                    &mut MeasurementPlayback::new_for_device(
                                        true,
                                        "record_and_analyze",
                                        out_dev,
                                    )
                                    .with_stream_width(output_stream_width),
                                    &mut recorder,
                                    &temp_wav_path,
                                    &capture_wav_paths[0],
                                    &reference_signal,
                                    sample_rate,
                                    &capture_csv_paths[0],
                                    output_channel,
                                    input_channels[0],
                                    out_dev,
                                    in_dev,
                                    mic_calibrations[0].as_deref(),
                                    sweep_range,
                                    num_sweeps,
                                    Some(cancel_flag),
                                )
                                .map(|capture| vec![capture])
                            } else {
                                use sotf_audio_player::MeasurementPlayback;
                                use sotf_audio_player::signal_recorder::{
                                    CpalRecorder, SweepRecorder as _,
                                    record_and_analyze_with_multi_recorder,
                                };
                                let mut recorder =
                                    CpalRecorder::new("record_and_analyze_multi");
                                recorder.set_level_meter(executor_level_meter.clone());
                                record_and_analyze_with_multi_recorder(
                                    &mut MeasurementPlayback::new_for_device(
                                        false,
                                        "record_and_analyze_multi",
                                        out_dev,
                                    )
                                    .with_stream_width(output_stream_width),
                                    &mut recorder,
                                    &temp_wav_path,
                                    &capture_wav_paths,
                                    &reference_signal,
                                    sample_rate,
                                    &capture_csv_paths,
                                    output_channel,
                                    &input_channels,
                                    out_dev,
                                    in_dev,
                                    &mic_calibrations,
                                    sweep_range,
                                    num_sweeps,
                                    Some(cancel_flag),
                                )
                            }
                        }};
                    }

                    #[cfg(all(feature = "dev-api", not(target_os = "ios")))]
                    let results: Result<Vec<_>, String> = if let Some(qa_capture) = qa_capture {
                        use sotf_audio_player::signal_recorder::{
                            FakeAudioConfig, FakeAudioProfile, VirtualWire,
                            record_and_analyze_with_multi_recorder,
                            record_and_analyze_with_recorder,
                        };
                        let mut profile = match qa_capture.profile {
                            crate::app::types::recording::QaFakeCaptureProfile::Clean => {
                                FakeAudioProfile::Clean
                            }
                            crate::app::types::recording::QaFakeCaptureProfile::HighThd => {
                                FakeAudioProfile::HighThd
                            }
                            crate::app::types::recording::QaFakeCaptureProfile::LowSnr => {
                                FakeAudioProfile::LowSnr
                            }
                            crate::app::types::recording::QaFakeCaptureProfile::UnknownEvidence => {
                                FakeAudioProfile::UnknownEvidence
                            }
                            crate::app::types::recording::QaFakeCaptureProfile::Clipping => {
                                FakeAudioProfile::Clipping
                            }
                        };
                        if qa_capture.fault
                            == Some(crate::app::types::recording::QaFakeCaptureFault::Clipping)
                        {
                            profile = FakeAudioProfile::Clipping;
                        }
                        let mut config = FakeAudioConfig::for_profile(profile);
                        config.input_channels = input_channels
                            .iter()
                            .map(|channel| *channel as usize + 1)
                            .max()
                            .unwrap_or(1);
                        config.output_channels = output_channel as usize + 1;
                        config.input_devices = if input_device.is_empty() {
                            Vec::new()
                        } else {
                            vec![input_device.clone()]
                        };
                        config.output_devices = if output_device.is_empty() {
                            Vec::new()
                        } else {
                            vec![output_device.clone()]
                        };
                        config.has_default_input = input_device.is_empty();
                        config.has_default_output = output_device.is_empty();
                        match qa_capture.fault {
                            Some(crate::app::types::recording::QaFakeCaptureFault::DeviceLost) => {
                                config.fail_input_start = Some(
                                    "Recording error: capture device was disconnected".into(),
                                );
                            }
                            Some(crate::app::types::recording::QaFakeCaptureFault::IoFailure) => {
                                config.fail_input_stop = Some(
                                    "Recording error: unable to write capture data".into(),
                                );
                            }
                            Some(crate::app::types::recording::QaFakeCaptureFault::Clipping)
                            | None => {}
                        }
                        let wire = VirtualWire::new(config);
                        let mut playback = wire.playback("qa_recording");
                        let mut recorder = wire.recorder("qa_recording");
                        {
                            use sotf_audio_player::signal_recorder::SweepRecorder as _;
                            recorder.set_level_meter(std::sync::Arc::clone(&executor_level_meter));
                        };
                        if num_mics <= 1 {
                            record_and_analyze_with_recorder(
                                &mut playback,
                                &mut recorder,
                                &temp_wav_path,
                                &capture_wav_paths[0],
                                &reference_signal,
                                sample_rate,
                                &capture_csv_paths[0],
                                output_channel,
                                input_channels[0],
                                out_dev,
                                in_dev,
                                mic_calibrations[0].as_deref(),
                                sweep_range,
                                num_sweeps,
                                Some(cancel_flag),
                            )
                            .map(|capture| vec![capture])
                        } else {
                            record_and_analyze_with_multi_recorder(
                                &mut playback,
                                &mut recorder,
                                &temp_wav_path,
                                &capture_wav_paths,
                                &reference_signal,
                                sample_rate,
                                &capture_csv_paths,
                                output_channel,
                                &input_channels,
                                out_dev,
                                in_dev,
                                &mic_calibrations,
                                sweep_range,
                                num_sweeps,
                                Some(cancel_flag),
                            )
                        }
                    } else {
                        capture_with_native_devices!()
                    };

                    #[cfg(all(not(feature = "dev-api"), not(target_os = "ios")))]
                    let results: Result<Vec<_>, String> = capture_with_native_devices!();

                    #[cfg(target_os = "ios")]
                    let results: Result<Vec<sotf_audio::signal_recorder::CaptureAnalysis>, String> = {
                        let _ = &cancel_flag;
                        let _ = num_sweeps;
                        Err("Recording not available on iOS".to_string())
                    };
                    match results {
                        Ok(captures) => {
                            Ok((captures, captured_stimulus_config, ctc_reference))
                        }
                        Err(error) => Err(error),
                    }
                })
                .await;

            // Update state with results
            let Some(state_entity) = weak_state.upgrade() else { return; };
            let next_action = state_entity.update(&mut cx.clone(), |state, _| {
                    // Stale-completion guard (task 10): if the user stopped
                    // and possibly restarted the capture while this task was
                    // finishing (the engine polls the cancel flag at ~50 ms),
                    // these results belong to a dead capture. Applying them
                    // would mark the NEW capture's channels Done with the OLD
                    // task's data, so drop them entirely.
                    if !state
                        .app
                        .measurement_state
                        .recording_state
                        .is_current_capture(capture_generation)
                    {
                        log::warn!(
                            "Discarding stale capture completion (task generation {}, current {})",
                            capture_generation,
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .capture_generation
                        );
                        return BatchNextAction::Hold;
                    }
                    // This capture is over: stop the live meter and keep
                    // the final level verdict for gain guidance.
                    {
                        let rec_state =
                            &mut state.app.measurement_state.recording_state;
                        rec_state.live_level_meter = None;
                        rec_state.live_level = None;
                        if results.is_ok() {
                            rec_state.last_take_level =
                                Some(capture_level_meter.snapshot());
                        }
                    }
                    let should_continue = match results {
                        Ok((analysis_results, captured_stimulus_config, ctc_reference)) => {
                            if let Some((path, duration_s)) = ctc_reference {
                                let rec_state =
                                    &mut state.app.measurement_state.recording_state;
                                rec_state.ctc_reference_sweep_path = Some(path);
                                rec_state.ctc_reference_sweep_duration_s = Some(duration_s);
                            }
                            let mut any_low_signal = false;
                            let mut any_review = false;
                            let mut first_verdict: Option<String> = None;
                            let mut max_dropped: u64 = 0;

                            for (mic_i, capture) in
                                analysis_results.into_iter().enumerate()
                            {
                                // Per-take quality gate: summarize before
                                // moving the analysis result; untrustworthy
                                // takes are parked as ReviewNeeded.
                                let quality = summarize_take_quality(&capture);
                                log::info!(
                                    "Recording quality summary for {}: {}",
                                    mics[mic_i].safe_name,
                                    take_verdict_text(&quality)
                                );
                                let needs_review = !quality.trustworthy;
                                let analysis_result = capture.result;
                                let mic = &mics[mic_i];
                                let mic_name = &mics[mic_i].safe_name;

                                // R10: post-capture level check via the
                                // shared helper — averages the transfer
                                // function over this channel's actual sweep
                                // band (not a hardcoded range, so LFE
                                // channels are judged on 20-500 Hz).
                                if let Some(avg_spl) = check_low_measured_level(
                                    &analysis_result.frequencies,
                                    &analysis_result.spl_db,
                                    sweep_start_freq,
                                    sweep_end_freq,
                                ) {
                                    any_low_signal = true;
                                    log::warn!(
                                        "Low measured level: {mic_name} band average = {avg_spl:.1} dB",
                                    );
                                }

                                let thd_db = RecordingResult::compute_thd_db_series(
                                    &analysis_result.spl_db,
                                    Some(&analysis_result.thd_percent),
                                    Some(&analysis_result.harmonic_distortion_db),
                                );
                                let rec_result = RecordingResult {
                                    // Actual negotiated capture rate from
                                    // the engine, not the requested wizard
                                    // rate (they differ when the input
                                    // device negotiates another rate).
                                    sample_rate_hz: Some(capture.analysis_sample_rate),
                                    channel: mic.vec_idx.unwrap_or(usize::MAX),
                                    wav_path: Some(wav_paths[mic_i].to_string_lossy().to_string()),
                                    csv_path: Some(csv_paths[mic_i].to_string_lossy().to_string()),
                                    frequencies: analysis_result.frequencies,
                                    magnitude_db: analysis_result.spl_db,
                                    phase_deg: analysis_result.phase_deg,
                                    impulse_response: Some(analysis_result.impulse_response),
                                    impulse_time_ms: Some(analysis_result.impulse_time_ms),
                                    excess_group_delay_ms: Some(
                                        analysis_result.excess_group_delay_ms,
                                    ),
                                    thd_percent: Some(analysis_result.thd_percent),
                                    harmonic_distortion_db: Some(
                                        analysis_result.harmonic_distortion_db,
                                    ),
                                    thd_db,
                                    compression_db: None,
                                    rt60_ms: Some(analysis_result.rt60_ms),
                                    clarity_c50_db: Some(analysis_result.clarity_c50_db),
                                    clarity_c80_db: Some(analysis_result.clarity_c80_db),
                                    spectrogram_db: Some(analysis_result.spectrogram_db),
                                    quality: Some(quality.clone()),
                                    stimulus_config: captured_stimulus_config.clone(),
                                };

                                if mic.is_loopback {
                                    state
                                        .app
                                        .measurement_state
                                        .recording_state
                                        .transfer_matrix_loopbacks
                                        .retain(|r| {
                                            r.speaker_index != mic.speaker_index
                                                || r.mic_position_index != mic.mic_position_index
                                        });
                                    state
                                        .app
                                        .measurement_state
                                        .recording_state
                                        .transfer_matrix_loopbacks
                                        .push(crate::app::types::TransferMatrixLoopbackRecording {
                                            speaker_index: mic.speaker_index,
                                            mic_position_index: mic.mic_position_index,
                                            wav_path: wav_paths[mic_i]
                                                .to_string_lossy()
                                                .to_string(),
                                        });
                                    continue;
                                }

                                let Some(vi) = mic.vec_idx else {
                                    continue;
                                };
                                max_dropped = max_dropped.max(quality.dropped_samples);
                                if needs_review {
                                    any_review = true;
                                    if first_verdict.is_none() {
                                        first_verdict = Some(take_verdict_text(&quality));
                                    }
                                }
                                if let Some(recording) = state
                                    .app
                                    .measurement_state
                                    .recording_state
                                    .channel_recordings
                                    .get_mut(vi)
                                {
                                    recording.state = if needs_review {
                                        ChannelRecordingState::ReviewNeeded
                                    } else {
                                        ChannelRecordingState::Done
                                    };
                                    recording.result = Some(rec_result);
                                }
                            }

                            state
                                .app
                                .measurement_state
                                .recording_state
                                .noise_floor_warning = any_low_signal.then(|| low_measured_level_warning(&speaker_name));

                            let mut msg = if any_review {
                                format!(
                                    "{} needs review: {} — accept anyway or re-record",
                                    speaker_name,
                                    first_verdict.unwrap_or_default()
                                )
                            } else {
                                format!("{speaker_name} recording complete")
                            };
                            if let Some(dropout) = dropout_warning(max_dropped) {
                                log::warn!("Dropout warning: {dropout}");
                                msg = format!("{msg} — {dropout}");
                            }
                            state.app.measurement_state.recording_state.status_message = msg;
                            state.app.measurement_state.recording_state.status_severity =
                                if any_review || any_low_signal || max_dropped > 0 {
                                    crate::app::types::recording::RecordingStatusSeverity::Warning
                                } else {
                                    crate::app::types::recording::RecordingStatusSeverity::Success
                                };

                            // The batch advance is decided below by
                            // `batch_next_action`, which re-checks the batch
                            // flag, in-flight captures, and parked takes.
                            // `auto_record_remaining` deliberately stays set
                            // while takes are parked for review (task-9
                            // review R1): it is the batch intent the accept
                            // and re-record paths resume from.
                            true
                        }
                        Err(e) if e == sotf_audio::signal_recorder::CANCELLED_ERR => {
                            // R8: user-requested cancel (Stop button) —
                            // return channels to Empty (idle), not Error,
                            // mirroring the probe/SPL/bass-anchor flows.
                            log::info!("Recording cancelled by user");
                            for mic in &mics {
                                let Some(vec_idx) = mic.vec_idx else {
                                    continue;
                                };
                                if let Some(recording) = state
                                    .app
                                    .measurement_state
                                    .recording_state
                                    .channel_recordings
                                    .get_mut(vec_idx)
                                    && recording.state == ChannelRecordingState::Recording
                                {
                                    recording.state = ChannelRecordingState::Empty;
                                }
                            }
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .noise_floor_warning = None;
                            state.app.measurement_state.recording_state.status_message =
                                "Recording cancelled".to_string();
                            state.app.measurement_state.recording_state.status_severity =
                                crate::app::types::recording::RecordingStatusSeverity::Idle;
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .auto_record_remaining = false;
                            false
                        }
                        Err(e) => {
                            log::error!("Recording failed: {e}");
                            for mic in &mics {
                                let Some(vec_idx) = mic.vec_idx else {
                                    continue;
                                };
                                if let Some(recording) = state
                                    .app
                                    .measurement_state
                                    .recording_state
                                    .channel_recordings
                                    .get_mut(vec_idx)
                                {
                                    recording.state = ChannelRecordingState::Error;
                                }
                            }
                            // Clear any stale low-level warning from a
                            // previous take — a failed retake must not
                            // leave it behind.
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .noise_floor_warning = None;
                            state.app.measurement_state.recording_state.status_message =
                                format!("Recording error: {e}");
                            state.app.measurement_state.recording_state.status_severity =
                                crate::app::types::recording::RecordingStatusSeverity::Error;
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .auto_record_remaining = false;
                            false
                        }
                    };

                    state
                        .app
                        .measurement_state
                        .recording_state
                        .current_recording_channel = None;
                    state
                        .app
                        .measurement_state
                        .recording_state
                        .recording_progress = 1.0;

                    // Advance the batch from the position whose capture
                    // just finished. Do NOT use `current_position()` here:
                    // once a position is fully Done it has already advanced
                    // to the next seat, which would skip the move-position
                    // prompt and record it without the mics being moved.
                    let finished_position =
                        mics.first().map_or(0, |m| m.mic_position_index);
                    if should_continue {
                        state
                            .app
                            .measurement_state
                            .recording_state
                            .batch_next_action(finished_position)
                    } else {
                        BatchNextAction::Hold
                    }
                });

            match next_action {
                BatchNextAction::StartChannel(next_idx) => {
                    log::info!("Auto-recording: starting next speaker at idx {next_idx}");
                    let _ = weak_view.update(cx, |view, cx| {
                        view.start_recording_channel(next_idx, cx);
                    });
                }
                BatchNextAction::PromptMovePosition { finished_position } => {
                    // Pause auto-record and ask the user to move the
                    // microphones to the next seat. The modal's Continue
                    // button resumes by calling start_recording_channel
                    // for the first speaker at the next position.
                    log::info!(
                        "Auto-recording: position {} done; prompting user to move mics to position {}",
                        finished_position + 1,
                        finished_position + 2
                    );
                    let _ = weak_view.update(cx, |view, cx| {
                        view.state.update(cx, |state, _| {
                            let rec_state =
                                &mut state.app.measurement_state.recording_state;
                            rec_state.move_position_modal_open = true;
                            rec_state.pending_next_position = Some(finished_position);
                            rec_state.status_message = format!(
                                "Move microphones to position {} and click Continue",
                                finished_position + 2
                            );
                            rec_state.status_severity =
                                crate::app::types::recording::RecordingStatusSeverity::Working;
                        });
                        cx.notify();
                    });
                }
                BatchNextAction::Save => {
                    log::info!("Auto-recording complete - all channels captured");
                    let _ = weak_view.update(cx, |view, cx| {
                        view.state.update(cx, |state, _| {
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .auto_record_remaining = false;
                        });
                        // Auto-save recordings.json with all channel data
                        view.save_recordings(cx);
                        cx.notify();
                    });
                }
                BatchNextAction::Hold => {
                    // ReviewNeeded and terminal-error states are written on
                    // the background capture completion path. Notify GPUI so
                    // their Accept/retry controls are rendered immediately.
                    let _ = weak_view.update(cx, |_view, cx| cx.notify());
                }
            }

        })
        .detach();

        // Poll the live level meter at UI cadence while this take's
        // meter is the installed one; the loop exits when the take ends
        // (meter cleared/replaced) or the view goes away.
        {
            let poll_meter = std::sync::Arc::clone(&level_meter);
            let weak_poll_view = cx.weak_entity();
            cx.spawn(async move |_, cx| {
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(100))
                        .await;
                    let still_current = weak_poll_view.update(cx, |view, cx| {
                        let current = view.state.update(cx, |state, _| {
                            let rec = &mut state.app.measurement_state.recording_state;
                            let current = rec
                                .live_level_meter
                                .as_ref()
                                .is_some_and(|meter| std::sync::Arc::ptr_eq(meter, &poll_meter));
                            if current {
                                rec.live_level = Some(poll_meter.snapshot());
                            }
                            current
                        });
                        if current {
                            cx.notify();
                        }
                        current
                    });
                    if !matches!(still_current, Ok(true)) {
                        break;
                    }
                }
            })
            .detach();
        };

        log::info!("Recording started for speaker {}", params.speaker_name);
    }

    /// Stop all recording
    pub(super) fn stop_recording(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            // R8: signal the in-flight engine capture to abort; it returns
            // Err(CANCELLED_ERR), which the result handler maps to idle.
            state
                .app
                .measurement_state
                .recording_state
                .request_sweep_cancel();
            // Task 10: invalidate any in-flight capture task — its late
            // completion must not resurrect results onto the reset channels.
            state
                .app
                .measurement_state
                .recording_state
                .capture_generation += 1;
            state
                .app
                .measurement_state
                .recording_state
                .current_recording_channel = None;
            state
                .app
                .measurement_state
                .recording_state
                .recording_progress = 0.0;
            state.app.measurement_state.recording_state.live_level_meter = None;
            state.app.measurement_state.recording_state.live_level = None;
            state.app.measurement_state.recording_state.status_message =
                "Recording stopped".to_string();
            state.app.measurement_state.recording_state.status_severity =
                crate::app::types::recording::RecordingStatusSeverity::Idle;
            state
                .app
                .measurement_state
                .recording_state
                .auto_record_remaining = false; // Disable auto-record mode

            // Reset any channels that were recording back to empty
            for recording in &mut state
                .app
                .measurement_state
                .recording_state
                .channel_recordings
            {
                if recording.state == ChannelRecordingState::Recording {
                    recording.state = ChannelRecordingState::Empty;
                }
            }
        });
        cx.notify();

        log::info!("Recording stopped - auto-record mode disabled");
    }

    /// Reset all recordings to empty state
    pub(super) fn reset_all_recordings(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            // Task 10: invalidate in-flight capture completions (see
            // stop_recording).
            state
                .app
                .measurement_state
                .recording_state
                .capture_generation += 1;
            state
                .app
                .measurement_state
                .recording_state
                .probe_capture
                .next_capture_generation();
            state
                .app
                .measurement_state
                .recording_state
                .spl_calibration_capture
                .next_capture_generation();
            state
                .app
                .measurement_state
                .recording_state
                .bass_anchor_capture
                .next_capture_generation();
            for recording in &mut state
                .app
                .measurement_state
                .recording_state
                .channel_recordings
            {
                recording.state = ChannelRecordingState::Empty;
                recording.result = None;
            }
            state
                .app
                .measurement_state
                .recording_state
                .current_recording_channel = None;
            state
                .app
                .measurement_state
                .recording_state
                .recording_progress = 0.0;
            state.app.measurement_state.recording_state.clear_status();
            state
                .app
                .measurement_state
                .recording_state
                .auto_record_remaining = false;
        });
        cx.notify();

        log::info!("All recordings reset");
    }

    pub(super) fn rewrite_optional_path_to_dir(
        path: &mut Option<String>,
        old_dir: &std::path::Path,
        dir: &std::path::Path,
    ) {
        if let Some(path) = path {
            Self::rewrite_path_to_dir(path, old_dir, dir);
        }
    }

    pub(super) fn rewrite_path_to_dir(
        path: &mut String,
        old_dir: &std::path::Path,
        dir: &std::path::Path,
    ) {
        crate::app::types::recording::RecordingState::rebase_owned_path(path, old_dir, dir);
    }

    /// Make the on-disk recording directory match the Save-step name.
    ///
    /// Capture starts in a timestamped folder so intermediate WAV/CSV files
    /// have somewhere stable to land. At save time the user-facing name wins:
    /// we rename that folder to `<base>/<safe_save_name>` and rewrite cached
    /// absolute paths so CTC/raw-sweep export reads from the moved files.
    pub(super) fn ensure_named_recording_directory(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        let (current_dir, target_dir) = {
            let state = self.state.read(cx);
            let rec = &state.app.measurement_state.recording_state;
            (
                rec.recording_directory.clone(),
                rec.named_recording_directory(),
            )
        };

        let Some(target_dir) = target_dir else {
            return current_dir.ok_or_else(|| "No recording directory set".to_string());
        };

        let target_dir_string = target_dir.to_string_lossy().to_string();
        let Some(current_dir) = current_dir else {
            if let Some(parent) = target_dir.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create '{}': {e}", parent.display()))?;
            }
            // Reserve a fresh destination rather than overwrite an existing session.
            std::fs::create_dir(&target_dir)
                .map_err(|e| format!("failed to create '{}': {}", target_dir.display(), e))?;
            self.state.update(cx, |state, _| {
                state
                    .app
                    .measurement_state
                    .recording_state
                    .recording_directory = Some(target_dir_string.clone());
            });
            return Ok(target_dir_string);
        };

        let current_path = std::path::PathBuf::from(&current_dir);
        if current_path == target_dir {
            return Ok(target_dir_string);
        }

        if let Some(parent) = target_dir.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create '{}': {}", parent.display(), e))?;
        }

        if current_path.exists() {
            if target_dir.exists() {
                return Err(format!(
                    "target directory already exists: {}",
                    target_dir.display()
                ));
            }
            std::fs::rename(&current_path, &target_dir).map_err(|e| {
                format!(
                    "failed to rename '{}' to '{}': {}",
                    current_path.display(),
                    target_dir.display(),
                    e
                )
            })?;
        } else {
            std::fs::create_dir(&target_dir)
                .map_err(|e| format!("failed to create '{}': {}", target_dir.display(), e))?;
        }

        self.state.update(cx, |state, _| {
            let rec = &mut state.app.measurement_state.recording_state;
            rec.recording_directory = Some(target_dir_string.clone());
            for channel in &mut rec.channel_recordings {
                if let Some(result) = &mut channel.result {
                    Self::rewrite_optional_path_to_dir(
                        &mut result.wav_path,
                        &current_path,
                        &target_dir,
                    );
                    Self::rewrite_optional_path_to_dir(
                        &mut result.csv_path,
                        &current_path,
                        &target_dir,
                    );
                }
            }
            Self::rewrite_optional_path_to_dir(
                &mut rec.probe_capture.wav_path,
                &current_path,
                &target_dir,
            );
            Self::rewrite_optional_path_to_dir(
                &mut rec.bass_anchor_capture.wav_path,
                &current_path,
                &target_dir,
            );
            Self::rewrite_optional_path_to_dir(
                &mut rec.ctc_reference_sweep_path,
                &current_path,
                &target_dir,
            );
            for loopback in &mut rec.transfer_matrix_loopbacks {
                Self::rewrite_path_to_dir(&mut loopback.wav_path, &current_path, &target_dir);
            }
        });

        Ok(target_dir_string)
    }

    /// Save recordings to a JSON file in the recording directory
    /// Outputs `roomeq_model::RoomConfig` format compatible with roomeq CLI
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    pub(crate) fn save_recordings(&mut self, cx: &mut Context<Self>) {
        use crate::app::types::RoomEqMeasurementsFile;

        use roomeq_model::OptimizerConfig;

        use roomeq_model::RoomConfig;

        use sotf_audio_player::recording_helpers::RECORDINGS_FILENAME;

        use sotf_audio_player::room_eq_types::{
            DEFAULT_BASS_MANAGEMENT_CROSSOVER_KEY, build_speakers_from_recordings,
            ctc_system_config_for_speaker_names, default_bass_management_crossovers,
            room_eq_channel_is_bass_output,
        };

        if !self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .all_takes_accepted()
            || self
                .state
                .read(cx)
                .app
                .measurement_state
                .recording_state
                .workflow_is_busy()
        {
            self.state.update(cx, |state, cx| {
                let text = crate::app::i18n::DesktopTranslations::for_language(
                    state.app.ui_state.language,
                );
                state.app.ui_state.toast_message =
                    Some(crate::app::ToastMessage::warning(text.recording_incomplete));
                cx.notify();
            });
            return;
        }
        if !self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .session_metadata_is_valid()
        {
            self.state.update(cx, |state, cx| {
                let message = crate::app::i18n::TakeReviewTranslations::dimensions_warning(
                    state.app.ui_state.language,
                );
                state.app.measurement_state.recording_state.set_status(
                    message,
                    crate::app::types::recording::RecordingStatusSeverity::Warning,
                );
                cx.notify();
            });
            return;
        }

        let recording_dir = match self.ensure_named_recording_directory(cx) {
            Ok(dir) => dir,
            Err(e) => {
                log::error!("Failed to prepare recording directory: {e}");
                self.state.update(cx, |state, _| {
                    state.app.measurement_state.recording_state.status_message =
                        format!("Failed to prepare output directory: {e}");
                    state.app.measurement_state.recording_state.status_severity =
                        crate::app::types::recording::RecordingStatusSeverity::Error;
                });
                cx.notify();
                return;
            }
        };

        // Build references after a managed directory rename has rebased the takes.
        let imported_config = {
            let state = self.state.read(cx);
            let rec = &state.app.measurement_state.recording_state;
            rec.imported_session
                .as_ref()
                .map(|imported| {
                    let mut configuration =
                        imported.configuration_with_recordings(&rec.channel_recordings)?;
                    let metadata = configuration
                        .recording_config
                        .get_or_insert_with(Default::default);
                    rec.model
                        .apply_session_metadata(metadata, &rec.metadata_channel_names());
                    metadata
                        .recording_directory
                        .clone_from(&rec.recording_directory);
                    Ok::<_, String>(configuration)
                })
                .transpose()
        };
        let imported_config = match imported_config {
            Ok(configuration) => configuration,
            Err(error) => {
                self.state.update(cx, |state, cx| {
                    state.app.measurement_state.recording_state.set_status(
                        format!("Failed to save: {error}"),
                        crate::app::types::recording::RecordingStatusSeverity::Error,
                    );
                    cx.notify();
                });
                return;
            }
        };

        // Get recordings, recording directory, configuration, and convert to RoomConfig format
        let (
            room_config,
            recording_dir,
            ctc_raw_fallback,
            save_inputs,
            quality_entries,
            stimulus_entries,
        ) = if let Some(configuration) = imported_config {
            let state = self.state.read(cx);
            let rec_state = &state.app.measurement_state.recording_state;
            let channel_names: Vec<String> = rec_state
                .playback_config
                .channel_mappings
                .iter()
                .map(|mapping| mapping.group_name.clone())
                .collect();
            let quality_entries =
                sotf_audio_player::recording_helpers::recording_quality_entries_for_sources(
                    &rec_state.channel_recordings,
                    &channel_names,
                );
            let stimulus_entries =
                sotf_audio_player::recording_helpers::recording_stimulus_entries_from_sources(
                    &rec_state.channel_recordings,
                    &channel_names,
                );
            (
                configuration,
                recording_dir,
                false,
                rec_state.model.save_input_snapshot(),
                quality_entries,
                stimulus_entries,
            )
        } else {
            let state = self.state.read(cx);
            let rec_state = &state.app.measurement_state.recording_state;
            let recordings = &rec_state.channel_recordings;

            let channel_names: Vec<String> = rec_state
                .playback_config
                .channel_mappings
                .iter()
                .map(|m| m.group_name.clone())
                .collect();
            let mic_names = vec!["left_ear".to_string(), "right_ear".to_string()];
            let ctc_strategy = rec_state.recording_config.ctc_matrix_strategy;
            let mut ctc_reference_sweep = None;
            let mut ctc_raw_sweep_range = None;
            let mut ctc_raw_fallback = false;
            let mut ctc_measurements = if ctc_strategy
                == crate::app::types::CtcMatrixExportStrategy::RawSweep
            {
                ctc_reference_sweep = rec_state.ctc_reference_sweep_path.as_ref().map(|path| {
                    std::path::Path::new(path)
                        .strip_prefix(&recording_dir)
                        .map_or_else(
                            |_| std::path::PathBuf::from(path),
                            std::path::Path::to_path_buf,
                        )
                });
                match RoomEqMeasurementsFile::build_ctc_measurements_from_recordings_with_strategy(
                    recordings,
                    &channel_names,
                    &mic_names,
                    rec_state.recording_config.sample_rate,
                    std::path::Path::new(&recording_dir),
                    ctc_strategy,
                    rec_state.recording_config.ctc_loopback_input_channel,
                    &rec_state.transfer_matrix_loopbacks,
                ) {
                    Ok(Some(measurements)) => if let Some(range) =
                        sotf_audio_player::room_eq_types::ctc_uniform_sweep_range_for_measurements(
                            recordings,
                            &channel_names,
                            &measurements,
                        ) {
                        ctc_raw_sweep_range = Some(range);
                        Some(measurements)
                    } else {
                        ctc_raw_fallback = true;
                        log::warn!(
                            "Raw-sweep CTC matrix mixes sweep ranges or references missing recordings; falling back to measured impulse-response export"
                        );
                        None
                    },
                    Ok(None) => {
                        ctc_raw_fallback = true;
                        log::warn!(
                            "Raw-sweep CTC matrix is incomplete; falling back to measured impulse-response export"
                        );
                        None
                    }
                    Err(e) => {
                        ctc_raw_fallback = true;
                        log::warn!("Could not export CTC transfer matrix: {e}");
                        None
                    }
                }
            } else {
                None
            };
            if ctc_measurements.is_none() {
                ctc_measurements =
                    match RoomEqMeasurementsFile::build_ctc_measurements_from_recordings(
                        recordings,
                        &channel_names,
                        &mic_names,
                        rec_state.recording_config.sample_rate,
                        std::path::Path::new(&recording_dir),
                    ) {
                        Ok(measurements) => measurements,
                        Err(e) => {
                            log::warn!("Could not export CTC transfer matrix: {e}");
                            None
                        }
                    };
                ctc_reference_sweep = None;
            }

            // Build recording configuration from current state via the
            // shared builder (B4/B1): sets every field explicitly, persists
            // probe / bass-anchor / SPL results, and only writes the GD-Opt
            // sweep metadata when the actual stimulus is a sweep generated
            // with the same values (see `capture_signal_params` at capture
            // time).
            let recording_config = rec_state.build_recording_configuration(Some(&recording_dir));

            // Group every completed (channel × mic × position) take by
            // channel_index so each output channel produces exactly one
            // SpeakerConfig — multi-mic / multi-position takes become a
            // MeasurementSource::Multiple that roomeq averages into one
            // EQ chain per real channel.
            let speakers = build_speakers_from_recordings(
                recordings,
                &channel_names,
                rec_state.channel_speakers_map_for_save().as_ref(),
            );
            let quality_entries =
                sotf_audio_player::recording_helpers::recording_quality_entries_for_sources(
                    recordings,
                    &channel_names,
                );
            let stimulus_entries =
                sotf_audio_player::recording_helpers::recording_stimulus_entries_from_sources(
                    recordings,
                    &channel_names,
                );

            if speakers.is_empty() {
                log::warn!("No completed recordings to save");
                return;
            }

            let ctc = ctc_measurements.map(|measurements| {
                let raw = ctc_reference_sweep.is_some();
                roomeq_model::CtcConfig {
                    // Off by default — binaural CTC is opt-in, the
                    // CTC stanza is written so the user can flip it
                    // on later without re-recording, but roomeq must
                    // not run the CTC solver until they do.
                    enabled: false,
                    matrix_source: if raw { "raw_sweep" } else { "measured" }.to_string(),
                    measurements: Some(measurements),
                    reference_sweep: ctc_reference_sweep,
                    sweep_duration_s: if raw {
                        // Actual duration of the persisted reference sweep,
                        // recorded at capture time (B1): the octave-scaled
                        // sweep is self-timed, so `signal_duration_secs`
                        // would misdescribe the WAV. `None` (unknown, e.g.
                        // after loading a session) rather than a lie.
                        rec_state.ctc_reference_sweep_duration_s.map(f64::from)
                    } else {
                        None
                    },
                    sweep_start_hz: if raw {
                        ctc_raw_sweep_range.map(|(start, _)| f64::from(start))
                    } else {
                        None
                    },
                    sweep_end_hz: if raw {
                        ctc_raw_sweep_range.map(|(_, end)| f64::from(end))
                    } else {
                        None
                    },
                    ..Default::default()
                }
            });
            // Always emit the system (logical role) map from the
            // recorded speakers, independent of CTC enable state.
            // roomeq uses it to interpret the layout (LFE/sub
            // detection, bass-management routing). Flipping CTC on
            // later does not require re-recording.
            let has_bass_output = speakers
                .keys()
                .any(|name| room_eq_channel_is_bass_output(name));
            let bass_management_crossover =
                has_bass_output.then(|| DEFAULT_BASS_MANAGEMENT_CROSSOVER_KEY.to_string());
            let system = ctc_system_config_for_speaker_names(
                speakers.keys().map(String::as_str),
                bass_management_crossover,
            );
            let crossovers = has_bass_output.then(default_bass_management_crossovers);

            // Build RoomConfig
            let room_config = RoomConfig {
                version: "1.1.0".to_string(),
                system,
                speakers,
                crossovers,
                target_curve: None,
                optimizer: OptimizerConfig::default(),
                provenance: roomeq_model::ProvenanceConfig::default(),
                recording_config: Some(recording_config),
                measured_impulse_responses: std::collections::BTreeMap::default(),
                ctc,
                reporting: None,
                cea2034_cache: None,
            };

            (
                room_config,
                recording_dir,
                ctc_raw_fallback,
                rec_state.model.save_input_snapshot(),
                quality_entries,
                stimulus_entries,
            )
        };

        // Save to recording directory (no dialog needed). B5: canonical
        // session filename shared by all frontends.
        let json_path = std::path::Path::new(&recording_dir).join(RECORDINGS_FILENAME);

        match serde_json::to_string_pretty(&room_config) {
            Ok(json) => {
                if let Err(e) = sotf_audio_player::recording_helpers::save_recording_session_json(
                    &json_path,
                    json.as_bytes(),
                ) {
                    log::error!("Failed to write recordings file: {e}");
                    self.state.update(cx, |state, _| {
                        state.app.measurement_state.recording_state.status_message =
                            format!("Failed to save: {e}");
                        state.app.measurement_state.recording_state.status_severity =
                            crate::app::types::recording::RecordingStatusSeverity::Error;
                    });
                } else {
                    let quality_save_error = sotf_audio_player::recording_helpers::save_recording_quality_sidecar_with_stimuli(
                        &json_path,
                        json.as_bytes(),
                        quality_entries,
                        stimulus_entries,
                    )
                    .err();
                    if let Some(error) = &quality_save_error {
                        log::warn!("Failed to save recording quality evidence: {error}");
                    }
                    log::info!("Recordings saved to {}", json_path.display());
                    self.state.update(cx, |state, _| {
                        state
                            .app
                            .measurement_state
                            .recording_state
                            .take_review
                            .mark_saved(json_path.display().to_string(), save_inputs);
                        let suffix = if ctc_raw_fallback {
                            " (raw-sweep CTC incomplete; saved measured CTC)"
                        } else {
                            ""
                        };
                        let quality_suffix = quality_save_error.as_ref().map_or_default(|error| {
                            format!(" (quality evidence not saved: {error})")
                        });
                        state.app.measurement_state.recording_state.status_message = format!(
                            "Saved to {}{}{}",
                            json_path.display(),
                            suffix,
                            quality_suffix
                        );
                        state.app.measurement_state.recording_state.status_severity =
                            if ctc_raw_fallback || quality_save_error.is_some() {
                                crate::app::types::recording::RecordingStatusSeverity::Warning
                            } else {
                                crate::app::types::recording::RecordingStatusSeverity::Success
                            };
                    });
                }
            }
            Err(e) => {
                log::error!("Failed to serialize recordings: {e}");
                self.state.update(cx, |state, _| {
                    state.app.measurement_state.recording_state.status_message =
                        format!("Failed to serialize: {e}");
                    state.app.measurement_state.recording_state.status_severity =
                        crate::app::types::recording::RecordingStatusSeverity::Error;
                });
            }
        }
        cx.notify();

        log::info!("Save recordings completed");
    }

    /// Load recordings from a JSON file (autoeq `RoomConfig` format)
    pub(crate) fn load_recordings_from_file(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "android")]
        {
            self.state.update(cx, |state, _| {
                state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                    "This file operation is not available on Android yet".to_owned(),
                ));
            });
            cx.notify();
        }
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let weak_state = self.state.downgrade();

            cx.spawn(async move |_, cx| {
                // Open file dialog
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .pick_file()
                    .await;

                if let Some(file) = file {
                    let file_path = file.path().to_path_buf();
                    let file_dir = file_path.parent().map(std::path::Path::to_path_buf);

                    // Get file size
                    let file_size = std::fs::metadata(&file_path).map_or(0, |m| m.len());

                    let Some(state_entity) = weak_state.upgrade() else {
                        return;
                    };

                    let _ = file_size;
                    // Read file content — only the autoeq RoomConfig
                    // format is supported; older RoomEqMeasurementsFile
                    // files surface as a load error.
                    match std::fs::read_to_string(&file_path) {
                        Ok(json) => {
                            Self::load_recordings_internal(
                                state_entity,
                                &mut cx.clone(),
                                &json,
                                &file_path,
                                file_dir,
                            );
                        }
                        Err(e) => {
                            log::error!("Failed to read recordings file: {e}");
                            state_entity.update(&mut cx.clone(), |state, cx| {
                                state.app.measurement_state.recording_state.status_message =
                                    format!("Failed to read: {e}");
                                state.app.measurement_state.recording_state.status_severity =
                                    crate::app::types::recording::RecordingStatusSeverity::Error;
                                cx.notify();
                            });
                        }
                    }
                }
            })
            .detach();

            log::info!("Load recordings from file initiated");
        }
    }

    /// Internal function to load recordings from parsed JSON
    /// Supports the current `RoomConfig` format.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Element builders accept owned snapshots and clone handles into deferred callbacks"
    )]
    pub(crate) fn load_recordings_internal(
        state_entity: Entity<crate::app::state::AppState>,
        cx: &mut gpui::AsyncApp,
        json: &str,
        file_path: &std::path::Path,
        file_dir: Option<std::path::PathBuf>,
    ) {
        let quality_sidecar =
            match sotf_audio_player::recording_helpers::load_recording_quality_sidecar(
                file_path,
                json.as_bytes(),
            ) {
                Ok(sidecar) => sidecar,
                Err(error) => {
                    log::warn!(
                        "Could not load recording quality evidence for {}: {error}",
                        file_path.display()
                    );
                    None
                }
            };
        let imported = sotf_audio_player::recording_types::RecordingImport::from_json(
            json,
            file_dir.as_deref(),
        );
        state_entity.update(cx, |state, cx| {
            let rec = &mut state.app.measurement_state.recording_state;
            match imported {
                Ok(imported) => {
                    let names = imported
                        .channels
                        .iter()
                        .map(|channel| channel.channel_name.clone())
                        .collect::<Vec<_>>();
                    if let Err(error) = rec.model.restore_session_metadata(
                        imported.configuration.recording_config.as_ref(),
                        &names,
                    ) {
                        rec.set_status(
                            format!("Failed to load {}: {error}", file_path.display()),
                            crate::app::types::recording::RecordingStatusSeverity::Error,
                        );
                        cx.notify();
                        return;
                    }
                    let mut recordings = imported.recordings();
                    if let Some(sidecar) = quality_sidecar.as_ref() {
                        for recording in &mut recordings {
                            let (Some(source), Some(result)) = (
                                recording.imported_source.as_ref(),
                                recording.result.as_mut(),
                            ) else {
                                continue;
                            };
                            result.quality = sidecar.quality_for(source).cloned();
                        }
                        sotf_audio_player::recording_helpers::restore_recording_stimuli_from_sidecar(
                            &mut recordings,
                            &names,
                            sidecar,
                        );
                    }
                    sotf_audio_player::recording_helpers::enrich_results_from_take_csvs(
                        &mut recordings,
                    );
                    let count = recordings.len();
                    rec.take_review.clear();
                    rec.channel_recordings = recordings;
                    rec.imported_session = Some(imported);
                    rec.imported_retake_routes.clear();
                            rec.pending_field_retake = None;
                            rec.pending_field_registration = None;
                    rec.imported_route_dropdown = None;
                    rec.imported_route_highlight = None;
                    // Imported source folders are never owned by the wizard.
                    rec.recording_directory = None;
                    rec.save_name = format!(
                        "{}-copy",
                        file_path
                            .file_stem()
                            .and_then(|name| name.to_str())
                            .unwrap_or("recording")
                    );
                    rec.capture_inputs = Some(rec.model.capture_input_snapshot());
                    rec.set_status(
                        format!("Loaded {count} measurements from {}", file_path.display()),
                        crate::app::types::recording::RecordingStatusSeverity::Success,
                    );
                }
                Err(error) => rec.set_status(
                    format!("Failed to load {}: {error}", file_path.display()),
                    crate::app::types::recording::RecordingStatusSeverity::Error,
                ),
            }
            cx.notify();
        });
    }

    /// Render the migration confirmation modal
    /// Using a simple manual modal instead of Dialog component to debug click issues
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(crate) fn render_migration_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let rec_state = &state.app.measurement_state.recording_state;

        let file_path = rec_state.migration_file_path.clone().unwrap_or_default();
        let file_size_mb = rec_state.migration_file_size.unwrap_or(0) as f64 / 1_000_000.0;
        let channel_count = rec_state.migration_channel_count;

        // Extract just the filename for display
        let file_name = std::path::Path::new(&file_path)
            .file_name()
            .map_or_else(|| file_path.clone(), |n| n.to_string_lossy().to_string());

        let view = cx.entity().clone();
        let view2 = view.clone();

        // Simple modal implementation (not using Dialog component)
        // Use a backdrop that only closes on direct clicks (not on child elements)
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                // Backdrop layer - clickable to close
                div()
                    .id("migration-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(theme.feedback.overlay_bg)
                    .on_click({
                        let view = view.clone();
                        move |_event, _window, cx| {
                            log::info!("Backdrop clicked - closing modal");
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    let rec_state =
                                        &mut state.app.measurement_state.recording_state;
                                    rec_state.migration_modal_open = false;
                                    rec_state.migration_pending_json = None;
                                });
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                // Modal container - positioned above backdrop
                div()
                    .id("migration-modal-container")
                    .relative()
                    .w(px(480.0)) // intentional: fixed modal dialog width
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.accent)
                    .rounded(d.r_lg)
                    .shadow_lg()
                    .overflow_hidden()
                    // Header
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(d.card)
                            .py(d.pad_x)
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .text_size(d.text_lg)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(translations.recording_convert_format_title),
                            ),
                    )
                    // Content
                    .child(
                        div().px(d.card).py(d.card).child(
                            VStack::new()
                                .spacing(StackSpacing::Md)
                                .child(
                                    Text::new(translations.recording_older_format)
                                        .size(TextSize::Sm)
                                        .color(theme.text_primary),
                                )
                                .child(
                                    VStack::new()
                                        .spacing(StackSpacing::Xs)
                                        .child(
                                            HStack::new()
                                                .spacing(StackSpacing::Sm)
                                                .child(
                                                    Text::new(translations.recording_file_label)
                                                        .size(TextSize::Xs)
                                                        .color(theme.text_secondary),
                                                )
                                                .child(
                                                    Text::new(file_name)
                                                        .size(TextSize::Xs)
                                                        .color(theme.text_primary),
                                                ),
                                        )
                                        .child(
                                            HStack::new()
                                                .spacing(StackSpacing::Sm)
                                                .child(
                                                    Text::new(translations.recording_size_label)
                                                        .size(TextSize::Xs)
                                                        .color(theme.text_secondary),
                                                )
                                                .child(
                                                    Text::new(format!("{file_size_mb:.2} MB"))
                                                        .size(TextSize::Xs)
                                                        .color(theme.warning),
                                                ),
                                        )
                                        .child(
                                            HStack::new()
                                                .spacing(StackSpacing::Sm)
                                                .child(
                                                    Text::new(
                                                        translations.recording_channels_label,
                                                    )
                                                    .size(TextSize::Xs)
                                                    .color(theme.text_secondary),
                                                )
                                                .child(
                                                    Text::new(format!("{channel_count}"))
                                                        .size(TextSize::Xs)
                                                        .color(theme.text_primary),
                                                ),
                                        ),
                                ),
                        ),
                    )
                    // Footer with buttons
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(d.gap_md)
                            .px(d.card)
                            .py(d.pad_x)
                            .border_t_1()
                            .border_color(theme.border)
                            // Cancel button
                            .child(
                                Button::new("migration-cancel-btn", translations.general_cancel)
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click_event({
                                        let view = view.clone();
                                        move |_event, _window, cx| {
                                            log::info!("Cancel button clicked!");
                                            view.update(cx, |this, cx| {
                                                this.state.update(cx, |state, _| {
                                                    let rec_state = &mut state
                                                        .app
                                                        .measurement_state
                                                        .recording_state;
                                                    rec_state.migration_modal_open = false;
                                                    rec_state.migration_pending_json = None;
                                                });
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            // Convert button
                            .child(
                                Button::new(
                                    "migration-convert-btn",
                                    translations.recording_convert_button,
                                )
                                .variant(ButtonVariant::Primary)
                                .size(ButtonSize::Sm)
                                .theme(theme.to_button_theme())
                                .on_click_event({
                                    move |_event, _window, cx| {
                                        log::info!("Convert button clicked!");
                                        view2.update(cx, |this, cx| {
                                            this.perform_migration(cx);
                                        });
                                    }
                                }),
                            ),
                    ),
            )
    }

    /// Perform the migration from legacy format to new format
    ///
    /// This will:
    /// 1. Back up the original JSON file with a `.bak` extension
    /// 2. Write updated CSV files with full data from the inline JSON
    /// 3. Write a new lightweight JSON file to the original location
    pub(super) fn perform_migration(&mut self, cx: &mut Context<Self>) {
        // Legacy `RoomEqMeasurementsFile` migration is no longer
        // supported — the only on-disk format is `roomeq_model::RoomConfig`.
        // The modal trigger has been disabled, but in case the modal
        // surfaces from stale state, dismiss it cleanly with a message
        // instead of touching the legacy parser.
        self.state.update(cx, |state, _| {
            let rec_state = &mut state.app.measurement_state.recording_state;
            rec_state.migration_modal_open = false;
            rec_state.migration_pending_json = None;
            rec_state.status_message =
                "Legacy file migration is no longer supported. Re-record to regenerate the file."
                    .to_string();
            rec_state.status_severity =
                crate::app::types::recording::RecordingStatusSeverity::Error;
        });
        cx.notify();
    }

    /// Render the "move microphones to next position" modal. Same
    /// manual-modal pattern as `render_migration_modal` (the comment
    /// there explains why we don't use the `Dialog` component here).
    pub(crate) fn render_move_position_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let text = RecordingTranslations::for_language(state.app.ui_state.language);
        let rec_state = &state.app.measurement_state.recording_state;

        // `pending_next_position` is the index of the position the user
        // just *finished*; the next pass is `pending + 1` (one-based).
        let just_finished = rec_state.pending_next_position.unwrap_or(0);
        let next_pos_one_based = just_finished + 2;
        let total_positions = rec_state.recording_config.num_positions.max(1);

        let view = cx.entity().clone();
        let view_cancel = view.clone();

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("move-position-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(theme.feedback.overlay_bg),
            )
            .child(
                div()
                    .id("move-position-modal-container")
                    .relative()
                    .w(px(480.0)) // intentional: fixed modal dialog width
                    .bg(theme.surface)
                    .border_1()
                    .border_color(theme.accent)
                    .rounded(d.r_lg)
                    .shadow_lg()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(d.card)
                            .py(d.pad_x)
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .text_size(d.text_lg)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(format!(
                                        "Move microphones to position {next_pos_one_based} of {total_positions}"
                                    )),
                            ),
                    )
                    .child(
                        div().px(d.card).py(d.card).child(
                            VStack::new().spacing(StackSpacing::Md).child(
                                Text::new(
                                    crate::app::i18n::RecordingWorkflowTranslations::for_language(
                                        state.app.ui_state.language,
                                    )
                                    .move_position_body(next_pos_one_based),
                                )
                                .size(TextSize::Sm)
                                .color(theme.text_primary),
                            ),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(d.gap_md)
                            .px(d.card)
                            .py(d.pad_x)
                            .border_t_1()
                            .border_color(theme.border)
                            .child(
                                Button::new("move-position-cancel-btn", text.cancel_session)
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click_event(move |_event, _window, cx| {
                                        view_cancel.update(cx, |this, cx| {
                                            this.cancel_position_modal(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("move-position-continue-btn", text.continue_action)
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click_event(move |_event, _window, cx| {
                                        view.update(cx, |this, cx| {
                                            this.continue_position_modal(cx);
                                        });
                                    }),
                            ),
                    ),
            )
    }

    /// Resume an auto-record batch parked by the quality gate after the
    /// user accepted the warned takes at `position` (task-9 review R1).
    /// No-op when no batch is in progress, a capture is in flight, or
    /// other takes are still parked. Non-destructive: never clears
    /// existing channel results (unlike `start_recording_all_channels`).
    pub(crate) fn resume_batch_after_review_accept(
        &mut self,
        position: usize,
        cx: &mut Context<Self>,
    ) {
        let action = self.state.update(cx, |state, _| {
            let rec_state = &mut state.app.measurement_state.recording_state;
            let action = rec_state.batch_next_action(position);
            match action {
                BatchNextAction::PromptMovePosition { finished_position } => {
                    rec_state.move_position_modal_open = true;
                    rec_state.pending_next_position = Some(finished_position);
                    rec_state.status_message = format!(
                        "Move microphones to position {} and click Continue",
                        finished_position + 2
                    );
                    rec_state.status_severity =
                        crate::app::types::recording::RecordingStatusSeverity::Working;
                }
                BatchNextAction::Save => {
                    rec_state.auto_record_remaining = false;
                }
                _ => {}
            }
            action
        });
        match action {
            BatchNextAction::StartChannel(idx) => {
                log::info!("Auto-record: resuming batch after review accept, channel {idx}");
                self.start_recording_channel(idx, cx);
            }
            BatchNextAction::Save => {
                log::info!("Auto-record: complete after review accept, saving JSON");
                self.save_recordings(cx);
            }
            _ => {}
        }
        cx.notify();
    }

    /// Continue button handler for the move-position modal. Closes the
    /// modal and resumes auto-record at the next position.
    pub(super) fn continue_position_modal(&mut self, cx: &mut Context<Self>) {
        let next_idx_opt = self.state.update(cx, |state, _| {
            let rec_state = &mut state.app.measurement_state.recording_state;
            rec_state.move_position_modal_open = false;
            let just_finished = rec_state.pending_next_position.take().unwrap_or(0);
            let next_pos = just_finished + 1;
            let num_positions = rec_state.recording_config.num_positions.max(1);
            if next_pos >= num_positions {
                // Defensive: shouldn't happen — modal only opens when
                // there's another position. Treat as completion.
                rec_state.auto_record_remaining = false;
                None
            } else {
                rec_state.status_message = format!("Recording position {}...", next_pos + 1);
                rec_state.status_severity =
                    crate::app::types::recording::RecordingStatusSeverity::Working;
                rec_state.next_channel_in_position(next_pos)
            }
        });
        if let Some(next_idx) = next_idx_opt {
            self.start_recording_channel(next_idx, cx);
        } else {
            // No more entries to record — auto-save and finish.
            self.save_recordings(cx);
        }
        cx.notify();
    }

    /// Cancel button handler for the move-position modal. Stops the
    /// auto-record session in place; the user can save partial results
    /// from the Save step.
    pub(super) fn cancel_position_modal(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            let rec_state = &mut state.app.measurement_state.recording_state;
            rec_state.move_position_modal_open = false;
            rec_state.pending_next_position = None;
            rec_state.auto_record_remaining = false;
            rec_state.status_message = "Recording session cancelled".to_string();
            rec_state.status_severity = crate::app::types::recording::RecordingStatusSeverity::Idle;
        });
        cx.notify();
    }
}
