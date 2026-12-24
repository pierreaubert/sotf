use crate::app::i18n::SpeakerGraphTranslations;
use crate::components::design::Ds;
use crate::components::graphs::speaker_graphs::{
    render_spinorama_cea2034_graph, render_spinorama_horizontal_graph, render_spinorama_pir_graph,
    render_spinorama_vertical_graph,
};
use crate::components::icons::{Icon, IconName};
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{MouseButton, SharedString, div, px};
use gpui_ui_kit::{
    Button, ButtonSize, ButtonTheme, ButtonVariant, Card, HStack, Heading, Input, InputSize,
    Spinner, SpinnerSize, StackAlign, StackSpacing, Text, TextSize, TextWeight, VStack,
};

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

impl PlayerView {
    // ========================================================================
    // Step 1: Select Speaker
    // ========================================================================

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(crate) fn render_spinorama_select_speaker(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let graph_text = SpeakerGraphTranslations::for_language(state.app.ui_state.language);
        let discovery_text =
            crate::app::i18n::EqDiscoveryTranslations::for_language(state.app.ui_state.language);
        let workflow_text =
            crate::app::i18n::WorkflowTranslations::for_language(state.app.ui_state.language);
        let theme = state.app.ui_state.theme.clone();
        let theme_id = state.app.ui_state.theme_id;
        let button_theme = ButtonTheme::from(&theme.to_ui_kit_theme(theme_id, cx));
        let spinorama = &state.app.measurement_state.spinorama_eq_state;
        let ui = &state.app.ui_state;
        let sizing = crate::ui::resolve_sizing_context(
            ui.window_width,
            ui.window_height,
            ui.font_scale,
            ui.min_font_size_px,
            ui.max_font_size_px,
        );
        let workflow_rail_rems = if self.workflow_is_compact(cx) {
            0.0
        } else {
            15.0
        };
        let preview_width = ((sizing.desktop_content_width_rems(ui.primary_nav_collapsed)
            - workflow_rail_rems
            - 2.0 * d.card.0)
            * sizing.effective_rem)
            .max(1.0);

        let search_query = spinorama.speaker_search.clone();
        let selected_speaker = spinorama.selected_speaker.clone();
        let suggestions = spinorama.speaker_suggestions.clone();
        let is_loading = spinorama.loading_speakers;
        let runtime_text =
            crate::app::i18n::RuntimeMessageTranslations::for_language(state.app.ui_state.language);
        // Speaker / version / measurement fetch errors. These are also
        // dispatched as toast notifications from the fetch handlers
        // (see spinorama_eq/mod.rs), but keeping an inline banner means
        // the user can see the failure even after the toast auto-dismisses.
        let fetch_error_message = spinorama
            .error_message
            .as_deref()
            .map(|message| runtime_text.translate(message).into_owned());

        // Spinorama CEA2034 curves data
        let spinorama_curves = spinorama.spinorama_curves.clone();
        let spinorama_curves_loading = spinorama.loading_spinorama_curves;
        let spinorama_curves_error = spinorama
            .spinorama_curves_error
            .as_deref()
            .map(|message| runtime_text.translate(message).into_owned());
        let has_spinorama_curves = spinorama_curves.is_valid();
        let is_cea2034 = spinorama.selected_measurement == "CEA2034"
            || spinorama.selected_measurement == "CEA2034 Normalized";

        VStack::new()
            .spacing(StackSpacing::Md)
            .child(Heading::h4(translations.spinorama_select_speaker))
            // Inline error banner — same render shape as step_2's error
            // rendering. Surfaces the spinorama fetch errors that previously
            // populated `error_message` but had no rendering site on this
            // screen (the user just saw the spinner stop with no result).
            .when_some(fetch_error_message, |vstack, msg| {
                vstack.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .p(d.pad_x)
                        .rounded(d.r_md)
                        .bg(theme.feedback.toast_error_bg)
                        .border_1()
                        .border_color(theme.error)
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .text_size(d.text_xs)
                                .text_color(theme.error)
                                .child(msg),
                        ),
                )
            })
            .child(
                Text::new(translations.spinorama_search_desc)
                    .size(TextSize::Xs)
                    .color(theme.text_secondary),
            )
            .child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        Text::new(translations.spinorama_speaker_search)
                            .color(theme.text_primary)
                            .weight(TextWeight::Semibold),
                    )
                    .content(
                        VStack::new()
                            .spacing(StackSpacing::Sm)
                            .child(
                                Text::new(discovery_text.speaker_search_description)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                            )
                            // Input handles focus and keyboard internally
                            .child({
                                let state_for_start = self.state.clone();
                                let state_for_text = self.state.clone();
                                let state_for_end = self.state.clone();
                                Input::new("speaker-search")
                                    .aria_label(discovery_text.search_speakers)
                                .placeholder(graph_text.search_speakers)
                                    .value(SharedString::from(search_query.clone()))
                                    .size(InputSize::Sm)
                                    .bg_color(theme.surface)
                                    .text_color(theme.text_primary)
                                    .placeholder_color(theme.text_muted)
                                    .on_edit_start({
                                        move |_window, cx| {
                                            log::info!("[SPINORAMA] on_edit_start: entering SpinoramaSpeakerSearch mode");
                                            state_for_start.update(cx, |state, _cx| {
                                                state.app.ui_state.input_mode =
                                                    crate::app::InputMode::SpinoramaSpeakerSearch;
                                            });
                                        }
                                    })
                                    .on_text_change({
                                        move |text, _window, cx| {
                                            log::info!("[SPINORAMA] on_text_change: {text}");
                                            state_for_text.update(cx, |state, _cx| {
                            state.app.measurement_state.spinorama_eq_state.speaker_search = text.to_string();
                                                state.app.measurement_state.spinorama_eq_state.update_suggestions();
                                            });
                                        }
                                    })
                                    .on_edit_end({
                                        move |_result, _window, cx| {
                                            state_for_end.update(cx, |state, _cx| {
                                                state.app.ui_state.input_mode =
                                                    crate::app::InputMode::Normal;
                                            });
                                        }
                                    })
                            })
                            .child(
                                HStack::new()
                                    .spacing(StackSpacing::Xs)
                                    .child(dev_track!(
                                        Button::new("refresh-speakers", discovery_text.refresh)
                                            .custom_icon_left(
                                                Icon::for_button(
                                                    IconName::RotateCw,
                                                    ButtonSize::Sm,
                                                )
                                                .color(theme.text_secondary),
                                            )
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .theme(button_theme.clone())
                                            .on_click_event(cx.listener(|view, _, _, cx| {
                                                // A fresh catalog request supersedes an in-flight
                                                // one, so users can recover from a slow request
                                                // without waiting for its timeout.
                                                view.fetch_spinorama_speakers(cx);
                                            })),
                                        "spinorama.refresh"
                                    ))
                                    .when(is_loading, |hstack| {
                                        hstack
                                            .child(Spinner::new().size(SpinnerSize::Sm))
                                            .child(Text::caption(workflow_text.loading))
                                    })
                                    .when(
                                        !is_loading && !spinorama.available_speakers.is_empty(),
                                        |hstack| {
                            hstack.child(Text::caption(
                                discovery_text.speaker_count(spinorama.available_speakers.len()),
                            ))
                                        },
                                    ),
                            ),
                    ),
            )
            // Speaker suggestions list
            .child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        HStack::new()
                            .spacing(StackSpacing::Xs)
                            .child(
                                Text::new(translations.spinorama_available_speakers)
                                    .color(theme.text_primary)
                                    .weight(TextWeight::Semibold),
                            )
                            .child(Text::caption(
                                discovery_text.matching_speaker_count(suggestions.len()),
                            )),
                    )
                    .content(
                        div()
                            .id("speaker-suggestions-scroll")
                            .flex()
                            .flex_col()
                            .gap(d.grid)
                            // intentional: fixed scroll container height (not a spacing token)
                            .max_h(px(300.0))
                            .overflow_y_scroll()
                            .when(suggestions.is_empty() && is_loading, |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .gap(d.gap)
                                        .py(d.section)
                                        .child(Spinner::new().size(SpinnerSize::Md))
                                        .child(Text::caption(discovery_text.loading_speakers)),
                                )
                            })
                            .when(suggestions.is_empty() && !is_loading, |el| {
                                el.child(Text::caption(if search_query.is_empty() {
                                    discovery_text.no_speakers_loaded()
                                } else {
                                    discovery_text.no_matching_speakers()
                                }))
                            })
                            .children(suggestions.iter().map(|speaker| {
                                let is_selected = selected_speaker.as_ref() == Some(speaker);
                                let speaker_name = speaker.clone();
                                let accent = theme.accent;
                                let surface = theme.surface;
                                let text_primary = theme.text_primary;
                                let text_on_accent = theme.text_on_accent;

                                dev_track!(div()
                                    .id(SharedString::from(format!(
                                        "speaker-option-{speaker_name}"
                                    )))
                                    .px(d.pad_x)
                                    .py(d.pad_y)
                                    .rounded(d.r_md)
                                    .cursor_pointer()
                                    .bg(if is_selected { accent } else { surface })
                                    .text_color(if is_selected {
                                        text_on_accent
                                    } else {
                                        text_primary
                                    })
                                    .text_size(d.text_sm)
                                    .hover(|s| {
                                        s.bg(if is_selected {
                                            accent
                                        } else {
                                            theme.surface_hover
                                        })
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener({
                                            let speaker_name = speaker_name.clone();
                                            move |view, _, _, cx| {
                                                view.select_spinorama_speaker(&speaker_name, cx);
                                            }
                                        }),
                                    )
                                    .child(speaker_name), format!("spinorama.select.{}", speaker))
                            })),
                    ),
            )
            // Selected speaker display with version selection
            .when_some(selected_speaker.clone(), |vstack, speaker| {
                let available_versions = spinorama.available_versions.clone();
                let selected_version = spinorama.selected_version.clone();
                let loading_versions = spinorama.loading_versions;
                let has_phase_data = spinorama.has_phase_data;

                vstack.child(
                    Card::new()
                        .background(theme.surface)
                        .header_background(theme.background_secondary)
                        .border(theme.border)
                        .header(
                            Text::new(translations.spinorama_selected_speaker)
                                .color(theme.text_primary)
                                .weight(TextWeight::Semibold),
                        )
                        .content(
                            VStack::new()
                                .spacing(StackSpacing::Sm)
                                .child(
                                    // intentional: selected-speaker accent display, not a heading
                                    Text::new(speaker)
                                        .size(TextSize::Md)
                                        .weight(TextWeight::Bold)
                                        .color(theme.accent),
                                )
                                // Version selection
                                .child(
                                    VStack::new()
                                        .spacing(StackSpacing::Xs)
                                        .child(
                                    Text::label(graph_text.origin_version).color(theme.text_primary),
                                        )
                                        .when(loading_versions, |vs| {
                                            vs.child(Text::caption(workflow_text.loading_versions))
                                        })
                                        .when(
                                            !loading_versions && available_versions.is_empty(),
                                            |vs| {
                                                vs.child(Text::caption(
                                                    workflow_text.no_versions_available,
                                                ))
                                            },
                                        )
                                        .when(
                                            !loading_versions && !available_versions.is_empty(),
                                            |vs| {
                                                vs.child(
                                                    HStack::new()
                                                        .spacing(StackSpacing::Xs)
                                                        .wrap(true)
                                                        .children(available_versions.iter().map(
                                                            |version| {
                                                                let is_selected =
                                                                    selected_version == *version;
                                                                let version_clone = version.clone();
                                                                let accent = theme.accent;
                                                                let surface = theme.surface;
                                                                let text_primary =
                                                                    theme.text_primary;
                                                                let text_on_accent =
                                                                    theme.text_on_accent;
                                                                let surface_hover =
                                                                    theme.surface_hover;

                                                                div()
                                                                    .id(SharedString::from(
                                                                        format!(
                                                                            "version-{version}"
                                                                        ),
                                                                    ))
                                                                    .px(d.pad_x)
                                                                    .py(d.pad_y_half)
                                                                    .rounded(d.r_md)
                                                                    .cursor_pointer()
                                                                    .bg(if is_selected {
                                                                        accent
                                                                    } else {
                                                                        surface
                                                                    })
                                                                    .border_1()
                                                                    .border_color(if is_selected {
                                                                        accent
                                                                    } else {
                                                                        theme.border
                                                                    })
                                                                    .text_color(if is_selected {
                                                                        text_on_accent
                                                                    } else {
                                                                        text_primary
                                                                    })
                                                                    .text_size(d.text_sm)
                                                                    .hover(|s| {
                                                                        s.bg(if is_selected {
                                                                            accent
                                                                        } else {
                                                                            surface_hover
                                                                        })
                                                                    })
                                                                    .on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener({
                                                                            let version_clone =
                                                                                version_clone.clone();
                                                                            move |view, _, _, cx| {
                                                                                view.select_spinorama_version(&version_clone, cx);
                                                                            }
                                                                        }),
                                                                    )
                                                                    .child(version_clone)
                                                            },
                                                        )),
                                                )
                                            },
                                        ),
                                )
                                // Phase data indicator
                                .child(
                                    HStack::new()
                                        .spacing(StackSpacing::Xs)
                                        .child(Text::caption(workflow_text.phase_data))
                                        .child(
                            Text::new(if has_phase_data {
                                discovery_text.available()
                            } else {
                                discovery_text.not_available()
                            })
                                            .size(TextSize::Xs)
                                            .color(if has_phase_data {
                                                theme.success
                                            } else {
                                                theme.text_muted
                                            }),
                                        ),
                                ),
                        ),
                )
            })
            // CEA2034 Spinorama plot (shown only for CEA2034 measurements)
            .when(is_cea2034 && selected_speaker.is_some(), |vstack| {
                let theme = theme.clone();
                vstack.child(
                    // 2x2 Grid of plots when we have CEA2034 data
                    if spinorama_curves_loading {
                        Card::new()
                            .background(theme.surface)
                            .header_background(theme.background_secondary)
                            .border(theme.border)
                            .header(
                                Text::new(translations.spinorama_loading)
                                    .color(theme.text_primary)
                                    .weight(TextWeight::Semibold),
                            )
                            .content(
                                // Indeterminate Spinner — the curves fetch
                                // doesn't expose a fraction, and the previous
                                // `Progress::new(0.0)` bar was always frozen
                                // at 0%.
                                VStack::new()
                                    .spacing(StackSpacing::Sm)
                                    .align(StackAlign::Center)
                                    .child(Spinner::new().size(SpinnerSize::Md))
                                    .child(
                                        Text::new(translations.spinorama_loading_curves)
                                            .size(TextSize::Xs)
                                            .color(theme.text_secondary),
                                    ),
                            )
                            .into_any_element()
                    } else if let Some(err) = spinorama_curves_error {
                        Card::new()
                            .background(theme.surface)
                            .header_background(theme.background_secondary)
                            .border(theme.border)
                            .header(
                                Text::new(translations.spinorama_error_loading_data)
                                    .color(theme.error)
                                    .weight(TextWeight::Semibold),
                            )
                            .content(
                                VStack::new()
                                    .spacing(StackSpacing::Sm)
                                    .child(
                                        Text::new(translations.spinorama_failed_load)
                                            .size(TextSize::Xs)
                                            .color(theme.error),
                                    )
                                    .child(Text::caption(err)),
                            )
                            .into_any_element()
                    } else if has_spinorama_curves {
                        let two_columns = preview_width >= 60.0 * sizing.effective_rem;
                        let column_width = if two_columns {
                            (preview_width - d.section.0 * sizing.effective_rem) / 2.0
                        } else {
                            preview_width
                        };
                        let plot_width = (column_width - 2.0 * d.card.0 * sizing.effective_rem).max(1.0);
			// ratio + space for legend and axis
                        let plot_height = plot_width / 1.5 + 80.0;

                        div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .gap(d.section)
                            // Row 1: CEA2034 Spinorama and PIR
                            .child(
                                div()
                                    .flex()
                                    .when(two_columns, gpui::Styled::flex_row)
                                    .when(!two_columns, gpui::Styled::flex_col)
                                    .w_full()
                                    .gap(d.section)
                                    // Left: CEA2034 Spinorama
                                    .child(
                                        div().flex_1().min_w_0().child(
                                            Card::new()
                                                .background(theme.surface)
                                                .header_background(theme.background_secondary)
                                                .border(theme.border)
                                                .header(
                                                    Text::new(translations.spinorama_title)
                                                        .color(theme.text_primary)
                                                        .weight(TextWeight::Semibold)
                                                        .size(TextSize::Xs),
                                                )
                                                .content(render_spinorama_cea2034_graph(
                                                    &spinorama_curves,
                                                    &theme,
                                                    plot_width,
                                                    plot_height,
                                                )),
                                        ),
                                    )
                                    // Right: PIR (Estimated In-Room Response)
                                    .child(
                                        div().flex_1().min_w_0().child(
                                            Card::new()
                                                .background(theme.surface)
                                                .header_background(theme.background_secondary)
                                                .border(theme.border)
                                                .header(
                                                    Text::new(translations.spinorama_pir)
                                                        .color(theme.text_primary)
                                                        .weight(TextWeight::Semibold)
                                                        .size(TextSize::Xs),
                                                )
                                                .content(render_spinorama_pir_graph(
                                                    &spinorama_curves,
                                                    graph_text,
                                                    &theme,
                                                    plot_width,
                                                    plot_height,
                                                )),
                                        ),
                                    ),
                            )
                            // Row 2: Horizontal and Vertical reflections
                            .child(
                                div()
                                    .flex()
                                    .when(two_columns, gpui::Styled::flex_row)
                                    .when(!two_columns, gpui::Styled::flex_col)
                                    .w_full()
                                    .gap(d.section)
                                    // Left: Horizontal reflections
                                    .child(
                                        div().flex_1().min_w_0().child(
                                            Card::new()
                                                .background(theme.surface)
                                                .header_background(theme.background_secondary)
                                                .border(theme.border)
                                                .header(
                                                    Text::new(translations.spinorama_horizontal)
                                                        .color(theme.text_primary)
                                                        .weight(TextWeight::Semibold)
                                                        .size(TextSize::Xs),
                                                )
                                                .content(render_spinorama_horizontal_graph(
                                                    &spinorama_curves,
                                                    graph_text,
                                                    &theme,
                                                    plot_width,
                                                    plot_height,
                                                )),
                                        ),
                                    )
                                    // Right: Vertical reflections
                                    .child(
                                        div().flex_1().min_w_0().child(
                                            Card::new()
                                                .background(theme.surface)
                                                .header_background(theme.background_secondary)
                                                .border(theme.border)
                                                .header(
                                                    Text::new(translations.spinorama_vertical)
                                                        .color(theme.text_primary)
                                                        .weight(TextWeight::Semibold)
                                                        .size(TextSize::Xs),
                                                )
                                                .content(render_spinorama_vertical_graph(
                                                    &spinorama_curves,
                                                    graph_text,
                                                    &theme,
                                                    plot_width,
                                                    plot_height,
                                                )),
                                        ),
                                    ),
                            )
                            .into_any_element()
                    } else {
                        Card::new()
                            .background(theme.surface)
                            .header_background(theme.background_secondary)
                            .border(theme.border)
                            .header(
                                Text::new(translations.spinorama_cea2034)
                                    .color(theme.text_primary)
                                    .weight(TextWeight::Semibold),
                            )
                            .content(Text::caption(discovery_text.spinorama_after_select))
                            .into_any_element()
                    },
                )
            })
    }
}
