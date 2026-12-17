// intentional-file: fixed pixel values here are graph and plugin control geometry.
use crate::app::types::{PlotSmoothing, RecordingResult, RecordingStep};
use crate::components::design::Ds;
use crate::components::graphs::common::render_empty_state;
use crate::components::graphs::response_graphs::{
    ChartConfig, Series, channel_color, render_line_chart,
};

use crate::components::icons::IconName;
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{
    BorderStyle, Bounds, Corners, Edges, Hsla, PaintQuad, Rgba, SharedString, canvas, div, point,
    px, size,
};
use gpui_px::ScaleType;
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, EmptyState, HStack, Heading, Select, SelectOption,
    StackAlign, StackSpacing, Text, TextSize, TextWeight, VStack,
};
use sotf_audio::signal_analysis as dsp;

/// Which derived Evaluating series a memo entry belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DerivedSeriesKind {
    GroupDelay,
    Rt60,
    Clarity,
}

/// Memo of derived Evaluating series, keyed by input fingerprint.
#[derive(Default)]
pub(crate) struct DerivedSeriesCache {
    fingerprint: u64,
    group_delay: std::collections::HashMap<usize, Vec<f32>>,
    rt60: std::collections::HashMap<usize, Vec<f32>>,
    clarity: std::collections::HashMap<usize, Vec<f32>>,
}

impl PlayerView {
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    fn render_take_review(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let recording = &state.app.measurement_state.recording_state;
        let theme = &state.app.ui_state.theme;
        let text =
            crate::app::i18n::TakeReviewTranslations::for_language(state.app.ui_state.language);
        let runtime_text =
            crate::app::i18n::RuntimeMessageTranslations::for_language(state.app.ui_state.language);
        let d = Ds::from_cx(cx);
        let busy = recording.workflow_is_busy();
        let registration = recording.pending_field_registration.clone();
        let has_registration = registration.is_some();
        let current = recording.capture_inputs_are_current();
        let (outputs, inputs) = self.imported_retake_device_channels(cx);
        div()
            .flex()
            .flex_col()
            .gap(d.gap)
            .child(Text::section_header(text.title))
            .when_some(registration, |review, registration| {
                let cancel = self.state.clone();
                review.child(Text::caption(format!("Register rig {} · source {} · seat {}. Choose the matching acquisition and its physical route.",
                    registration.request.rig_id, registration.request.source_id, registration.request.seat_id)).color(theme.warning))
                    .child(Button::new("cancel-field-registration", runtime_text.translate("Cancel registration").into_owned()).size(ButtonSize::Sm)
                        .variant(ButtonVariant::Secondary).theme(theme.to_button_theme()).on_click_event(move |_, _, cx| {
                            cancel.update(cx, |state, cx| { state.app.measurement_state.recording_state.pending_field_registration = None; cx.notify(); });
                        }))
            })
            .when(recording.has_imported_takes(), |review| {
                review.child(Text::caption(text.imported_routing_required).color(theme.warning))
            })
            .children(
                recording
                    .channel_recordings
                    .iter()
                    .enumerate()
                    .map(|(index, take)| {
                        let accepted = current && recording.take_review.is_accepted(take);
                        let has_result = take.result.is_some();
                        let can_retake = current
                            && !busy
                            && (take.imported_source.is_none()
                                || recording
                                    .validated_imported_route(index, outputs, inputs)
                                    .is_some());
                        let accept = self.state.clone();
                        let (microphone, position) = recording.take_capture_indices(take);
                        let index_label = |index: Option<usize>| {
                            index.map_or_else(
                                || text.unknown.to_string(),
                                |index| (index + 1).to_string(),
                            )
                        };
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(d.gap)
                            .py(d.pad_y)
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(Text::body(take.channel_name.clone()))
                                    .child(Text::caption(format!(
                                        "{} {} · {} {}",
                                        text.microphone,
                                        index_label(microphone),
                                        text.position,
                                        index_label(position)
                                    ))),
                            )
                            .child(
                                Text::caption(if accepted {
                                    text.accepted
                                } else if has_result {
                                    text.unreviewed
                                } else {
                                    text.missing
                                })
                                .color(if accepted {
                                    theme.success
                                } else {
                                    theme.warning
                                }),
                            )
                            .child({
                                let button = Button::new(
                                    SharedString::from(format!("review-accept-{index}")),
                                    text.accept,
                                )
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Primary)
                                .disabled(accepted || !has_result || !current || busy)
                                .theme(theme.to_button_theme())
                                .on_click_event(move |_, _, cx| {
                                    accept.update(cx, |state, cx| {
                                        state
                                            .app
                                            .measurement_state
                                            .recording_state
                                            .accept_take(index);
                                        cx.notify();
                                    });
                                });
                                #[cfg(feature = "dev-api")]
                                let button = {
                                    use crate::app::dev_api::DevTrackExt;
                                    button.dev_track(format!("recording.accept.{index}"))
                                };
                                button
                            })
                            .when(take.imported_source.is_some(), |row| {
                                row.child(self.render_imported_take_route(index, true, cx))
                                    .child(self.render_imported_take_route(index, false, cx))
                            })
                            .when(has_registration && take.imported_source.is_some(), |row| {
                                row.child(Button::new(SharedString::from(format!("register-field-acquisition-{index}")), runtime_text.translate("Register this acquisition").into_owned())
                                    .size(ButtonSize::Sm).variant(ButtonVariant::Secondary).disabled(!can_retake).theme(theme.to_button_theme())
                                    .on_click_event(cx.listener(move |view, _, _, cx| view.register_field_retake(index, cx))))
                            })
                            .child({
                                let button = Button::new(
                                    SharedString::from(format!("review-retake-{index}")),
                                    text.retake,
                                )
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .disabled(!can_retake || has_registration)
                                .theme(theme.to_button_theme())
                                .on_click_event(cx.listener(move |view, _, _, cx| {
                                    view.state.update(cx, |state, _| {
                                        state.app.measurement_state.recording_state.step =
                                            RecordingStep::Capture;
                                    });
                                    view.start_recording_channel(index, cx);
                                }));
                                #[cfg(feature = "dev-api")]
                                let button = {
                                    use crate::app::dev_api::DevTrackExt;
                                    button.dev_track_with_state(
                                        format!("recording.retake.{index}"),
                                        crate::app::dev_api::DevElementState::default()
                                            .enabled(can_retake),
                                    )
                                };
                                button
                            })
                    }),
            )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    fn render_imported_take_route(
        &self,
        index: usize,
        output: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let state = self.state.read(cx);
        let rec = &state.app.measurement_state.recording_state;
        let theme = &state.app.ui_state.theme;
        let text =
            crate::app::i18n::TakeReviewTranslations::for_language(state.app.ui_state.language);
        let (outputs, inputs) = self.imported_retake_device_channels(cx);
        let options = if output {
            (0..outputs)
                .map(|channel| {
                    SelectOption::new(
                        channel.to_string(),
                        format!("{} {}", text.output, channel + 1),
                    )
                })
                .collect::<Vec<_>>()
        } else {
            rec.recording_config
                .channel_mappings
                .iter()
                .enumerate()
                .take(rec.recording_config.num_channels)
                .filter(|(_, channel)| **channel < inputs)
                .map(|(slot, channel)| {
                    SelectOption::new(
                        slot.to_string(),
                        format!("{} {} · {}", text.microphone, slot + 1, channel + 1),
                    )
                })
                .collect()
        };
        let selected = rec.imported_route(index).and_then(|route| {
            if output {
                route.output_channel
            } else {
                route.microphone_slot
            }
        });
        let toggle = self.state.clone();
        let change = self.state.clone();
        let highlight = self.state.clone();
        let label = if output { text.output } else { text.microphone };
        let device = if output {
            &rec.playback_config.device_name
        } else {
            &rec.recording_config.device_name
        };
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(Text::caption(format!("{label} · {device}")))
            .child({
                let select = Select::new(SharedString::from(format!(
                    "imported-route-{index}-{output}"
                )))
                .size(gpui_ui_kit::SelectSize::Md)
                .options(options)
                .selected(selected.map_or_default(|value| value.to_string()))
                .placeholder(label)
                .is_open(rec.imported_route_dropdown == Some((index, output)))
                .highlighted_index(if rec.imported_route_dropdown == Some((index, output)) {
                    rec.imported_route_highlight
                } else {
                    None
                })
                .on_highlight(move |value, _, cx| {
                    highlight.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .recording_state
                            .imported_route_highlight = value;
                        cx.notify();
                    });
                })
                .disabled(rec.workflow_is_busy())
                .theme(theme.to_select_theme())
                .on_toggle(move |open, _, cx| {
                    toggle.update(cx, |state, cx| {
                        let rec = &mut state.app.measurement_state.recording_state;
                        rec.imported_route_dropdown = open.then_some((index, output));
                        rec.imported_route_highlight = None;
                        cx.notify();
                    });
                })
                .on_change(move |value, _, cx| {
                    if let Ok(channel) = value.parse() {
                        change.update(cx, |state, cx| {
                            state
                                .app
                                .measurement_state
                                .recording_state
                                .select_imported_route(index, output, channel);
                            cx.notify();
                        });
                    }
                });
                #[cfg(feature = "dev-api")]
                let select = {
                    use crate::app::dev_api::DevTrackExt;
                    select.dev_track(format!(
                        "recording.route.{index}.{}",
                        if output { "output" } else { "input" }
                    ))
                };
                select
            })
    }

    /// Render the evaluating step UI with frequency response graphs
    pub(crate) fn render_recording_evaluating_step(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();

        let translations = state.app.ui_state.translations.clone();
        let workflow_text =
            crate::app::i18n::WorkflowTranslations::for_language(state.app.ui_state.language);
        VStack::new()
            .spacing(StackSpacing::Md)
            .child(
                // Header
                VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(Heading::h4(workflow_text.evaluate_recordings))
                    .child(
                        Text::new(translations.recording_evaluating_desc)
                            .size(TextSize::Xs)
                            .color(theme.text_secondary),
                    ),
            )
            .child(self.render_take_review(cx))
            .child(self.render_plot_controls(cx))
            .child(self.render_magnitude_plot(cx))
            .child(self.render_phase_plot(cx))
            .child(self.render_group_delay_plot(cx))
            .child(self.render_distortion_plot(cx))
            .child(self.render_rt60_plot(cx))
            .child(self.render_clarity_plot(cx))
            .child(self.render_impulse_response_plot(cx))
            .child(self.render_spectrogram_plot(cx))
            .child(self.render_channel_summary(cx))
    }

    /// Render plot controls (channel selector, smoothing)
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(super) fn render_plot_controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_text = crate::app::i18n::RecordingWorkflowTranslations::for_language(
            state.app.ui_state.language,
        );
        let recording_state = &state.app.measurement_state.recording_state;

        let selected_channel = recording_state.plot_selected_channel;
        let smoothing = recording_state.plot_smoothing;
        let channel_dropdown_open = recording_state.plot_channel_dropdown_open;
        let smoothing_dropdown_open = recording_state.plot_smoothing_dropdown_open;

        // Build channel options
        let mut channel_options = vec![SelectOption::new("all", recording_text.all_channels)];
        for (idx, rec) in recording_state.channel_recordings.iter().enumerate() {
            if rec.result.is_some() {
                channel_options.push(SelectOption::new(
                    format!("{idx}"),
                    rec.channel_name.clone(),
                ));
            }
        }

        let selected_channel_value = match selected_channel {
            None => "all".to_string(),
            Some(idx) => format!("{idx}"),
        };

        // Build smoothing options
        let smoothing_options = vec![
            SelectOption::new("none", PlotSmoothing::None.as_str()),
            SelectOption::new("1", PlotSmoothing::Octave1.as_str()),
            SelectOption::new("3", PlotSmoothing::Octave3.as_str()),
            SelectOption::new("6", PlotSmoothing::Octave6.as_str()),
            SelectOption::new("24", PlotSmoothing::Octave24.as_str()),
        ];

        let selected_smoothing_value = match smoothing {
            PlotSmoothing::None => "none",
            PlotSmoothing::Octave1 => "1",
            PlotSmoothing::Octave3 => "3",
            PlotSmoothing::Octave6 => "6",
            PlotSmoothing::Octave24 => "24",
        };

        let view = cx.entity().clone();

        Card::new().content(
            HStack::new()
                .spacing(StackSpacing::Md)
                .align(StackAlign::Center)
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Xs)
                        .align(StackAlign::Center)
                        .child(
                            Text::new(translations.recording_channel_label)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(
                            div().w(px(160.0)).child(
                                // intentional: channel-select dropdown width
                                Select::new("plot_channel_select")
                                    .size(gpui_ui_kit::SelectSize::Md)
                                    .options(channel_options)
                                    .selected(selected_channel_value)
                                    .is_open(channel_dropdown_open)
                                    .theme(theme.to_select_theme())
                                    .on_toggle({
                                        let view = view.clone();
                                        move |open, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .plot_channel_dropdown_open = open;
                                                });
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_change({
                                        let view = view.clone();
                                        move |value, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .plot_selected_channel =
                                                        if value.as_ref() == "all" {
                                                            None
                                                        } else {
                                                            value.parse().ok()
                                                        };
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .plot_channel_dropdown_open = false;
                                                });
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                        ),
                )
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Xs)
                        .align(StackAlign::Center)
                        .child(
                            Text::new(translations.recording_smoothing_label)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(
                            div().w(px(140.0)).child(
                                // intentional: smoothing-select dropdown width
                                Select::new("plot_smoothing_select")
                                    .size(gpui_ui_kit::SelectSize::Md)
                                    .options(smoothing_options)
                                    .selected(selected_smoothing_value)
                                    .is_open(smoothing_dropdown_open)
                                    .theme(theme.to_select_theme())
                                    .on_toggle({
                                        let view = view.clone();
                                        move |open, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .plot_smoothing_dropdown_open = open;
                                                });
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_change({
                                        let view = view.clone();
                                        move |value, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .plot_smoothing = match value.as_ref() {
                                                        "1" => PlotSmoothing::Octave1,
                                                        "3" => PlotSmoothing::Octave3,
                                                        "6" => PlotSmoothing::Octave6,
                                                        "24" => PlotSmoothing::Octave24,
                                                        _ => PlotSmoothing::None,
                                                    };
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .plot_smoothing_dropdown_open = false;
                                                });
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                        ),
                ),
        )
    }

    /// Filtered results based on the selected channel, borrowed from
    /// the recording state. Rendering runs per frame over multi-MB
    /// impulse/spectral payloads; cloning them per panel (the previous
    /// behavior) dominated the Evaluating frame cost.
    pub(super) fn filtered_result_refs(
        recording_state: &crate::app::types::RecordingState,
    ) -> Vec<(&str, usize, &RecordingResult)> {
        let selected_channel = recording_state.plot_selected_channel;

        recording_state
            .channel_recordings
            .iter()
            .enumerate()
            .filter_map(|(idx, r)| {
                if let Some(selected) = selected_channel
                    && idx != selected
                {
                    return None;
                }
                r.result
                    .as_ref()
                    .map(|res| (r.channel_name.as_str(), idx, res))
            })
            .collect()
    }

    /// Apply octave smoothing to frequency data
    pub(super) fn apply_smoothing(
        frequencies: &[f32],
        values: &[f32],
        smoothing: PlotSmoothing,
    ) -> Vec<f32> {
        if let Some(octaves) = smoothing.octave_fraction() {
            dsp::smooth_response_f32(frequencies, values, octaves)
        } else {
            values.to_vec()
        }
    }

    /// Render magnitude plot
    pub(super) fn render_magnitude_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let smoothing = state.app.measurement_state.recording_state.plot_smoothing;

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = !results.is_empty();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_magnitude).color(theme.accent))
                .child(if has_results {
                    self.render_magnitude_chart(&results, smoothing, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render phase plot
    pub(super) fn render_phase_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let smoothing = state.app.measurement_state.recording_state.plot_smoothing;

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = !results.is_empty();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_phase).color(theme.accent))
                .child(if has_results {
                    self.render_phase_chart(&results, smoothing, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render group delay plot
    pub(super) fn render_group_delay_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let smoothing = state.app.measurement_state.recording_state.plot_smoothing;

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = !results.is_empty();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_group_delay).color(theme.accent))
                .child(if has_results {
                    self.render_group_delay_chart(&results, smoothing, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render impulse response plot
    pub(super) fn render_impulse_response_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = results.iter().any(|&(_, _, result)| {
            result.measured_impulse().is_some() || result.can_reconstruct_impulse()
        });

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_impulse_response).color(theme.accent))
                .when_some(
                    Self::reconstructed_caption(&results, language),
                    |stack, caption| stack.child(Text::caption(caption).color(theme.text_muted)),
                )
                .child(if has_results {
                    self.render_impulse_response_chart(&results, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render distortion plot
    pub(super) fn render_distortion_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let smoothing = state.app.measurement_state.recording_state.plot_smoothing;

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = !results.is_empty();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_distortion).color(theme.accent))
                .child(if has_results {
                    self.render_distortion_chart(&d, &results, smoothing, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render RT60 plot
    pub(super) fn render_rt60_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let smoothing = state.app.measurement_state.recording_state.plot_smoothing;

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = results.iter().any(|&(_, _, result)| {
            result
                .rt60_ms
                .as_ref()
                .is_some_and(|values| !values.is_empty())
                || (result.sample_rate_hz.is_some_and(|rate| rate > 0)
                    && result
                        .impulse_response
                        .as_ref()
                        .is_some_and(|values| !values.is_empty()))
                || result.can_reconstruct_impulse()
        });

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_rt60).color(theme.accent))
                .when_some(
                    Self::reconstructed_caption(&results, language),
                    |stack, caption| stack.child(Text::caption(caption).color(theme.text_muted)),
                )
                .child(if has_results {
                    self.render_rt60_chart(&results, smoothing, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render Clarity plot
    pub(super) fn render_clarity_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let smoothing = state.app.measurement_state.recording_state.plot_smoothing;

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = results.iter().any(|&(_, _, result)| {
            result
                .clarity_c50_db
                .as_ref()
                .is_some_and(|values| !values.is_empty())
                || (result.sample_rate_hz.is_some_and(|rate| rate > 0)
                    && result
                        .impulse_response
                        .as_ref()
                        .is_some_and(|values| !values.is_empty()))
                || result.can_reconstruct_impulse()
        });

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_clarity).color(theme.accent))
                .when_some(
                    Self::reconstructed_caption(&results, language),
                    |stack, caption| stack.child(Text::caption(caption).color(theme.text_muted)),
                )
                .child(if has_results {
                    self.render_clarity_chart(&results, smoothing, &theme)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render Spectrogram plot
    pub(super) fn render_spectrogram_plot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let language = state.app.ui_state.language;
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();

        let results = Self::filtered_result_refs(&state.app.measurement_state.recording_state);
        let has_results = !results.is_empty();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_spectrogram).color(theme.accent))
                .child(if has_results {
                    self.render_spectrogram_chart(&d, &results, &theme, language)
                        .into_any_element()
                } else {
                    self.render_no_data_placeholder(&d, &theme, language)
                        .into_any_element()
                }),
        )
    }

    /// Render spectrogram chart
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_spectrogram_chart(
        &self,
        d: &Ds,
        results: &[(&str, usize, &RecordingResult)],
        theme: &crate::theme::Theme,
        language: crate::app::i18n::Language,
    ) -> impl IntoElement {
        // We only visualize the first selected channel's spectrogram for now
        if let Some((_, _, result)) = results.first()
            && let Some(sample_rate) = result.sample_rate_hz.filter(|rate| *rate > 0)
        {
            if let Some(spectrogram) = &result.spectrogram_db
                && !spectrogram.is_empty()
            {
                return self
                    .render_spectrogram_canvas(*d, spectrogram, theme, sample_rate as f32, language)
                    .into_any_element();
            }
            // Loaded sessions and response-only results carry no stored
            // spectrogram (the session format keeps the frequency
            // response only). Compute it from the impulse response —
            // measured or reconstructed — over the first two seconds,
            // which is where the decay lives.
            if let Some(impulse) = Self::result_impulse_samples(result) {
                let max_len = (sample_rate as usize * 2).min(impulse.len());
                if max_len >= 512 {
                    let (spectrogram, _, _) =
                        dsp::compute_spectrogram(&impulse[..max_len], sample_rate as f32, 512, 128);
                    if !spectrogram.is_empty() {
                        return self
                            .render_spectrogram_canvas(
                                *d,
                                &spectrogram,
                                theme,
                                sample_rate as f32,
                                language,
                            )
                            .into_any_element();
                    }
                }
            }
        }

        self.render_no_data_placeholder(d, theme, language)
            .into_any_element()
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_spectrogram_canvas(
        &self,
        d: Ds,
        spectrogram: &[Vec<f32>],
        theme: &crate::theme::Theme,
        sample_rate: f32,
        language: crate::app::i18n::Language,
    ) -> impl IntoElement {
        const MAX_COLS: usize = 128;

        const MAX_ROWS: usize = 80;

        let num_time_slices = spectrogram.len();
        if num_time_slices == 0 {
            return self
                .render_no_data_placeholder(&d, theme, language)
                .into_any_element();
        }
        let num_freq_bins = spectrogram[0].len();
        if num_freq_bins == 0
            || spectrogram
                .iter()
                .any(|row| row.len() != num_freq_bins || row.iter().any(|value| !value.is_finite()))
        {
            return self
                .render_no_data_placeholder(&d, theme, language)
                .into_any_element();
        }

        // Data preparation (block-max downsampling and peak-relative
        // normalization) lives in math-dsp next to `compute_spectrogram`;
        // this panel only paints the returned cells. Plain cells are
        // painted on a canvas because the gpui-px contour heatmap
        // rendered this data as a blank white panel: marching-squares
        // bands over the thin impulse stripe produce almost no filled
        // polygons, and its plot background ignores the app theme.
        let Some(display) = dsp::display_spectrogram(spectrogram, MAX_COLS, MAX_ROWS, 80.0) else {
            return self
                .render_no_data_placeholder(&d, theme, language)
                .into_any_element();
        };
        let cols = display.cols;
        let rows = display.rows;
        let cells = display.cells;

        // Backend hop size is 128 samples (see math-dsp spectrogram).
        let duration_s = num_time_slices as f32 * 128.0 / sample_rate;
        let nyquist_khz = sample_rate / 2000.0;
        let surface = theme.surface;
        let border = theme.border;

        let plot = div()
            .relative()
            .w(px(800.0))
            .h(px(300.0))
            .bg(surface)
            .border_1()
            .border_color(border)
            .rounded(d.r_md)
            .overflow_hidden()
            .child(
                canvas(
                    |_bounds, _window, _cx| (),
                    move |bounds, _state, window, _cx| {
                        let width: f32 = bounds.size.width.into();
                        let height: f32 = bounds.size.height.into();
                        if width <= 0.0 || height <= 0.0 {
                            return;
                        }
                        let cell_w = width / cols as f32;
                        let cell_h = height / rows as f32;
                        for row in 0..rows {
                            for col in 0..cols {
                                let t = cells[row * cols + col];
                                if t < 0.02 {
                                    // Floor cells keep the plot
                                    // background; skipping them keeps
                                    // the quad count within scene limits.
                                    continue;
                                }
                                window.paint_quad(PaintQuad {
                                    bounds: Bounds {
                                        origin: point(
                                            bounds.origin.x + px(col as f32 * cell_w),
                                            bounds.origin.y + px(row as f32 * cell_h),
                                        ),
                                        size: size(px(cell_w + 0.5), px(cell_h + 0.5)),
                                    },
                                    corner_radii: Corners::default(),
                                    background: Self::spectrogram_color(t).into(),
                                    border_widths: Edges::default(),
                                    border_color: Hsla::transparent_black(),
                                    border_style: BorderStyle::default(),
                                });
                            }
                        }
                    },
                )
                .size_full(),
            );

        VStack::new()
            .spacing(StackSpacing::Xs)
            .child(plot)
            .child(
                Text::caption(format!(
                    "Time 0 – {duration_s:.2} s · Frequency 0 – {nyquist_khz:.1} kHz · 80 dB range"
                ))
                .color(theme.text_secondary),
            )
            .into_any_element()
    }

    /// Color for one spectrogram cell (`t` in 0…1), from the shared
    /// gpui-px magma scale also used by the heatmap charts.
    pub(super) fn spectrogram_color(t: f32) -> Hsla {
        let color = gpui_px::ColorScale::Magma.map(f64::from(t.clamp(0.0, 1.0)));
        Hsla::from(Rgba {
            r: color.r,
            g: color.g,
            b: color.b,
            a: color.a,
        })
    }

    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    pub(super) fn render_no_data_placeholder(
        &self,
        d: &Ds,
        theme: &crate::theme::Theme,
        language: crate::app::i18n::Language,
    ) -> impl IntoElement {
        let message = crate::app::i18n::RuntimeMessageTranslations::for_language(language)
            .translate("No data for this view")
            .into_owned();
        div()
            .h(px(200.0)) // intentional: empty-state placeholder height
            .w_full()
            .rounded(d.r_md)
            .bg(theme.surface)
            .flex()
            .items_center()
            .justify_center()
            .child(EmptyState::new(message).icon("🎙️"))
    }

    /// Compute average SPL in the 100 Hz - 10 kHz range.
    /// Excludes noise-floor sentinel values (<= -150 dB) from the average.
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn compute_average_spl(frequencies: &[f32], magnitude_db: &[f32]) -> Option<f32> {
        let mut sum = 0.0_f32;
        let mut count = 0;
        for (&freq, &mag) in frequencies.iter().zip(magnitude_db.iter()) {
            if (100.0..=10000.0).contains(&freq) && mag > -150.0 {
                sum += mag;
                count += 1;
            }
        }
        (count > 0).then(|| sum / count as f32)
    }

    /// Render magnitude chart
    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    pub(super) fn render_magnitude_chart(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        // Find channel with MAXIMUM averaged SPL (100 Hz - 10 kHz) as reference
        // This ensures empty/quiet recordings show well below the loudest channel
        let normalization_offset = results
            .iter()
            .filter_map(|(_, _, result)| {
                Self::compute_average_spl(&result.frequencies, &result.magnitude_db)
            })
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(0.0);

        // Prepare series (filter out noise-floor placeholders from the analysis)
        let series: Vec<Series> = results
            .iter()
            .map(|&(name, idx, result)| {
                // Filter out noise-floor sentinel values (-200 dB) produced by
                // the analysis for frequencies outside the sweep range (e.g., LFE above 500 Hz)
                let (filtered_freqs, filtered_mags): (Vec<f32>, Vec<f32>) = result
                    .frequencies
                    .iter()
                    .zip(result.magnitude_db.iter())
                    .filter(|(_, mag)| **mag > -150.0)
                    .unzip();

                // Normalize by subtracting the reference level so the
                // loudest channel (averaged over 100 Hz – 10 kHz) sits
                // near 0 dB. The sign is preserved: peaks in the
                // measurement stay peaks in the plot. A leading minus
                // here (`-(mag - offset)`) would vertically flip the
                // curve and turn real bass modes into apparent nulls
                // and vice versa, which was a real regression spotted
                // against both the raw L.wav FFT and dsp.json.
                let normalized: Vec<f32> = filtered_mags
                    .iter()
                    .map(|&mag| mag - normalization_offset)
                    .collect();
                let smoothed = Self::apply_smoothing(&filtered_freqs, &normalized, smoothing);

                let freqs_f64: Vec<f64> = filtered_freqs.iter().map(|&v| f64::from(v)).collect();
                let mags_f64: Vec<f64> = smoothed.iter().map(|&v| f64::from(v)).collect();

                Series::new(name, channel_color(theme, idx), freqs_f64, mags_f64)
            })
            .collect();

        // Find y-axis range
        let (min_db, max_db) = series
            .iter()
            .flat_map(|s| s.y_values.iter())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), &v| {
                (min.min(v), max.max(v))
            });

        let y_min = if min_db.is_finite() {
            min_db - 5.0
        } else {
            -30.0
        };
        let y_max = if max_db.is_finite() {
            max_db + 5.0
        } else {
            10.0
        };

        let config = ChartConfig {
            y_label: Some("SPL (dB)".to_string()),
            x_range: (20.0, 20000.0),
            y_range: (y_min, y_max),
            x_scale: ScaleType::Log,
            width: 800.0,
            height: 250.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None)
    }

    /// Render phase chart
    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    pub(super) fn render_phase_chart(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        // Process results with smoothing
        let series: Vec<Series> = results
            .iter()
            .map(|&(name, idx, result)| {
                let smoothed =
                    Self::apply_smoothing(&result.frequencies, &result.phase_deg, smoothing);

                let freqs_f64: Vec<f64> =
                    result.frequencies.iter().map(|&v| f64::from(v)).collect();
                let phases_f64: Vec<f64> = smoothed.iter().map(|&v| f64::from(v)).collect();

                Series::new(name, channel_color(theme, idx), freqs_f64, phases_f64)
            })
            .collect();

        let config = ChartConfig {
            y_label: Some("Phase (°)".to_string()),
            x_range: (20.0, 20000.0),
            y_range: (-180.0, 180.0),
            x_scale: ScaleType::Log,
            width: 800.0,
            height: 200.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None)
    }

    /// Render group delay chart
    pub(super) fn render_group_delay_chart(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        // One group-delay series per channel. The analysis already
        // stores `excess_group_delay_ms` (group delay of the measured
        // phase); recomputing it from `phase_deg` yields the identical
        // curve, so plotting both drew every channel twice and made
        // the panel look like a duplicate of another curve. Prefer the
        // stored series and only compute when it is absent.
        // Raw group delay of a room measurement is extremely spiky;
        // when the user selected no smoothing, apply a light 1/24-oct
        // smoothing so the panel stays readable.
        let gd_smoothing = match smoothing {
            PlotSmoothing::None => PlotSmoothing::Octave24,
            other => other,
        };
        let mut series = Vec::new();

        for &(name, idx, result) in results {
            let smoothed_gd = self.cached_derived_series(
                results,
                smoothing,
                DerivedSeriesKind::GroupDelay,
                idx,
                || {
                    let gd: Vec<f32> = match &result.excess_group_delay_ms {
                        Some(excess) if excess.len() == result.frequencies.len() => excess.clone(),
                        _ => dsp::compute_group_delay(&result.frequencies, &result.phase_deg),
                    };
                    Self::apply_smoothing(&result.frequencies, &gd, gd_smoothing)
                },
            );

            let freqs_f64: Vec<f64> = result.frequencies.iter().map(|&v| f64::from(v)).collect();
            let gd_f64: Vec<f64> = smoothed_gd.iter().map(|&v| f64::from(v)).collect();

            series.push(Series::new(
                name.to_string(),
                channel_color(theme, idx),
                freqs_f64,
                gd_f64,
            ));
        }

        // Find y-axis range
        let (min_gd, max_gd) = series
            .iter()
            .flat_map(|s| s.y_values.iter())
            .filter(|v| v.is_finite())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), &v| {
                (min.min(v), max.max(v))
            });

        let y_min = if min_gd.is_finite() {
            (min_gd - 5.0).max(-50.0)
        } else {
            -20.0
        };
        let y_max = if max_gd.is_finite() {
            (max_gd + 5.0).min(50.0)
        } else {
            20.0
        };

        let config = ChartConfig {
            y_label: Some("GD (ms)".to_string()),
            x_range: (20.0, 20000.0),
            y_range: (y_min, y_max),
            x_scale: ScaleType::Log,
            width: 800.0,
            height: 200.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None)
    }

    /// Render distortion chart
    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    pub(super) fn render_distortion_chart(
        &self,
        d: &Ds,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        // Process results - show all THD data without filtering
        let series: Vec<Series> = results
            .iter()
            .filter_map(|(name, idx, result)| {
                let thd = Self::result_thd_percent(result)?;

                let smoothed = Self::apply_smoothing(&result.frequencies, &thd, smoothing);

                let freqs_f64: Vec<f64> =
                    result.frequencies.iter().map(|&v| f64::from(v)).collect();
                let thd_f64: Vec<f64> = smoothed.iter().map(|&v| f64::from(v)).collect();

                Some(Series::new(
                    name.to_string(),
                    channel_color(theme, *idx),
                    freqs_f64,
                    thd_f64,
                ))
            })
            .collect();

        if series.is_empty() {
            return div()
                .h(px(250.0)) // intentional: distortion placeholder chart height
                .w_full()
                .bg(theme.surface)
                .rounded(d.r_md)
                .flex()
                .items_center()
                .justify_center()
                .child(render_empty_state(
                    IconName::AudioWaveform,
                    "Distortion data not available (use Sweep signal)",
                    theme,
                ))
                .into_any_element();
        }

        // Y-axis: THD % (0 to max) with adaptive range
        let max_thd = series
            .iter()
            .flat_map(|s| s.y_values.iter())
            .fold(0.0_f64, |max, &v| max.max(v));

        let y_max = if max_thd > 1.0 {
            max_thd.ceil()
        } else if max_thd > 0.1 {
            1.0
        } else if max_thd > 0.01 {
            0.1
        } else if max_thd > 0.001 {
            0.01
        } else {
            0.001 // Show at least 0.001% range
        };

        let config = ChartConfig {
            y_label: Some("THD (%)".to_string()),
            x_range: (20.0, 20000.0),
            y_range: (0.0, y_max),
            x_scale: ScaleType::Log,
            width: 800.0,
            height: 250.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None).into_any_element()
    }

    /// Impulse samples for a result: the measured IR when present,
    /// otherwise reconstructed from the frequency response. Response-
    /// only results (imports, older sessions) have no measured IR, and
    /// without this fallback the RT60/Clarity panels stayed empty even
    /// though the same data drives the Impulse Response panel.
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn result_impulse_samples(result: &RecordingResult) -> Option<Vec<f32>> {
        if let Some(ir) = &result.impulse_response
            && !ir.is_empty()
        {
            return Some(ir.clone());
        }
        if !result.can_reconstruct_impulse() {
            return None;
        }
        let sample_rate = result.sample_rate_hz.filter(|rate| *rate > 0)? as f32;
        // Validity-gated reconstruction (math-dsp): malformed grids
        // return None instead of a plausible-looking decay.
        let (_times, impulse) = dsp::reconstruct_impulse_response(
            &result.frequencies,
            &result.magnitude_db,
            &result.phase_deg,
            sample_rate,
        )?;
        Some(impulse)
    }

    /// Fingerprint of the borrowed Evaluating inputs (selection,
    /// smoothing, grid shapes and edge samples). Derived series are
    /// memoized against it; any input change invalidates the memo.
    pub(super) fn derived_fingerprint(
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
    ) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        smoothing.as_str().hash(&mut hasher);
        for (name, idx, result) in results {
            name.hash(&mut hasher);
            idx.hash(&mut hasher);
            result.frequencies.len().hash(&mut hasher);
            result.sample_rate_hz.hash(&mut hasher);
            if let Some(ir) = &result.impulse_response {
                ir.len().hash(&mut hasher);
            }
            for values in [&result.magnitude_db, &result.phase_deg] {
                values.len().hash(&mut hasher);
                if let (Some(first), Some(last)) = (values.first(), values.last()) {
                    first.to_bits().hash(&mut hasher);
                    last.to_bits().hash(&mut hasher);
                }
            }
        }
        hasher.finish()
    }

    /// Memoized derived series (group delay / RT60 / clarity) for one
    /// channel. Recomputes only when the inputs fingerprint changed.
    pub(super) fn cached_derived_series(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        kind: DerivedSeriesKind,
        channel_idx: usize,
        compute: impl FnOnce() -> Vec<f32>,
    ) -> Vec<f32> {
        let fingerprint = Self::derived_fingerprint(results, smoothing);
        let mut cache = self.evaluating_derived_cache.borrow_mut();
        if cache.fingerprint != fingerprint {
            cache.fingerprint = fingerprint;
            cache.group_delay.clear();
            cache.rt60.clear();
            cache.clarity.clear();
        }
        let map = match kind {
            DerivedSeriesKind::GroupDelay => &mut cache.group_delay,
            DerivedSeriesKind::Rt60 => &mut cache.rt60,
            DerivedSeriesKind::Clarity => &mut cache.clarity,
        };
        map.entry(channel_idx).or_insert_with(compute).clone()
    }

    /// True when the impulse behind RT60/Clarity/IR panels would be
    /// reconstructed from the frequency response rather than measured.
    pub(super) fn result_impulse_is_reconstructed(result: &RecordingResult) -> bool {
        result
            .impulse_response
            .as_ref()
            .is_none_or(std::vec::Vec::is_empty)
            && result.can_reconstruct_impulse()
    }

    /// Localized provenance caption for panels fed by a reconstructed IR.
    pub(super) fn reconstructed_caption(
        results: &[(&str, usize, &RecordingResult)],
        language: crate::app::i18n::Language,
    ) -> Option<String> {
        if !results
            .iter()
            .any(|&(_, _, result)| Self::result_impulse_is_reconstructed(result))
        {
            return None;
        }
        Some(match language {
            crate::app::i18n::Language::French => {
                "Réponse impulsionnelle reconstruite depuis la réponse en fréquence (non mesurée)"
                    .to_string()
            }
            crate::app::i18n::Language::German => {
                "Impulsantwort aus dem Frequenzgang rekonstruiert (nicht gemessen)".to_string()
            }
            crate::app::i18n::Language::Spanish => {
                "Respuesta al impulso reconstruida desde la respuesta en frecuencia (no medida)"
                    .to_string()
            }
            _ => "Impulse response reconstructed from the frequency response (not measured)"
                .to_string(),
        })
    }

    /// THD per frequency: the stored series when present, otherwise
    /// derived from the stored harmonic curves. The analysis stores
    /// harmonic levels as absolute transfer-function dB on the same
    /// scale as `magnitude_db`, so THD = sqrt(Σ 10^(h/10)) /
    /// 10^(fundamental/20) · 100 exactly as the engine computes it.
    /// Returns `None` when neither source exists — for response-only
    /// results distortion genuinely cannot be recovered.
    pub(super) fn result_thd_percent(result: &RecordingResult) -> Option<Vec<f32>> {
        if let Some(thd) = &result.thd_percent
            && thd.len() == result.frequencies.len()
        {
            return Some(thd.clone());
        }
        let harmonics = result.harmonic_distortion_db.as_ref().filter(|curves| {
            !curves.is_empty()
                && curves
                    .iter()
                    .all(|curve| curve.len() == result.frequencies.len())
        })?;
        if result.magnitude_db.len() != result.frequencies.len() {
            return None;
        }
        Some(
            (0..result.frequencies.len())
                .map(|i| {
                    let fundamental = 10.0f32.powf(result.magnitude_db[i] / 20.0);
                    let harmonic_sum_sq: f32 = harmonics
                        .iter()
                        .map(|curve| 10.0f32.powf(curve[i] / 10.0))
                        .sum();
                    if fundamental > 1e-9 {
                        harmonic_sum_sq.sqrt() / fundamental * 100.0
                    } else {
                        0.0
                    }
                })
                .collect(),
        )
    }

    /// Render RT60 chart
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_rt60_chart(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        let series: Vec<Series> = results
            .iter()
            .map(|&(name, idx, result)| {
                let rt60 = result.rt60_ms.clone().or_else(|| {
                    let sample_rate = result.sample_rate_hz.filter(|rate| *rate > 0)? as f32;
                    Self::result_impulse_samples(result).map(|ir| {
                        self.cached_derived_series(
                            results,
                            smoothing,
                            DerivedSeriesKind::Rt60,
                            idx,
                            || dsp::compute_rt60_spectrum(&ir, sample_rate, &result.frequencies),
                        )
                    })
                });
                (name, idx, result, rt60)
            })
            .filter_map(|(name, idx, result, rt60_opt)| {
                rt60_opt.map(|rt60| {
                    let smoothed = Self::apply_smoothing(&result.frequencies, &rt60, smoothing);

                    let freqs_f64: Vec<f64> =
                        result.frequencies.iter().map(|&v| f64::from(v)).collect();
                    let rt60_f64: Vec<f64> = smoothed.iter().map(|&v| f64::from(v)).collect();

                    // Check if flat (broadband)
                    let min_val = rt60_f64.iter().fold(f64::INFINITY, |a, &b| a.min(b));
                    let max_val = rt60_f64.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
                    let label = if (max_val - min_val).abs() < 1e-3 {
                        format!("{name} (Broadband)")
                    } else {
                        name.to_string()
                    };

                    Series::new(label, channel_color(theme, idx), freqs_f64, rt60_f64)
                })
            })
            .collect();

        // Y-axis: RT60 in ms
        let max_rt60 = series
            .iter()
            .flat_map(|s| s.y_values.iter())
            .fold(0.0_f64, |max, &v| max.max(v));

        let y_max = ((max_rt60 / 100.0).ceil() * 100.0).max(500.0);

        let config = ChartConfig {
            y_label: Some("RT60 (ms)".to_string()),
            x_range: (20.0, 20000.0),
            y_range: (0.0, y_max),
            x_scale: ScaleType::Log,
            width: 800.0,
            height: 250.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None)
    }

    /// Render Clarity chart
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_clarity_chart(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        smoothing: PlotSmoothing,
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        // Process C50 results
        let series: Vec<Series> = results
            .iter()
            .filter_map(|(name, idx, result)| {
                let c50 = result.clarity_c50_db.clone().or_else(|| {
                    let sample_rate = result.sample_rate_hz.filter(|rate| *rate > 0)? as f32;
                    Self::result_impulse_samples(result).map(|ir| {
                        self.cached_derived_series(
                            results,
                            smoothing,
                            DerivedSeriesKind::Clarity,
                            *idx,
                            || {
                                dsp::compute_clarity_spectrum(&ir, sample_rate, &result.frequencies)
                                    .0
                            },
                        )
                    })
                })?;

                let smoothed = Self::apply_smoothing(&result.frequencies, &c50, smoothing);

                let freqs_f64: Vec<f64> =
                    result.frequencies.iter().map(|&v| f64::from(v)).collect();
                let c50_f64: Vec<f64> = smoothed.iter().map(|&v| f64::from(v)).collect();

                // Check if flat (broadband)
                let min_val = c50_f64.iter().fold(f64::INFINITY, |a, &b| a.min(b));
                let max_val = c50_f64.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
                let label = if (max_val - min_val).abs() < 0.1 {
                    format!("{name} (Broadband)")
                } else {
                    name.to_string()
                };

                Some(Series::new(
                    label,
                    channel_color(theme, *idx),
                    freqs_f64,
                    c50_f64,
                ))
            })
            .collect();

        // Compute adaptive y-range from the data
        let (y_min, y_max) = if series.is_empty() {
            (-10.0, 20.0)
        } else {
            let data_min = series
                .iter()
                .flat_map(|s| s.y_values.iter())
                .fold(f64::INFINITY, |a, &b| a.min(b));
            let data_max = series
                .iter()
                .flat_map(|s| s.y_values.iter())
                .fold(f64::NEG_INFINITY, |a, &b| a.max(b));
            // Add some padding
            let range = (data_max - data_min).max(1.0);
            (data_min - range * 0.1, data_max + range * 0.1)
        };

        let config = ChartConfig {
            y_label: Some("C50 (dB)".to_string()),
            x_range: (20.0, 20000.0),
            y_range: (y_min, y_max),
            x_scale: ScaleType::Log,
            width: 800.0,
            height: 250.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None)
    }

    /// Find the peak time in an impulse response
    pub(super) fn find_ir_peak_time(times: &[f32], impulse: &[f32]) -> f32 {
        impulse
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                a.abs()
                    .partial_cmp(&b.abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map_or(0.0, |(i, _)| times.get(i).copied().unwrap_or(0.0))
    }

    /// Render impulse response chart with first channel as timing reference
    #[allow(
        clippy::type_complexity,
        reason = "Widget callbacks retain their typed GPUI handler signatures"
    )]
    #[expect(
        clippy::unused_self,
        reason = "The method keeps the GPUI view receiver used by context listeners and sibling actions"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_impulse_response_chart(
        &self,
        results: &[(&str, usize, &RecordingResult)],
        theme: &crate::theme::Theme,
    ) -> impl IntoElement {
        // Compute impulse response and find peak time for each channel
        let channel_data: Vec<(String, usize, Vec<f32>, Vec<f32>, f32)> = results
            .iter()
            .filter_map(|(name, idx, result)| {
                let (times, impulse) = if let Some((times, impulse)) = result.measured_impulse() {
                    (times.to_vec(), impulse.to_vec())
                } else {
                    if !result.can_reconstruct_impulse() {
                        return None;
                    }
                    let sample_rate = result.sample_rate_hz.filter(|rate| *rate > 0)? as f32;
                    dsp::reconstruct_impulse_response(
                        &result.frequencies,
                        &result.magnitude_db,
                        &result.phase_deg,
                        sample_rate,
                    )?
                };
                let peak_time = Self::find_ir_peak_time(&times, &impulse);
                Some((name.to_string(), *idx, times, impulse, peak_time))
            })
            .collect();

        // Use first channel's peak time as reference (t=0)
        // This shows propagation delay between speakers
        let reference_time = channel_data
            .first()
            .map_or(0.0, |(_, _, _, _, peak_time)| *peak_time);

        // Build series with time adjusted relative to first channel
        let series: Vec<Series> = channel_data
            .iter()
            .map(|(name, idx, times, impulse, _)| {
                // Shift time so first channel's peak is at t=0, others show relative delay
                let adjusted_times: Vec<f64> = times
                    .iter()
                    .map(|&t| f64::from(t - reference_time))
                    .collect();
                let impulse_f64: Vec<f64> = impulse.iter().map(|&v| f64::from(v)).collect();

                Series::new(
                    name,
                    channel_color(theme, *idx),
                    adjusted_times,
                    impulse_f64,
                )
                .with_width(1.5)
            })
            .collect();

        // Compute x-axis range to show all impulse responses
        // Center around 0 with some padding to show delays
        let (min_time, max_time) = series
            .iter()
            .flat_map(|s| s.x_values.iter())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), &v| {
                (min.min(v), max.max(v))
            });

        let x_min = if min_time.is_finite() {
            min_time.min(-2.0)
        } else {
            -2.0
        };
        let x_max = if max_time.is_finite() {
            max_time.clamp(10.0, 20.0)
        } else {
            10.0
        };

        // Scale the amplitude axis to the measured peak: deconvolved
        // impulse responses peak far below full scale (often < 0.05),
        // so a fixed −1…1 axis rendered the IR as a flat line.
        let peak_amplitude = series
            .iter()
            .flat_map(|s| s.y_values.iter())
            .fold(0.0f64, |max, &v| max.max(v.abs()));
        let y_limit = if peak_amplitude.is_finite() && peak_amplitude > 0.0 {
            (peak_amplitude * 1.15).max(0.01)
        } else {
            1.0
        };

        let config = ChartConfig {
            x_label: Some("Time (ms)".to_string()),
            y_label: Some("Amplitude".to_string()),
            x_range: (x_min, x_max),
            y_range: (-y_limit, y_limit),
            x_scale: ScaleType::Linear,
            width: 800.0,
            height: 200.0,
            ..Default::default()
        };

        render_line_chart(series, config, theme, None)
    }

    /// Render a summary of recorded channels
    pub(super) fn render_channel_summary(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_state = &state.app.measurement_state.recording_state;

        let recorded_count = recording_state
            .channel_recordings
            .iter()
            .filter(|r| r.result.is_some())
            .count();
        let total_count = recording_state.channel_recordings.len();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_summary_title).color(theme.accent))
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Md)
                        .align(StackAlign::Center)
                        .child(
                            VStack::new()
                                .spacing(StackSpacing::Xs)
                                .child(
                                    Text::new(translations.recording_channels_recorded)
                                        .size(TextSize::Xs)
                                        .color(theme.text_secondary),
                                )
                                .child(
                                    // intentional: numeric "N / M" count display, not a heading
                                    Text::new(format!("{recorded_count} / {total_count}"))
                                        .size(TextSize::Md)
                                        .weight(TextWeight::Bold)
                                        .color(theme.text_primary),
                                ),
                        )
                        .child(div().w(px(1.0)).h(px(40.0)).bg(theme.border)) // intentional: vertical divider line
                        .child(
                            VStack::new()
                                .spacing(StackSpacing::Xs)
                                .child(
                                    Text::new(translations.recording_status_label)
                                        .size(TextSize::Xs)
                                        .color(theme.text_secondary),
                                )
                                .child(
                                    Text::label(if recorded_count == total_count {
                                        translations.recording_all_channels_recorded
                                    } else {
                                        translations.recording_some_channels_missing
                                    })
                                    .color(
                                        if recorded_count == total_count {
                                            theme.success
                                        } else {
                                            theme.warning
                                        },
                                    ),
                                ),
                        ),
                )
                .children(
                    recording_state
                        .channel_recordings
                        .iter()
                        .map(|rec| {
                            let has_result = rec.result.is_some();
                            HStack::new()
                                .spacing(StackSpacing::Xs)
                                .align(StackAlign::Center)
                                .child(
                                    Text::new(if has_result { "+" } else { "-" })
                                        .size(TextSize::Xs)
                                        .color(if has_result {
                                            theme.success
                                        } else {
                                            theme.text_muted
                                        }),
                                )
                                .child(
                                    Text::new(rec.channel_name.clone())
                                        .size(TextSize::Xs)
                                        .color(if has_result {
                                            theme.text_primary
                                        } else {
                                            theme.text_muted
                                        }),
                                )
                                .into_any_element()
                        })
                        .collect::<Vec<_>>(),
                ),
        )
    }
}
