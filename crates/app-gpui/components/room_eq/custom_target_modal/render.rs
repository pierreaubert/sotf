// intentional-file: fixed pixel values here are graph and plugin control geometry.
use super::chart_bounds_wrapper::ChartBoundsWrapper;
use super::consts::CHART_BOTTOM_MARGIN;
use super::consts::CHART_HEIGHT;
use super::consts::CHART_LEFT_MARGIN;
use super::consts::CHART_TOP_MARGIN;
use super::consts::CHART_WIDTH;
use super::consts::CONTROL_POINT_RADIUS;
use super::consts::MAX_DB;
use super::consts::MAX_FREQ;
use super::consts::MIN_DB;
use super::consts::MIN_FREQ;
use super::consts::calculate_plot_width;
use super::consts::freq_to_x;
use super::consts::level_to_y;
use super::consts::x_to_freq;
use super::consts::y_to_level;
use super::target_control_point_drag::TargetControlPointDrag;
use crate::app::AppState;
use crate::app::i18n::RoomEqReportTranslations;
use crate::app::types::{CustomTargetCurve, TargetCurveControlPoint};
use crate::components::design::Ds;
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{AnyElement, AppContext, Bounds, Entity, MouseButton, Pixels, div, px};
use gpui_px::{ChartTheme, ScaleType, line};
use gpui_ui_kit::{Button, ButtonSize, ButtonVariant, Dialog, DialogSize, Text, TextSize};
use std::cell::RefCell;
use std::rc::Rc;

impl PlayerView {
    /// Load a custom target curve from a JSON file
    pub(super) fn load_custom_target_curve(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "android")]
        {
            let state = self.state.clone();
            cx.spawn(async move |_, cx| {
                let result = match crate::android_files::choose_resource().await {
                    Ok(Some(path)) => std::fs::read_to_string(path)
                        .map_err(|error| error.to_string())
                        .and_then(|json| {
                            serde_json::from_str::<CustomTargetCurve>(&json)
                                .map_err(|error| error.to_string())
                        })
                        .map(Some),
                    Ok(None) => Ok(None),
                    Err(error) => Err(error),
                };
                state.update(cx, |state, cx| {
                    match result {
                        Ok(Some(curve)) => {
                            state
                                .app
                                .measurement_state
                                .room_eq_state
                                .custom_target_curve = curve
                        }
                        Ok(None) => {}
                        Err(error) => {
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::error(format!(
                                    "Could not load target curve: {error}"
                                )))
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let state_entity = self.state.clone();
            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_title("Load Target Curve")
                    .pick_file()
                    .await;

                if let Some(file) = file {
                    let path = file.path().to_path_buf();
                    match std::fs::read_to_string(&path) {
                        Ok(json) => match serde_json::from_str::<CustomTargetCurve>(&json) {
                            Ok(curve) => {
                                state_entity.update(cx, |state, cx| {
                                    state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .custom_target_curve = curve;
                                    cx.notify();
                                });
                            }
                            Err(e) => {
                                log::error!("Failed to parse target curve: {e}");
                            }
                        },
                        Err(e) => {
                            log::error!("Failed to read file: {e}");
                        }
                    }
                }
            })
            .detach();
        }
    }

    /// Save the current custom target curve to a JSON file
    pub(super) fn save_custom_target_curve(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "android")]
        {
            let curve = self
                .state
                .read(cx)
                .app
                .measurement_state
                .room_eq_state
                .custom_target_curve
                .clone();
            let state = self.state.clone();
            cx.spawn(async move |_, cx| {
                let result = match crate::android_files::choose_export("target_curve.json").await {
                    Ok(Some(path)) => {
                        let write = serde_json::to_vec_pretty(&curve)
                            .map_err(|error| error.to_string())
                            .and_then(|json| {
                                std::fs::write(path, json).map_err(|error| error.to_string())
                            });
                        match write {
                            Ok(()) => crate::android_files::publish_export().await.map(|()| true),
                            Err(error) => {
                                let _ = crate::android_files::cancel_export();
                                Err(error)
                            }
                        }
                    }
                    Ok(None) => Ok(false),
                    Err(error) => Err(error),
                };
                state.update(cx, |state, cx| {
                    match result {
                        Ok(true) => {
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::success("Target curve saved"))
                        }
                        Ok(false) => {}
                        Err(error) => {
                            state.app.ui_state.toast_message =
                                Some(crate::app::ToastMessage::error(format!(
                                    "Could not save target curve: {error}"
                                )))
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let state = self.state.read(cx);
            let curve = state
                .app
                .measurement_state
                .room_eq_state
                .custom_target_curve
                .clone();

            cx.spawn(async move |_, _cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_title("Save Target Curve")
                    .set_file_name("target_curve.json")
                    .save_file()
                    .await;

                if let Some(file) = file {
                    let path = file.path().to_path_buf();
                    match serde_json::to_string_pretty(&curve) {
                        Ok(json) => {
                            if let Err(e) = std::fs::write(&path, json) {
                                log::error!("Failed to write file: {e}");
                            }
                        }
                        Err(e) => {
                            log::error!("Failed to serialize target curve: {e}");
                        }
                    }
                }
            })
            .detach();
        }
    }

    /// Render the custom target curve editor modal
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(crate) fn render_custom_target_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let report_text = RoomEqReportTranslations::for_language(state.app.ui_state.language);
        let is_open = state
            .app
            .measurement_state
            .room_eq_state
            .dropdowns
            .custom_target_modal_open;

        if !is_open {
            return div().into_any_element();
        }

        let custom_curve = state
            .app
            .measurement_state
            .room_eq_state
            .custom_target_curve
            .clone();

        let is_presets_open = state
            .app
            .measurement_state
            .room_eq_state
            .dropdowns
            .custom_target_presets_open;

        let state_entity = self.state.clone();
        let view_entity = cx.entity().clone();

        Dialog::new("custom-target-modal")
            .title(translations.roomeq_custom_target_editor)
            .size(DialogSize::Full)
            .on_close({
                let state = state_entity.clone();
                move |_window, cx| {
                    let state = state.clone();
                    cx.defer(move |cx| {
                        state.update(cx, |state, _| {
                            state
                                .app
                                .measurement_state
                                .room_eq_state
                                .dropdowns
                                .custom_target_modal_open = false;
                            state
                                .app
                                .measurement_state
                                .room_eq_state
                                .dropdowns
                                .custom_target_presets_open = false;
                        });
                    });
                }
            })
            .content(
                div()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .flex()
                    .flex_col()
                    .gap(d.section)
                    // Header row with title and presets on right
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .child(Text::section_header(
                                translations.roomeq_custom_target_editor,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        Button::new(
                                            "presets-curve",
                                            translations.roomeq_presets_button,
                                        )
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .theme(theme.to_button_theme())
                                        .on_click({
                                            let state = state_entity.clone();
                                            move |_event, cx| {
                                                state.update(cx, |state, cx| {
                                                    let open = !state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .dropdowns
                                                        .custom_target_presets_open;
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .dropdowns
                                                        .custom_target_presets_open = open;
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    )
                                    .when(is_presets_open, |parent| {
                                        parent.child(
                                            div()
                                                .absolute()
                                                .top_full()
                                                .right_0()
                                                .mt(d.grid)
                                                .w_40()
                                                .bg(theme.surface)
                                                .border_1()
                                                .border_color(theme.border)
                                                .shadow_lg()
                                                .rounded(d.r_md)
                                                .p(d.grid)
                                                .flex()
                                                .flex_col()
                                                .gap(d.grid)
                                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                    cx.stop_propagation();
                                                })
                                                .child(render_preset_option(
                                                    "Flat",
                                                    CustomTargetCurve::new_flat(),
                                                    &state_entity,
                                                    &theme,
                                                    d,
                                                ))
                                                .child(render_preset_option(
                                                    "Near-field",
                                                    CustomTargetCurve::new_near_field(),
                                                    &state_entity,
                                                    &theme,
                                                    d,
                                                ))
                                                .child(render_preset_option(
                                                    "Mid-field",
                                                    CustomTargetCurve::new_mid_field(),
                                                    &state_entity,
                                                    &theme,
                                                    d,
                                                ))
                                                .child(render_preset_option(
                                                    "Far-field",
                                                    CustomTargetCurve::new_far_field(),
                                                    &state_entity,
                                                    &theme,
                                                    d,
                                                )),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        Text::new(translations.roomeq_graph_help)
                            .size(TextSize::Xs)
                            .color(theme.text_secondary),
                    )
                    .child(render_target_curve_graph(
                        state_entity.clone(),
                        &custom_curve,
                        report_text,
                        &theme,
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(d.gap)
                            .justify_end()
                            .child(
                                Button::new("load-curve", translations.roomeq_import_button)
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click({
                                        let view = view_entity.clone();
                                        move |_, cx| {
                                            view.update(cx, |view, cx| {
                                                view.load_custom_target_curve(cx);
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Button::new("save-curve", translations.roomeq_export_button)
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click({
                                        let view = view_entity.clone();
                                        move |_, cx| {
                                            view.update(cx, |view, cx| {
                                                view.save_custom_target_curve(cx);
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Button::new("done-curve", translations.roomeq_done_button)
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click({
                                        let state = state_entity.clone();
                                        move |_event, cx| {
                                            state.update(cx, |state, cx| {
                                                state
                                                    .app
                                                    .measurement_state
                                                    .room_eq_state
                                                    .dropdowns
                                                    .custom_target_modal_open = false;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
            )
            .into_any_element()
    }
}

fn render_preset_option(
    name: &str,
    curve: CustomTargetCurve,
    state_entity: &Entity<AppState>,
    theme: &crate::theme::Theme,
    d: Ds,
) -> impl IntoElement {
    let state = state_entity.clone();
    div()
        .p(d.pad_y)
        .rounded(d.r_sm)
        .hover(|s| s.bg(theme.surface_hover))
        .cursor_pointer()
        .child(
            Text::new(name.to_string())
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .on_mouse_down(MouseButton::Left, move |_event, _window, cx| {
            state.update(cx, |state, cx| {
                state
                    .app
                    .measurement_state
                    .room_eq_state
                    .custom_target_curve = curve.clone();
                state
                    .app
                    .measurement_state
                    .room_eq_state
                    .dropdowns
                    .custom_target_presets_open = false;
                cx.notify();
            });
        })
}

/// Render the target curve graph with interactive control points
#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Element builders accept owned snapshots and clone handles into deferred callbacks"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_target_curve_graph(
    entity: Entity<AppState>,
    curve: &CustomTargetCurve,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    let plot_width = calculate_plot_width();

    // Generate the interpolated curve for display
    let curve_data = curve.generate_curve();
    let frequencies: Vec<f64> = curve_data.iter().map(|(f, _)| *f).collect();
    let levels: Vec<f64> = curve_data.iter().map(|(_, l)| *l).collect();

    // Create chart theme
    let chart_theme = ChartTheme {
        plot_background: theme.plugin_palette.eq_curve_colors.background,
        grid_color: theme.plugin_palette.eq_curve_colors.grid,
        axis_line_color: theme.plugin_palette.graph_colors.grid,
        axis_label_color: theme.text_secondary,
        title_color: theme.text_primary,
        legend_text_color: theme.text_secondary,
    };

    // Build the chart
    let chart_builder = line(&frequencies, &levels)
        .x_scale(ScaleType::Log)
        .y_scale(ScaleType::Linear)
        .x_label("Frequency (Hz)")
        .y_label("Level (dB)")
        .x_range(MIN_FREQ, MAX_FREQ)
        .y_range(MIN_DB, MAX_DB)
        .size(CHART_WIDTH, CHART_HEIGHT)
        .color(0x003b_82f6) // Blue
        .stroke_width(2.5)
        .label(text.target_curve)
        .theme(chart_theme);

    let chart_element = match chart_builder.build() {
        Ok(chart) => chart.into_any_element(),
        Err(_) => div()
            .w(px(CHART_WIDTH))
            .h(px(CHART_HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.plugin_palette.eq_curve_colors.background)
            .text_color(theme.text_secondary)
            .child(text.chart_unavailable)
            .into_any_element(),
    };

    // Create control points
    let bounds_ref = Rc::new(RefCell::new(None::<Bounds<Pixels>>));
    let mut control_points: Vec<AnyElement> = Vec::new();

    for (i, point) in curve.control_points.iter().enumerate() {
        let x = freq_to_x(point.frequency, plot_width);
        let y = level_to_y(point.level_db);

        let entity_click = entity.clone();
        let entity_drag = entity.clone();
        let bounds_ref_drag = std::rc::Rc::clone(&bounds_ref);

        let control_point = div()
            .id(("target-control-point", i))
            .absolute()
            .left(px(x - CONTROL_POINT_RADIUS))
            .top(px(y - CONTROL_POINT_RADIUS))
            .w(px(CONTROL_POINT_RADIUS * 2.0))
            .h(px(CONTROL_POINT_RADIUS * 2.0))
            .rounded_full()
            .bg(theme.accent)
            .border(px(2.0))
            .border_color(theme.text_on_accent)
            .shadow_md()
            .cursor(gpui::CursorStyle::PointingHand)
            .hover(|s| s.size(px(CONTROL_POINT_RADIUS * 2.5)))
            .on_mouse_down(MouseButton::Left, {
                let point_idx = i;
                move |event, _window, cx| {
                    cx.stop_propagation();
                    if event.click_count >= 2 {
                        // Double-click: remove point (if more than 2 points)
                        entity_click.update(cx, |state, cx| {
                            state
                                .app
                                .measurement_state
                                .room_eq_state
                                .custom_target_curve
                                .remove_point(point_idx);
                            cx.notify();
                        });
                    }
                }
            })
            .on_drag(
                TargetControlPointDrag {
                    point_idx: i,
                    start_freq: point.frequency,
                    start_level: point.level_db,
                },
                |drag, _, _, cx| {
                    cx.stop_propagation();
                    cx.new(|_| drag.clone())
                },
            )
            .on_drag_move::<TargetControlPointDrag>({
                move |event, _window, cx| {
                    let Some(bounds) = *bounds_ref_drag.borrow() else {
                        return;
                    };
                    let drag_data = event.drag(cx);
                    let position = event.event.position;

                    let x_px: f32 = (position.x - bounds.origin.x).into();
                    let y_px: f32 = (position.y - bounds.origin.y).into();

                    let new_freq = x_to_freq(x_px, plot_width).clamp(MIN_FREQ, MAX_FREQ);
                    let new_level = y_to_level(y_px).clamp(MIN_DB, MAX_DB);

                    let point_idx = drag_data.point_idx;

                    entity_drag.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .custom_target_curve
                            .update_point(point_idx, new_freq, new_level);
                        cx.notify();
                    });
                }
            })
            .into_any_element();

        control_points.push(control_point);
    }

    // Create the container with click-to-add functionality
    let entity_add = entity.clone();
    let bounds_ref_add = std::rc::Rc::clone(&bounds_ref);

    let container = div()
        .id("target-curve-chart-container")
        .relative()
        .w(px(CHART_WIDTH))
        .h(px(CHART_HEIGHT))
        .child(chart_element)
        .children(control_points)
        .on_mouse_down(MouseButton::Left, move |event, _window, cx| {
            // Only add on single click
            if event.click_count == 1 {
                cx.stop_propagation();

                let Some(bounds) = *bounds_ref_add.borrow() else {
                    return;
                };

                let x_px: f32 = (event.position.x - bounds.origin.x).into();
                let y_px: f32 = (event.position.y - bounds.origin.y).into();

                // Check if click is within the plot area
                let x_in_range =
                    (CHART_LEFT_MARGIN..=CHART_LEFT_MARGIN + plot_width).contains(&x_px);
                let y_in_range =
                    (CHART_TOP_MARGIN..=CHART_HEIGHT - CHART_BOTTOM_MARGIN).contains(&y_px);
                if x_in_range && y_in_range {
                    let new_freq = x_to_freq(x_px, plot_width).clamp(MIN_FREQ, MAX_FREQ);
                    let new_level = y_to_level(y_px).clamp(MIN_DB, MAX_DB);

                    entity_add.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .custom_target_curve
                            .add_point(TargetCurveControlPoint::new(new_freq, new_level));
                        cx.notify();
                    });
                }
            }
        });

    ChartBoundsWrapper::new(container.into_any_element(), bounds_ref).into_any_element()
}
