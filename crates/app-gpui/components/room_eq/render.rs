use crate::app::i18n::RoomEqReportTranslations;
use crate::app::types::room_eq::RoomEqReviewGraphSettings;
use crate::components::design::Ds;
use crate::components::graphs::common::render_empty_state;
use crate::components::icons::IconName;
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{AnyElement, Entity, Hsla, SharedString, canvas, div, px, rems};
use gpui_px::LegendPosition;
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, NumberInput, NumberInputSize, StackSpacing, Text,
    TextSize, TextWeight, VStack,
};
use sotf_audio::signal_analysis as dsp;

mod chart_canvas;
mod consts;
mod fmt;
mod interpolate;
mod misc;
mod room;
mod room_eq_chart_series;
mod room_eq_report_curve;
mod sum;
mod types;

pub use misc::*;
pub use room::*;
pub use room_eq_report_curve::*;
pub use sum::*;
pub use types::*;

use chart_canvas::chart_canvas;
use consts::ROOM_EQ_CHANNEL_COLORS;
use consts::ROOM_EQ_DRIVER_OPACITIES;
use consts::ROOM_EQ_REVIEW_WIDE_BREAKPOINT_PX;
pub use consts::room_eq_chart_width;
use fmt::epa_metric_row;
use fmt::fmt_db;
use fmt::fmt_hz;
use fmt::fmt_ms;
use fmt::fmt_optional_db;
use fmt::fmt_optional_hz;
use fmt::fmt_optional_number;

use room_eq_chart_series::add_room_eq_corrected_lfe_sums;
use room_eq_chart_series::prepare_room_eq_chart_series;

#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_room_eq_report_summary(
    d: Ds,
    report: &RoomEqReportData,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    compact: bool,
    language: crate::app::i18n::Language,
) -> impl IntoElement {
    let labels = RoomEqReportTranslations::summary_labels(language);
    let improvement = report
        .pre_score
        .zip(report.post_score)
        .map(|(pre, post)| pre - post);

    Card::new()
        .background(theme.surface)
        .header_background(theme.background_secondary)
        .border(theme.border)
        .header(
            Text::new(text.optimization_summary)
                .color(theme.text_primary)
                .weight(TextWeight::Semibold),
        )
        .content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(
                    div()
                        .grid()
                        .grid_cols(if compact { 1 } else { 4 })
                        .gap(d.gap_md)
                        .child(render_room_eq_stat_item(labels[0], &report.version, theme))
                        .child(render_room_eq_stat_item(
                            labels[1],
                            report.algorithm.as_deref().unwrap_or("N/A"),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            labels[2],
                            report.loss_type.as_deref().unwrap_or("N/A"),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            text.iterations,
                            &report
                                .iterations
                                .map_or_else(|| "N/A".to_string(), |value| value.to_string()),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            labels[3],
                            &fmt_optional_number(report.pre_score, "{:.2}"),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            labels[4],
                            &fmt_optional_number(report.post_score, "{:.2}"),
                            theme,
                        ))
                        .child(render_room_eq_colored_stat_item(
                            labels[5],
                            &fmt_optional_number(improvement, "{:.2}"),
                            improvement.is_none_or(|v| v >= 0.0),
                            theme,
                        )),
                )
                .child(render_room_eq_stat_item(
                    labels[6],
                    report.timestamp.as_deref().unwrap_or("N/A"),
                    theme,
                ))
                .when_some(report.epa_preference_avg, |el, (pre, post)| {
                    let delta = post - pre;
                    el.child(render_room_eq_colored_stat_item(
                        labels[7],
                        &format!("{pre:.2} -> {post:.2} ({delta:+.2})"),
                        delta >= 0.0,
                        theme,
                    ))
                })
                .when_some(report.fir_masking.as_ref(), |el, fm| {
                    el.child(
                        div()
                            .grid()
                            .grid_cols(if compact { 1 } else { 3 })
                            .gap(d.gap_md)
                            .child(render_room_eq_stat_item(
                                &format!("FIR · {}", text.pre_audible_db),
                                &fmt_optional_number(fm.pre_audible_db, "{:.1} dB"),
                                theme,
                            ))
                            .child(render_room_eq_stat_item(
                                &format!("FIR · {}", text.post_audible_db),
                                &fmt_optional_number(fm.post_audible_db, "{:.1} dB"),
                                theme,
                            ))
                            .child(render_room_eq_stat_item(
                                &format!("FIR · {}", text.penalty),
                                &fmt_optional_number(fm.penalty, "{:.3}"),
                                theme,
                            )),
                    )
                }),
        )
        .into_any_element()
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_room_eq_bass_management_report(
    d: Ds,
    bass: &RoomEqReportBassManagement,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    Card::new()
        .background(theme.surface)
        .header_background(theme.background_secondary)
        // Keep the green-accent nuance from the previous design: bass
        // management succeeded → tint the border with `theme.success`.
        .border(theme.success)
        .header(
            Text::new(text.bass_management)
                .color(theme.text_primary)
                .weight(TextWeight::Semibold),
        )
        .content(
            VStack::new()
                .spacing(StackSpacing::Md)
                .child(
                    // The summary grid carries seven short scalar values
                    // — letting it stretch to 100 % of a wide card creates
                    // 200-px-wide cells of mostly whitespace. Cap the
                    // width so the grid sits compactly at the left edge.
                    // intentional: stat-grid width is layout-driven px.
                    div()
                        .flex_none()
                        .max_w(px(720.0))
                        .grid()
                        .grid_cols(4)
                        .gap(d.gap_md)
                        .child(render_room_eq_stat_item(
                            "Enabled",
                            if bass.enabled { "yes" } else { "no" },
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            "Crossover",
                            &format!(
                                "{} @ {}",
                                bass.crossover_type,
                                fmt_optional_hz(bass.crossover_frequency_hz)
                            ),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            "LFE gain",
                            &fmt_db(bass.lfe_playback_gain_db),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            "Shared sub gain",
                            &fmt_optional_db(bass.applied_sub_gain_db),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            "Physical bass outputs",
                            &if bass.physical_outputs.is_empty() {
                                "-".to_string()
                            } else {
                                bass.physical_outputs.join(", ")
                            },
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            "Route count",
                            &bass.route_count.to_string(),
                            theme,
                        ))
                        .child(render_room_eq_stat_item(
                            "Graph mode",
                            if bass.route_count > 0 {
                                "route branches"
                            } else {
                                "linear / none"
                            },
                            theme,
                        )),
                )
                .when(!bass.advisories.is_empty(), |el| {
                    el.child(
                        Text::new(bass.advisories.join("; "))
                            .size(TextSize::Xs)
                            .color(theme.warning),
                    )
                })
                .when(!bass.routes.is_empty() || bass.headroom.is_some(), |el| {
                    // Wrap charts in a flex-row that owns its own
                    // x AND y gap so the headroom plot doesn't overlap
                    // the routing plot when the card narrows enough to
                    // force the second chart onto a new line. `.gap(_)`
                    // in GPUI sets both axes, which is what we want here.
                    el.child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .justify_start()
                            .gap(d.gap_md)
                            .when(!bass.routes.is_empty(), |row| {
                                row.child(render_room_eq_bass_routing_chart(bass, text, theme))
                            })
                            .when_some(bass.headroom.as_ref(), |row, headroom| {
                                row.child(render_room_eq_bass_headroom_chart(headroom, text, theme))
                            }),
                    )
                })
                .when(!bass.routes.is_empty(), |el| {
                    el.child(render_room_eq_bass_routes_table(d, bass, theme))
                })
                .when(!bass.groups.is_empty(), |el| {
                    el.child(render_room_eq_bass_groups_table(d, bass, theme))
                })
                .when(!bass.sub_outputs.is_empty(), |el| {
                    el.child(render_room_eq_bass_sub_outputs_table(d, bass, theme))
                }),
        )
        .into_any_element()
}

fn render_room_eq_stat_item(
    label: &str,
    value: &str,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            Text::new(label.to_string())
                .size(TextSize::Xs)
                .weight(TextWeight::Semibold)
                .color(theme.text_secondary),
        )
        .child(
            Text::new(value.to_string())
                .size(TextSize::Sm)
                .color(theme.text_primary),
        )
        .into_any_element()
}

fn render_room_eq_colored_stat_item(
    label: &str,
    value: &str,
    positive: bool,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            Text::new(label.to_string())
                .size(TextSize::Xs)
                .weight(TextWeight::Semibold)
                .color(theme.text_secondary),
        )
        .child(
            Text::new(value.to_string())
                .size(TextSize::Sm)
                .weight(TextWeight::Semibold)
                .color(if positive { theme.success } else { theme.error }),
        )
        .into_any_element()
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "UI controls and graph coordinates use approximate floating-point parameter values"
)]
fn render_room_eq_bass_routing_chart(
    bass: &RoomEqReportBassManagement,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    use d3rs::sankey::{SankeyLayout, SankeyLinkInput};
    use d3rs::shape::path::PathBuilder as D3PathBuilder;

    let mut node_names = Vec::<String>::new();
    let mut add_node = |name: String| {
        if !node_names.iter().any(|existing| existing == &name) {
            node_names.push(name);
        }
    };

    let display_routes = &bass.routes;
    let links: Vec<SankeyLinkInput> = display_routes
        .iter()
        .map(|route| {
            let source = format!("in: {}", route.source_channel);
            let target = format!("out: {}", route.destination);
            add_node(source.clone());
            add_node(target.clone());
            SankeyLinkInput {
                source,
                target,
                value: route.matrix_gain.abs().max(0.05),
            }
        })
        .collect();

    if links.is_empty() {
        return render_empty_state(IconName::AudioWaveform, "No routing graph data", theme);
    }

    let width = 350.0;
    let height = (220.0 + 12.0 * display_routes.len() as f64).clamp(260.0, 350.0);
    let result = SankeyLayout::new()
        .width(width)
        .height(height)
        .margins(12.0, 18.0, 12.0, 18.0)
        .node_width(16.0)
        .node_padding(12.0)
        .compute(&node_names, &links);

    let mut paths = Vec::<d3rs::shape::path::Path>::new();
    let mut colors = Vec::<Hsla>::new();
    for (link, route) in result.links.iter().zip(display_routes.iter()) {
        let source = &result.nodes[link.source];
        let target = &result.nodes[link.target];
        let sx = source.x1;
        let tx = target.x0;
        let cx = f64::midpoint(sx, tx);
        let half_width = link.width / 2.0;
        paths.push(
            D3PathBuilder::new()
                .move_to(sx, link.y0 - half_width)
                .cubic_curve_to(
                    cx,
                    link.y0 - half_width,
                    cx,
                    link.y1 - half_width,
                    tx,
                    link.y1 - half_width,
                )
                .line_to(tx, link.y1 + half_width)
                .cubic_curve_to(
                    cx,
                    link.y1 + half_width,
                    cx,
                    link.y0 + half_width,
                    sx,
                    link.y0 + half_width,
                )
                .close_path()
                .build(),
        );
        colors.push(room_eq_route_color(&route.route_kind).opacity(0.52));
    }

    for node in &result.nodes {
        paths.push(
            D3PathBuilder::new()
                .move_to(node.x0, node.y0)
                .line_to(node.x1, node.y0)
                .line_to(node.x1, node.y1)
                .line_to(node.x0, node.y1)
                .close_path()
                .build(),
        );
        colors.push(Hsla::from(theme.text_secondary).opacity(0.86));
    }

    let max_layer = result
        .nodes
        .iter()
        .map(|node| node.layer)
        .max()
        .unwrap_or_default();
    let labels: Vec<(String, f64, f64, bool)> = result
        .nodes
        .iter()
        .filter(|node| node.y1 - node.y0 > 5.0)
        .map(|node| {
            let is_right = node.layer > max_layer / 2;
            let x = if is_right {
                node.x0 - 6.0
            } else {
                node.x1 + 6.0
            };
            let y = f64::midpoint(node.y0, node.y1);
            (node.id.clone(), x, y, is_right)
        })
        .collect();

    let chart = div()
        .relative()
        .w(px(width as f32))
        .h(px(height as f32))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .rounded(px(4.0))
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, _, _| {
                    let bounds_width: f32 = bounds.size.width.into();
                    let bounds_height: f32 = bounds.size.height.into();
                    let scale_x = bounds_width / width as f32;
                    let scale_y = bounds_height / height as f32;
                    paths
                        .iter()
                        .filter_map(|path| {
                            room_eq_d3rs_path_to_gpui(path, bounds, 0.0, 0.0, scale_x, scale_y)
                        })
                        .collect::<Vec<_>>()
                },
                move |_bounds, paths, window, _| {
                    for (idx, path) in paths.into_iter().enumerate() {
                        if let Some(color) = colors.get(idx) {
                            window.paint_path(path, *color);
                        }
                    }
                },
            )
            .size_full(),
        )
        .children(labels.into_iter().map(|(label, x, y, is_right)| {
            let mut label_el = div()
                .absolute()
                .top(px(y as f32 - 6.0))
                .text_size(px(10.0))
                .line_height(px(11.0))
                .text_color(theme.text_primary);
            if is_right {
                label_el = label_el.right(px((width - x) as f32));
            } else {
                label_el = label_el.left(px(x as f32));
            }
            label_el.child(label)
        }))
        .into_any_element();

    div()
        .w(px(width as f32))
        .child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(
                    Text::new(text.bass_routing_graph)
                        .weight(TextWeight::Semibold)
                        .size(TextSize::Xs)
                        .color(theme.text_primary),
                )
                .child(chart),
        )
        .into_any_element()
}

#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_room_eq_bass_headroom_chart(
    headroom: &RoomEqReportBassHeadroom,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    use gpui_px::{BarTheme, bar};

    let labels: Vec<String> = headroom
        .per_output
        .iter()
        .map(|output| output.output_role.clone())
        .collect();
    let rms: Vec<f64> = headroom
        .per_output
        .iter()
        .map(|output| output.rms_bus_gain_db)
        .collect();
    let peak: Vec<f64> = headroom
        .per_output
        .iter()
        .map(|output| output.coherent_peak_gain_db)
        .collect();
    let lfe: Vec<f64> = headroom
        .per_output
        .iter()
        .map(|output| output.lfe_contribution_db)
        .collect();
    let bar_theme = BarTheme {
        axis_label_color: theme.text_secondary,
        axis_line_color: theme.border,
        plot_background: theme.surface,
        title_color: theme.text_primary,
        legend_text_color: theme.text_secondary,
    };

    let chart = bar(&labels, &rms)
        .label(text.rms_programme_gain)
        .color(0x004a_90d9)
        .add_series(&peak, Some("Coherent peak gain"), 0x00e7_4c3c, 0.78)
        .add_series(&lfe, Some("LFE contribution"), 0x00e6_7e22, 0.72)
        .legend_position(LegendPosition::Bottom)
        .theme(bar_theme)
        .size(350.0, 260.0)
        .build()
        .map_or_else(
            |e| {
                log::warn!("RoomEQ bass headroom chart build failed: {e:?}");
                render_empty_state(
                    IconName::AudioWaveform,
                    "Unable to render headroom chart",
                    theme,
                )
            },
            gpui::IntoElement::into_any_element,
        );

    div()
        .w(px(350.0))
        .child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(
                    Text::new(format!(
                        "Bass Bus Headroom Simulation ({}, {}, margin {}, worst {})",
                        headroom.model,
                        if headroom.pass { "pass" } else { "fail" },
                        fmt_db(headroom.margin_db),
                        fmt_hz(headroom.worst_frequency_hz)
                    ))
                    .weight(TextWeight::Semibold)
                    .size(TextSize::Xs)
                    .color(theme.text_primary),
                )
                .child(chart),
        )
        .into_any_element()
}

fn render_room_eq_bass_routes_table(
    d: Ds,
    bass: &RoomEqReportBassManagement,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    render_room_eq_table(
        d,
        "Bass Routes",
        &[
            "Source",
            "Destination",
            "Kind",
            "XO",
            "Gain",
            "Delay",
            "Polarity",
        ],
        bass.routes.iter().map(|route| {
            vec![
                route.source_channel.clone(),
                route.destination.clone(),
                route_display_name(&route.route_kind).to_string(),
                format!(
                    "{} @ {}",
                    route.crossover_type,
                    fmt_optional_hz(route.high_pass_hz.or(route.low_pass_hz))
                ),
                fmt_db(route.gain_db),
                fmt_ms(route.delay_ms),
                if route.polarity_inverted {
                    "inverted"
                } else {
                    "normal"
                }
                .to_string(),
            ]
        }),
        theme,
    )
}

fn render_room_eq_bass_groups_table(
    d: Ds,
    bass: &RoomEqReportBassManagement,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    render_room_eq_table(
        d,
        "Per-Speaker-Group Crossovers",
        &[
            "Group",
            "Roles",
            "Type",
            "Selected XO",
            "Main delay",
            "Bass delay",
            "Invert",
            "Trim",
            "Advisories",
        ],
        bass.groups.iter().map(|group| {
            vec![
                group.group_id.clone(),
                group.roles.join(", "),
                group.crossover_type.clone(),
                fmt_optional_hz(group.selected_crossover_hz),
                fmt_ms(group.main_delay_ms),
                fmt_ms(group.bass_route_delay_ms),
                if group.polarity_inverted { "yes" } else { "no" }.to_string(),
                fmt_db(group.trim_db),
                if group.advisories.is_empty() {
                    "-".to_string()
                } else {
                    group.advisories.join(", ")
                },
            ]
        }),
        theme,
    )
}

fn render_room_eq_bass_sub_outputs_table(
    d: Ds,
    bass: &RoomEqReportBassManagement,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    render_room_eq_table(
        d,
        "Physical Bass Outputs",
        &["Output", "Strategy", "Gain", "Delay", "Invert", "Headroom"],
        bass.sub_outputs.iter().map(|output| {
            vec![
                output.output_role.clone(),
                output.strategy_source.clone(),
                fmt_db(output.gain_db),
                fmt_ms(output.delay_ms),
                if output.polarity_inverted {
                    "yes"
                } else {
                    "no"
                }
                .to_string(),
                fmt_db(output.headroom_contribution_db),
            ]
        }),
        theme,
    )
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
)]
fn render_room_eq_table(
    d: Ds,
    title: &str,
    headers: &[&str],
    rows: impl IntoIterator<Item = Vec<String>>,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    let rows: Vec<Vec<String>> = rows.into_iter().collect();
    let cols = headers.len().min(u16::MAX as usize) as u16;
    // Tables are sized to content with a hard cap so they don't stretch
    // to fill the parent in wide windows. ~720px fits 6–9 columns
    // comfortably.
    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(Text::label(title.to_string()))
        .child(
            div()
                .flex_none()
                .max_w(px(720.0)) // intentional: table widths are layout-driven
                .flex()
                .flex_col()
                .border_1()
                .border_color(theme.border)
                .rounded(d.r_md)
                .overflow_hidden()
                .child(
                    div()
                        .grid()
                        .grid_cols(cols)
                        .bg(theme.background_secondary)
                        .children(headers.iter().map(|header| {
                            div()
                                .px(d.pad_x)
                                .py(d.pad_y_half)
                                .child(Text::label((*header).to_string()))
                        })),
                )
                .children(rows.into_iter().map(|row| {
                    div()
                        .grid()
                        .grid_cols(cols)
                        .children(row.into_iter().map(|cell| {
                            div()
                                .px(d.pad_x)
                                .py(d.pad_y_half)
                                .border_t_1()
                                .border_color(theme.border)
                                .child(Text::new(cell).size(TextSize::Xs).color(theme.text_primary))
                        }))
                })),
        )
        .into_any_element()
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_room_eq_report_overview(
    d: Ds,
    report: &RoomEqReportData,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    original_settings: RoomEqReviewGraphSettings,
    eq_settings: RoomEqReviewGraphSettings,
    corrected_settings: RoomEqReviewGraphSettings,
    original_controls: Option<gpui::AnyElement>,
    eq_controls: Option<gpui::AnyElement>,
    corrected_controls: Option<gpui::AnyElement>,
    window_width: f32,
) -> impl IntoElement {
    let mut original_series = Vec::new();
    let mut corrected_series = Vec::new();
    let mut eq_series = Vec::new();

    for (idx, channel) in report.channels.iter().enumerate() {
        let color = ROOM_EQ_CHANNEL_COLORS[idx % ROOM_EQ_CHANNEL_COLORS.len()];
        if channel.driver_initial_curves.is_empty() {
            if let Some(curve) = channel.initial_curve.clone() {
                original_series.push(RoomEqChartSeries {
                    channel_name: Some(channel.name.clone()),
                    label: format!("Original: {}", channel.name),
                    curve,
                    color,
                    stroke_width: 2.0,
                    opacity: 1.0,
                });
            }
        } else {
            for (driver_idx, driver) in channel.driver_initial_curves.iter().enumerate() {
                original_series.push(RoomEqChartSeries {
                    channel_name: Some(channel.name.clone()),
                    label: format!("Original: {}/{}", channel.name, driver.driver_name),
                    curve: driver.curve.clone(),
                    color,
                    stroke_width: 2.0,
                    opacity: ROOM_EQ_DRIVER_OPACITIES[driver_idx % ROOM_EQ_DRIVER_OPACITIES.len()],
                });
            }
        }

        if let Some(curve) = channel.eq_response.clone() {
            eq_series.push(RoomEqChartSeries {
                channel_name: Some(channel.name.clone()),
                label: format!("EQ: {}", channel.name),
                curve,
                color,
                stroke_width: 2.0,
                opacity: 1.0,
            });
        }

        if let Some(curve) = channel.final_curve.clone() {
            corrected_series.push(RoomEqChartSeries {
                channel_name: Some(channel.name.clone()),
                label: format!("Corrected: {}", channel.name),
                curve,
                color,
                stroke_width: 2.0,
                opacity: 1.0,
            });
        }
    }
    add_room_eq_corrected_lfe_sums(report, &mut corrected_series);

    // Stack overview plots on narrow windows. Canvas widths are measured
    // from their grid cells; the viewport estimate only sets plot height.
    let overview_columns = if window_width >= ROOM_EQ_REVIEW_WIDE_BREAKPOINT_PX {
        3
    } else {
        1
    };
    // intentional-file: chart canvas dimensions are layout-driven px.
    let overview_chart_width = room_eq_chart_width(
        (window_width - 104.0) / f32::from(overview_columns),
        280.0,
        900.0,
    );
    let overview_chart_height = (overview_chart_width * 0.62).clamp(220.0, 520.0);
    let chart_size = (overview_chart_width, overview_chart_height);
    let original_chart = render_room_eq_curve_chart(
        "All Original Curves",
        original_series,
        theme,
        original_settings,
        (20.0, 20000.0),
        (-40.0, 10.0),
        "SPL (dB)",
        "room-eq-overview-original",
        None,
        original_controls,
        chart_size,
        LegendPosition::Bottom,
    );
    let eq_chart = render_room_eq_curve_chart(
        "All EQ Responses",
        eq_series,
        theme,
        eq_settings,
        (20.0, 20000.0),
        (-15.0, 15.0),
        "EQ (dB)",
        "room-eq-overview-eq",
        None,
        eq_controls,
        chart_size,
        LegendPosition::Bottom,
    );
    let corrected_chart = render_room_eq_curve_chart(
        "All Corrected Curves",
        corrected_series,
        theme,
        corrected_settings,
        (20.0, 20000.0),
        (-40.0, 10.0),
        "SPL (dB)",
        "room-eq-overview-corrected",
        None,
        corrected_controls,
        chart_size,
        LegendPosition::Bottom,
    );
    let charts = div()
        .grid()
        .grid_cols(overview_columns)
        .gap(d.gap_md)
        .child(original_chart)
        .child(eq_chart)
        .child(corrected_chart)
        .into_any_element();

    Card::new()
        .background(theme.surface)
        .header_background(theme.background_secondary)
        .border(theme.border)
        .header(
            Text::new(text.all_channels_overview)
                .color(theme.text_primary)
                .weight(TextWeight::Semibold),
        )
        .content(VStack::new().spacing(StackSpacing::Md).child(charts))
        .into_any_element()
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_room_eq_report_channel(
    d: Ds,
    channel: &RoomEqReportChannel,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    full_settings: RoomEqReviewGraphSettings,
    zoom_settings: RoomEqReviewGraphSettings,
    eq_settings: RoomEqReviewGraphSettings,
    full_controls: Option<gpui::AnyElement>,
    zoom_controls: Option<gpui::AnyElement>,
    eq_controls: Option<gpui::AnyElement>,
    interactive_state: Option<&gpui_px::interaction::InteractiveChartState>,
    window_width: f32,
) -> impl IntoElement {
    let reference = channel
        .final_curve
        .as_ref()
        .or(channel.initial_curve.as_ref());
    let zoom_center = reference.map_or(0.0, |curve| {
        room_eq_average_spl_in_range(curve, 20.0, 1200.0)
    });

    let mut full_series = Vec::new();
    if let Some(curve) = channel.initial_curve.clone() {
        full_series.push(RoomEqChartSeries {
            channel_name: Some(channel.name.clone()),
            label: "Before EQ".to_string(),
            curve,
            color: 0x00ff_6464,
            stroke_width: 2.0,
            opacity: 0.8,
        });
    }
    if let Some(curve) = channel.final_curve.clone() {
        full_series.push(RoomEqChartSeries {
            channel_name: Some(channel.name.clone()),
            label: "After EQ".to_string(),
            curve,
            color: 0x0064_c864,
            stroke_width: 2.0,
            opacity: 0.9,
        });
    }

    let mut eq_series = Vec::new();
    if let Some(curve) = channel.eq_response.clone() {
        eq_series.push(RoomEqChartSeries {
            channel_name: Some(channel.name.clone()),
            label: format!("EQ: {}", channel.name),
            curve,
            color: 0x001f_77b4,
            stroke_width: 2.0,
            opacity: 1.0,
        });
    }

    // Decide per-channel layout from the actual viewport width: when
    // the inner column is wide enough to host two charts side by side
    // we use a 2-column grid, otherwise we stack to keep each chart
    // legible. Canvas widths are measured from the resulting cells; this
    // viewport estimate only determines chart height.
    // intentional-file: chart canvas dimensions are layout-driven px.
    let two_col = window_width >= ROOM_EQ_REVIEW_WIDE_BREAKPOINT_PX;
    let curve_chart_width = if two_col {
        room_eq_chart_width((window_width - 120.0) / 2.0, 420.0, 1100.0)
    } else {
        room_eq_chart_width(window_width - 120.0, 640.0, 1400.0)
    };
    let curve_chart_height = (curve_chart_width * 0.5).clamp(260.0, 540.0);
    let curve_chart_size = (curve_chart_width, curve_chart_height);
    let ir_chart_size = (curve_chart_width, (curve_chart_height * 0.85).max(220.0));
    let full_chart = render_room_eq_curve_chart(
        "Full Range",
        full_series.clone(),
        theme,
        full_settings,
        (20.0, 20000.0),
        (-40.0, 10.0),
        "SPL (dB)",
        "room-eq-channel-full",
        interactive_state,
        full_controls,
        curve_chart_size,
        LegendPosition::Bottom,
    );
    let zoom_chart = render_room_eq_curve_chart(
        "Zoomed 20-1200 Hz",
        full_series,
        theme,
        zoom_settings,
        (20.0, 1200.0),
        (zoom_center - 10.0, zoom_center + 10.0),
        "SPL (dB)",
        "room-eq-channel-zoom",
        None,
        zoom_controls,
        curve_chart_size,
        LegendPosition::Bottom,
    );
    let eq_chart = render_room_eq_curve_chart(
        "EQ Response",
        eq_series,
        theme,
        eq_settings,
        (20.0, 20000.0),
        (-15.0, 15.0),
        "EQ (dB)",
        "room-eq-channel-eq",
        None,
        eq_controls,
        curve_chart_size,
        LegendPosition::Bottom,
    );
    let has_ir = channel.pre_ir.is_some() || channel.post_ir.is_some();
    let channel_charts = if two_col {
        div()
            .grid()
            .grid_cols(2)
            .gap(d.section)
            .child(full_chart)
            .child(zoom_chart)
            .child(eq_chart)
            .when(has_ir, |el| {
                el.child(render_room_eq_ir_chart(channel, text, theme, ir_chart_size))
            })
            .into_any_element()
    } else {
        VStack::new()
            .spacing(StackSpacing::Md)
            .child(full_chart)
            .child(zoom_chart)
            .child(eq_chart)
            .when(has_ir, |el| {
                el.child(render_room_eq_ir_chart(channel, text, theme, ir_chart_size))
            })
            .into_any_element()
    };

    // EPA scores and EQ filter passes are intentionally NOT rendered
    // here: both have been lifted to their own top-level cards in
    // `render_room_eq_review` so the user can scan EPA per channel and
    // copy filter values for every channel without having to switch the
    // channel tab. Charts remain per-tab because they are heavy and
    // user-driven.
    div()
        .id(SharedString::from(format!(
            "room-eq-report-channel-{}",
            channel.name
        )))
        .w_full()
        .child(
            VStack::new()
                .spacing(StackSpacing::Md)
                .child(
                    Text::new(format!("Channel: {}", channel.name))
                        .weight(TextWeight::Semibold)
                        .size(TextSize::Sm)
                        .color(theme.text_primary),
                )
                .child(channel_charts),
        )
        .into_any_element()
}

#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_room_eq_epa_table(
    d: Ds,
    epa: &RoomEqReportEpaComparison,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    let rows = [
        epa_metric_row(
            "preference",
            text.preference,
            epa.pre.preference,
            epa.post.preference,
            "{:+.2}",
        ),
        epa_metric_row(
            "evaluation",
            text.evaluation,
            epa.pre.evaluation,
            epa.post.evaluation,
            "{:+.2}",
        ),
        epa_metric_row(
            "potency",
            text.potency,
            epa.pre.potency,
            epa.post.potency,
            "{:+.2}",
        ),
        epa_metric_row(
            "activity",
            text.activity,
            epa.pre.activity,
            epa.post.activity,
            "{:+.2}",
        ),
        epa_metric_row(
            "sharpness_acum",
            text.sharpness_acum,
            epa.pre.sharpness_acum,
            epa.post.sharpness_acum,
            "{:+.2}",
        ),
        epa_metric_row(
            "roughness",
            text.roughness,
            epa.pre.roughness,
            epa.post.roughness,
            "{:+.3}",
        ),
        epa_metric_row(
            "total_loudness_sone",
            text.total_loudness_sone,
            epa.pre.total_loudness_sone,
            epa.post.total_loudness_sone,
            "{:+.2}",
        ),
        epa_metric_row(
            "loudness_balance",
            text.loudness_balance,
            epa.pre.loudness_balance,
            epa.post.loudness_balance,
            "{:+.3}",
        ),
    ];

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(render_room_eq_epa_metric_table(d, &rows, text, theme))
        .child(
            Text::new(text.epa_interpretation)
                .size(TextSize::Xs)
                .color(theme.text_secondary),
        )
        .into_any_element()
}

/// Specialized EPA metric table that paints the "After EQ" and "Delta"
/// cells green when the metric improved and red when it regressed.
/// Whether higher is better varies per metric (see the legend below the
/// table), so a single ✓/✗ glyph in the After EQ and Delta columns
/// short-circuits the cognitive overhead of remembering the rule for
/// every row.
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
)]
fn render_room_eq_epa_metric_table(
    d: Ds,
    rows: &[(bool, String, String, String, String, bool)],
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    let headers = [text.metric, text.before_eq, text.after_eq, text.delta];
    let cols = headers.len() as u16;
    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.epa_scores)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .child(
            div()
                .flex_none()
                .max_w(px(720.0)) // intentional: epa table compact width.
                .flex()
                .flex_col()
                .border_1()
                .border_color(theme.border)
                .rounded(d.r_md)
                .overflow_hidden()
                .child(
                    div()
                        .grid()
                        .grid_cols(cols)
                        .bg(theme.background_secondary)
                        .children(headers.iter().map(|header| {
                            div().p(d.pad_y_half).px(d.pad_x).child(
                                Text::new((*header).to_string())
                                    .size(TextSize::Xs)
                                    .weight(TextWeight::Semibold)
                                    .color(theme.text_secondary),
                            )
                        })),
                )
                .children(rows.iter().map(|(_, label, pre, post, delta, improved)| {
                    let verdict_color = if *improved {
                        theme.success
                    } else {
                        theme.error
                    };
                    let mark = if *improved { "✓ " } else { "✗ " };
                    div()
                        .grid()
                        .grid_cols(cols)
                        .child(
                            div()
                                .p(d.pad_y_half)
                                .px(d.pad_x)
                                .border_t_1()
                                .border_color(theme.border)
                                .child(
                                    Text::new(label.clone())
                                        .size(TextSize::Xs)
                                        .color(theme.text_primary),
                                ),
                        )
                        .child(
                            div()
                                .p(d.pad_y_half)
                                .px(d.pad_x)
                                .border_t_1()
                                .border_color(theme.border)
                                .child(
                                    Text::new(pre.clone())
                                        .size(TextSize::Xs)
                                        .color(theme.text_primary),
                                ),
                        )
                        .child(
                            div()
                                .p(d.pad_y_half)
                                .px(d.pad_x)
                                .border_t_1()
                                .border_color(theme.border)
                                .child(
                                    Text::new(format!("{mark}{post}"))
                                        .size(TextSize::Xs)
                                        .weight(TextWeight::Semibold)
                                        .color(verdict_color),
                                ),
                        )
                        .child(
                            div()
                                .p(d.pad_y_half)
                                .px(d.pad_x)
                                .border_t_1()
                                .border_color(theme.border)
                                .child(
                                    Text::new(format!("{mark}{delta}"))
                                        .size(TextSize::Xs)
                                        .weight(TextWeight::Semibold)
                                        .color(verdict_color),
                                ),
                        )
                })),
        )
        .into_any_element()
}

fn render_room_eq_filter_details(
    d: Ds,
    passes: &[RoomEqReportEqPass],
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    // The wrapping card already carries the "EQ Filters" title, so we
    // skip a redundant sub-header here. Each pass renders with its
    // colored `display_name` as the per-section legend, which is the
    // real signal of what each filter group is for.
    VStack::new()
        .spacing(StackSpacing::Sm)
        .children(passes.iter().map(|pass| {
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(
                    Text::new(pass.display_name.clone())
                        .weight(TextWeight::Semibold)
                        .size(TextSize::Xs)
                        .color(rgba_from_u32(pass.color)),
                )
                .child(render_room_eq_table(
                    d,
                    "",
                    &["#", "Type", "Frequency", "Q", "Gain"],
                    pass.filters.iter().enumerate().map(|(idx, filter)| {
                        vec![
                            (idx + 1).to_string(),
                            filter.filter_type.to_ascii_uppercase(),
                            fmt_hz(filter.freq),
                            format!("{:.2}", filter.q),
                            fmt_db(filter.db_gain),
                        ]
                    }),
                    theme,
                ))
        }))
        .into_any_element()
}

/// Top-level card listing EPA Psychoacoustic Scores for every channel.
///
/// Lifted out of the per-channel "Selected channel result" panel so the
/// user can compare metrics across channels without switching tabs.
/// Each channel renders its own sub-block with a heading carrying the
/// channel name, and only channels that have EPA data populated are
/// included; if no channel has EPA, the function returns an empty stub
/// so callers can chain it unconditionally.
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_room_eq_epa_card(
    d: Ds,
    report: &RoomEqReportData,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    let channels_with_epa: Vec<_> = report
        .channels
        .iter()
        .filter_map(|channel| channel.epa.as_ref().map(|epa| (channel, epa)))
        .collect();
    if channels_with_epa.is_empty() {
        return div().into_any_element();
    }

    let mut content = VStack::new().spacing(StackSpacing::Md);
    for (channel, epa) in channels_with_epa {
        content = content.child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(
                    Text::new(format!("{}: {}", text.channel, channel.name))
                        .weight(TextWeight::Semibold)
                        .size(TextSize::Sm)
                        .color(theme.text_primary),
                )
                .child(render_room_eq_epa_table(d, epa, text, theme)),
        );
    }

    Card::new()
        .background(theme.surface)
        .header_background(theme.background_secondary)
        .border(theme.border)
        .header(
            Text::new(text.epa_scores)
                .color(theme.text_primary)
                .weight(TextWeight::Semibold),
        )
        .content(content)
        .into_any_element()
}

/// Top-level card listing the EQ filter pipeline for every channel.
///
/// Each channel appears with its name as a sub-heading and its filter
/// passes rendered as compact tables. This replaces the previous design
/// where filter details only showed for the currently-selected channel
/// tab — copying or auditing filters across channels required tab
/// switching, which made it impossible to compare passes side-by-side.
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_room_eq_filters_card(
    d: Ds,
    report: &RoomEqReportData,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> gpui::AnyElement {
    let channels_with_filters: Vec<&RoomEqReportChannel> = report
        .channels
        .iter()
        .filter(|channel| !channel.eq_passes.is_empty())
        .collect();
    if channels_with_filters.is_empty() {
        return div().into_any_element();
    }

    let mut content = VStack::new().spacing(StackSpacing::Md);
    for channel in channels_with_filters {
        content = content.child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(
                    Text::new(format!("{}: {}", text.channel, channel.name))
                        .weight(TextWeight::Semibold)
                        .size(TextSize::Sm)
                        .color(theme.text_primary),
                )
                .child(render_room_eq_filter_details(d, &channel.eq_passes, theme)),
        );
    }

    Card::new()
        .background(theme.surface)
        .header_background(theme.background_secondary)
        .border(theme.border)
        .header(
            Text::new(text.eq_filters)
                .color(theme.text_primary)
                .weight(TextWeight::Semibold),
        )
        .content(content)
        .into_any_element()
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
fn render_room_eq_curve_chart(
    title: &str,
    mut series: Vec<RoomEqChartSeries>,
    theme: &crate::theme::Theme,
    settings: RoomEqReviewGraphSettings,
    x_range: (f64, f64),
    y_range: (f64, f64),
    y_label: &str,
    interactive_id: &'static str,
    interactive_state: Option<&gpui_px::interaction::InteractiveChartState>,
    controls: Option<gpui::AnyElement>,
    chart_size: (f32, f32),
    legend_position: LegendPosition,
) -> gpui::AnyElement {
    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, line};

    series.retain(|series| !series.curve.is_empty());
    let Some(_) = series.first() else {
        return VStack::new()
            .spacing(StackSpacing::Xs)
            .child(
                Text::new(title.to_string())
                    .weight(TextWeight::Semibold)
                    .size(TextSize::Xs)
                    .color(theme.text_primary),
            )
            .child(render_empty_state(
                IconName::AudioWaveform,
                "No data",
                theme,
            ))
            .into_any_element();
    };

    let prepared = prepare_room_eq_chart_series(&series, settings, x_range, y_label);
    let Some((first, first_y, first_trend)) = prepared.first() else {
        return div().into_any_element();
    };
    let auto_y_range =
        room_eq_chart_y_range(prepared.iter().map(|(_, y, _)| y.as_slice()), y_label)
            .unwrap_or(y_range);
    let chart_theme = theme_to_chart_theme(theme);
    let (x_min, x_max) = interactive_state.filter(|s| s.is_zoomed()).map_or(
        x_range,
        gpui_px::interaction::InteractiveChartState::x_domain,
    );
    let (y_min, y_max) = interactive_state.filter(|s| s.is_zoomed()).map_or(
        if settings.y_axis_auto {
            auto_y_range
        } else {
            y_range
        },
        gpui_px::interaction::InteractiveChartState::y_domain,
    );

    let mut chart = line(&first.curve.freq, first_y)
        .x_scale(ScaleType::Log)
        .x_range(x_min, x_max)
        .y_range(y_min, y_max)
        .y_label(y_label)
        .label(&first.label)
        .legend_position(legend_position)
        .color(first.color)
        .stroke_width(first.stroke_width)
        .opacity(first.opacity)
        .theme(chart_theme)
        .size(chart_size.0, chart_size.1);

    if let Some(trend) = first_trend {
        chart = chart.add_series_with_x(
            &trend.freq,
            &trend.spl,
            Some(&trend.label),
            trend.color,
            1.0,
            0.45,
        );
    }

    for (series, y, trend) in prepared.iter().skip(1) {
        chart = chart.add_series_with_x(
            &series.curve.freq,
            y,
            Some(&series.label),
            series.color,
            series.stroke_width,
            series.opacity,
        );
        if let Some(trend) = trend {
            chart = chart.add_series_with_x(
                &trend.freq,
                &trend.spl,
                Some(&trend.label),
                trend.color,
                1.0,
                0.45,
            );
        }
    }

    let ref_curve = &first.curve;
    if y_label == "SPL (dB)"
        && let (Some(&x0), Some(&x1)) = (ref_curve.freq.first(), ref_curve.freq.last())
    {
        chart = chart.add_series_with_x(
            &[x0, x1],
            &[0.0, 0.0],
            Some("Target (0 dB)"),
            0x0099_9999,
            1.0,
            0.5,
        );
    } else if y_label == "EQ (dB)" {
        chart = chart.add_series_with_x(
            &[20.0, 20000.0],
            &[0.0, 0.0],
            Some("0 dB"),
            0x0099_9999,
            1.0,
            0.5,
        );
    }

    let interactive_state = interactive_state.cloned();
    let chart_title = title.to_owned();
    let chart_theme = theme.clone();
    let chart_element = chart_canvas(interactive_id, chart_size.1, move |width| {
        match chart.size(width, chart_size.1).build() {
            Ok(chart) => {
                if let Some(state) = interactive_state {
                    gpui_px::interaction::interactive(interactive_id, chart, state)
                        .build()
                        .into_any_element()
                } else {
                    chart.into_any_element()
                }
            }
            Err(e) => {
                log::warn!("RoomEQ report chart build failed for {chart_title}: {e:?}");
                render_empty_state(
                    IconName::AudioWaveform,
                    "Unable to render chart",
                    &chart_theme,
                )
            }
        }
    });

    VStack::new()
        .min_w(px(0.0)) // intentional: allow the grid cell to constrain the chart.
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(title.to_string())
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(controls, gpui_ui_kit::VStack::child)
        .child(chart_element)
        .into_any_element()
}

#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_room_eq_ir_chart(
    channel: &RoomEqReportChannel,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    chart_size: (f32, f32),
) -> gpui::AnyElement {
    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, line};

    let primary = channel.pre_ir.as_ref().or(channel.post_ir.as_ref());
    let Some(primary) = primary else {
        return div().into_any_element();
    };

    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for ir in [&channel.pre_ir, &channel.post_ir].into_iter().flatten() {
        for &amp in &ir.amplitude {
            y_min = y_min.min(amp);
            y_max = y_max.max(amp);
        }
    }
    if !y_min.is_finite() || !y_max.is_finite() || y_max <= y_min {
        y_min = -1.0;
        y_max = 1.0;
    }

    let (primary_label, primary_color) = if channel.pre_ir.is_some() {
        ("Before", 0x00ff_6464)
    } else {
        ("After", 0x0064_c864)
    };
    let mut chart = line(&primary.time_ms, &primary.amplitude)
        .x_scale(ScaleType::Linear)
        .x_range(
            *primary.time_ms.first().unwrap_or(&0.0),
            *primary.time_ms.last().unwrap_or(&1.0),
        )
        .y_range(y_min, y_max)
        .y_label("Amplitude")
        .label(primary_label)
        .legend_position(LegendPosition::Bottom)
        .color(primary_color)
        .stroke_width(1.5)
        .opacity(0.9)
        .theme(theme_to_chart_theme(theme))
        .size(chart_size.0, chart_size.1);

    if channel.pre_ir.is_some()
        && let Some(post_ir) = channel.post_ir.as_ref()
    {
        chart = chart.add_series_with_x(
            &post_ir.time_ms,
            &post_ir.amplitude,
            Some("After"),
            0x0064_c864,
            1.5,
            0.9,
        );
    }

    let chart_theme = theme.clone();
    let chart_element = chart_canvas("room-eq-channel-ir", chart_size.1, move |width| {
        chart.size(width, chart_size.1).build().map_or_else(
            |e| {
                log::warn!("RoomEQ IR chart build failed: {e:?}");
                render_empty_state(
                    IconName::AudioWaveform,
                    "Unable to render impulse response",
                    &chart_theme,
                )
            },
            gpui::IntoElement::into_any_element,
        )
    });

    VStack::new()
        .min_w(px(0.0)) // intentional: allow the grid cell to constrain the chart.
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.impulse_response)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .child(chart_element)
        .into_any_element()
}

/// Render a single channel configuration row.
///
/// `sample_rate_hz` drives the FIR-crossover latency readout. Pass the
/// optimizer's active sample rate so latency reflects the actual project
/// (`(taps - 1) / 2 / sample_rate_hz * 1000` ms).
#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
pub(crate) fn render_channel_config_row(
    idx: usize,
    config: &crate::app::types::RoomEqSpeakerConfig,
    text: RoomEqReportTranslations,
    workflow_text: crate::app::i18n::RoomEqWorkflowTranslations,
    theme: &crate::theme::Theme,
    view: &Entity<PlayerView>,
    d: Ds,
    sample_rate_hz: f64,
) -> impl IntoElement {
    use crate::app::types::SpeakerConfigType;

    use crate::app::types::CrossoverType;

    let channel_name = config.channel_name.clone();
    let is_multi = config.config_type == SpeakerConfigType::MultiDriver;
    let crossover_type = config.crossover_type;
    let fir_taps = config.linear_phase_fir_taps;
    let is_linear_phase = matches!(crossover_type, CrossoverType::LinearPhase);
    let crossover_count = config.driver_names.len().saturating_sub(1);
    let crossover_hints = config.crossover_freq_hints.clone();
    let crossover_label = text.crossover_label;

    div()
        .flex()
        .flex_wrap()
        .min_w_0()
        .gap(d.section)
        .items_center()
        .w_full()
        .p(d.pad_x)
        .bg(theme.surface)
        .rounded(d.r_lg)
        .border_1()
        .border_color(theme.border)
        // Channel name
        .child(
            div().w(rems(5.0)).child(
                Text::new(channel_name)
                    .weight(TextWeight::Bold)
                    .color(theme.text_primary),
            ),
        )
        // Speaker type toggle
        .child(
            div()
                .flex()
                .gap(d.gap)
                .items_center()
                .child(
                    Text::new(text.type_label)
                        .size(TextSize::Xs)
                        .color(theme.text_secondary),
                )
                .child(
                    Button::new(
                        SharedString::from(format!("single-{idx}")),
                        workflow_text.single,
                    )
                    .variant(if is_multi {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Primary
                    })
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .on_click({
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    if let Some(cfg) = state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .speaker_configs
                                        .get_mut(idx)
                                    {
                                        cfg.config_type = SpeakerConfigType::Single;
                                    }
                                });
                                cx.notify();
                            });
                        }
                    }),
                )
                .child(
                    Button::new(
                        SharedString::from(format!("multi-{idx}")),
                        workflow_text.multi_driver,
                    )
                    .variant(if is_multi {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .on_click({
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    if let Some(cfg) = state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .speaker_configs
                                        .get_mut(idx)
                                    {
                                        cfg.config_type = SpeakerConfigType::MultiDriver;
                                    }
                                });
                                cx.notify();
                            });
                        }
                    }),
                ),
        )
        // Crossover type selector (only shown for multi-driver)
        .when(is_multi, |el| {
            el.child(
                div()
                    .flex()
                    .flex_wrap()
                    .min_w_0()
                    .gap(d.gap)
                    .items_center()
                    .child(
                        Text::new(text.crossover_label)
                            .size(TextSize::Xs)
                            .color(theme.text_secondary),
                    )
                    .child(render_crossover_dropdown(idx, crossover_type, view, theme))
                    // Linear-phase FIR taps + latency readout only when
                    // the LinearPhase variant is currently selected. The
                    // slider cycles power-of-two values so the FIR length
                    // stays FFT-friendly and matches the plugin's defaults.
                    .when(is_linear_phase, |el| {
                        el.child(render_linear_phase_taps_controls(
                            idx,
                            fir_taps,
                            view,
                            theme,
                            sample_rate_hz,
                        ))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .min_w_0()
                    .gap(d.gap)
                    .items_center()
                    .children((0..crossover_count).map(|i| {
                        let hint = crossover_hints.get(i).copied().unwrap_or(
                            sotf_audio_player::ui_models::room_eq::RoomEqScreenModel::CROSSOVER_FREQ_DEFAULT_HZ,
                        );
                        let label = format!("{} {}", crossover_label, i + 1);
                        let view = view.clone();
                        let control = NumberInput::new(SharedString::from(format!(
                            "roomeq-xover-freq-{idx}-{i}"
                        )))
                        .scroll_requires_alt(true)
                        .value(hint)
                        .min(sotf_audio_player::ui_models::room_eq::RoomEqScreenModel::CROSSOVER_FREQ_MIN_HZ)
                        .max(sotf_audio_player::ui_models::room_eq::RoomEqScreenModel::CROSSOVER_FREQ_MAX_HZ)
                        .step(10.0)
                        .decimals(0)
                        .unit("Hz")
                        .label(label.clone())
                        .aria_label(label)
                        .size(NumberInputSize::Sm)
                        .width(110.0)
                        .on_change(move |value, _, cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, cx| {
                                    state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .set_crossover_freq_hint(idx, i, value);
                                    cx.notify();
                                });
                            });
                        });
                        #[cfg(feature = "dev-api")]
                        let control = {
                            use crate::app::dev_api::DevTrackExt;
                            control.dev_track(format!(
                                "roomeq.crossover_freq.{idx}.{i}"
                            ))
                        };
                        control
                    })),
            )
        })
}

/// Render the FIR-taps +/- buttons + latency readout for linear-phase
/// crossovers. Taps step through `[1024, 2048, 4096, 8192, 16384, 32768]`
/// with clamping at both ends, so dialing latency down from the default
/// doesn't wrap around through 32768. Latency is `(taps - 1) / 2` samples
/// at the project's active sample rate.
#[expect(
    clippy::cast_precision_loss,
    reason = "UI controls and graph coordinates use approximate floating-point parameter values"
)]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
)]
fn render_linear_phase_taps_controls(
    channel_idx: usize,
    fir_taps: usize,
    view: &Entity<PlayerView>,
    theme: &crate::theme::Theme,
    sample_rate_hz: f64,
) -> impl IntoElement {
    const TAP_CHOICES: &[usize] = &[1024, 2048, 4096, 8192, 16384, 32768];

    let display_taps = fir_taps.max(1);
    let latency_samples = display_taps.saturating_sub(1) / 2;
    let latency_ms = (latency_samples as f64) / sample_rate_hz.max(1.0) * 1000.0;
    let readout = format!("FIR {display_taps} • {latency_ms:.1} ms");

    let step_button = |label: &'static str, id: SharedString, delta: i32| {
        let view = view.clone();
        let theme = theme.clone();
        Button::new(id, label)
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Xs)
            .theme(theme.to_button_theme())
            .on_click(move |_, cx| {
                view.update(cx, |this, cx| {
                    this.state.update(cx, |state, _| {
                        if let Some(cfg) = state
                            .app
                            .measurement_state
                            .room_eq_state
                            .speaker_configs
                            .get_mut(channel_idx)
                        {
                            let current = cfg.linear_phase_fir_taps;
                            // Snap onto the preset table, then step. Clamps
                            // at both ends prevent wrap-around so dialing
                            // down from default doesn't suddenly jump to
                            // the longest FIR.
                            let current_idx = TAP_CHOICES
                                .iter()
                                .position(|&t| t >= current)
                                .unwrap_or(TAP_CHOICES.len() - 1);
                            let next_idx = (current_idx as i32 + delta)
                                .clamp(0, TAP_CHOICES.len() as i32 - 1)
                                as usize;
                            cfg.linear_phase_fir_taps = TAP_CHOICES[next_idx];
                        }
                    });
                    cx.notify();
                });
            })
            .build()
    };

    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(step_button(
            "-",
            SharedString::from(format!("fir-taps-dec-{channel_idx}")),
            -1,
        ))
        .child(
            div().min_w(px(120.0)).child(
                Text::new(readout)
                    .size(TextSize::Xs)
                    .color(theme.text_secondary),
            ),
        )
        .child(step_button(
            "+",
            SharedString::from(format!("fir-taps-inc-{channel_idx}")),
            1,
        ))
}

/// Render crossover type dropdown as a cycling button
fn render_crossover_dropdown(
    channel_idx: usize,
    current: crate::app::types::CrossoverType,
    view: &Entity<PlayerView>,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    use crate::app::types::CrossoverType;

    let crossover_types = CrossoverType::all();
    let current_label = current.as_str();

    Button::new(
        SharedString::from(format!("xover-{channel_idx}")),
        current_label,
    )
    .variant(ButtonVariant::Secondary)
    .size(ButtonSize::Xs)
    .theme(theme.to_button_theme())
    .on_click({
        let view = view.clone();
        let crossover_types = crossover_types.to_vec();
        move |_, cx| {
            view.update(cx, |this, cx| {
                this.state.update(cx, |state, _| {
                    if let Some(cfg) = state
                        .app
                        .measurement_state
                        .room_eq_state
                        .speaker_configs
                        .get_mut(channel_idx)
                    {
                        // Find current index and cycle to next
                        let current_idx = crossover_types
                            .iter()
                            .position(|&ct| ct == cfg.crossover_type)
                            .unwrap_or(0);
                        let next_idx = (current_idx + 1) % crossover_types.len();
                        cfg.crossover_type = crossover_types[next_idx];
                    }
                });
                cx.notify();
            });
        }
    })
}

/// Render a single channel result card with plots and filter details
/// If `interactive_state` is provided, the chart will support pan/zoom interactions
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
pub(crate) fn render_channel_result_card(
    d: Ds,
    result: crate::app::types::ChannelOptResult,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    smoothing_octaves: f64,
    y_axis_auto: bool,
    interactive_state: Option<&gpui_px::interaction::InteractiveChartState>,
    has_fir: bool,
) -> impl IntoElement {
    use crate::components::graphs::format_frequency;

    let channel_name = result.channel_name.clone();
    let score_improvement = result.pre_score - result.post_score;
    let corrected_response = result
        .normalized_response
        .as_ref()
        .or(result.corrected_response.as_ref());
    let has_response_pair = result.original_response.is_some() && corrected_response.is_some();
    let has_corrected_response = corrected_response.is_some();

    div()
        .flex()
        .flex_col()
        .gap(d.gap_md)
        .p(d.card)
        .w_full()
        .bg(theme.surface)
        .rounded(d.r_lg)
        .border_1()
        .border_color(theme.border)
        // Header with channel name and scores
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    Text::new(channel_name)
                        .weight(TextWeight::Bold)
                        .size(TextSize::Md)
                        .color(theme.text_primary),
                )
                .child(
                    div()
                        .flex()
                        .gap(d.section)
                        .child(
                            Text::new(format!("Before: {:.2}", result.pre_score))
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(
                            Text::new(format!("After: {:.2}", result.post_score))
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(
                            Text::new(format!("{score_improvement:+.2}"))
                                .weight(TextWeight::Bold)
                                .color(if score_improvement > 0.0 {
                                    theme.success
                                } else {
                                    theme.error
                                }),
                        ),
                ),
        )
        // Filter plot: each filter and the sum (if available).
        // Render if there are ANY filters to show (main IIR or broadband
        // pre-correction). Previously this gated on `eq_filters` only, so
        // broadband-only optimizations silently dropped the plot.
        .when(
            should_render_filter_plot(
                has_response_pair,
                !result.eq_filters.is_empty(),
                !result.broadband_filters.is_empty(),
            ),
            |div| {
                let (Some(original), Some(normalized)) = (
                    result.original_response.as_ref(),
                    result.normalized_response.as_ref(),
                ) else {
                    return div;
                };
                div.child(render_filter_plot(
                    original,
                    normalized,
                    &result.eq_filters,
                    &result.broadband_filters,
                    result.preamp_gain_db,
                    has_fir,
                    text,
                    theme,
                    smoothing_octaves,
                    y_axis_auto,
                    interactive_state,
                ))
            },
        )
        // Original vs corrected: a thin viewer over the precomputed JSON
        // curves. If a JSON channel only has final_curve, render that alone.
        .when(has_corrected_response, |div| {
            let Some(corrected) = result
                .normalized_response
                .as_ref()
                .or(result.corrected_response.as_ref())
            else {
                return div;
            };
            let empty_original: Vec<(f64, f64)> = Vec::new();
            let original = result
                .original_response
                .as_deref()
                .unwrap_or(empty_original.as_slice());
            div.child(render_response_comparison_graph(
                &result.channel_name,
                original,
                corrected,
                result.preamp_gain_db,
                text,
                theme,
                smoothing_octaves,
                interactive_state,
            ))
        })
        // Histogram (if trend data available)
        .when(
            (result.group_delay_before.is_some() || result.group_delay_after.is_some())
                && has_response_pair,
            |div| {
                let (Some(original), Some(normalized)) = (
                    result.original_response.as_ref(),
                    result.normalized_response.as_ref(),
                ) else {
                    return div;
                };
                div.child(render_tonal_histogram(
                    &result.channel_name,
                    original,
                    normalized,
                    result.preamp_gain_db,
                    text,
                    theme,
                    smoothing_octaves,
                ))
            },
        )
        // Phase response plot (if phase data available)
        .when(
            result.phase_response_before.is_some() || result.phase_response_after.is_some(),
            |div| {
                div.child(render_phase_graph(
                    result.phase_response_before.as_deref(),
                    result.phase_response_after.as_deref(),
                    text,
                    theme,
                ))
            },
        )
        // Group delay graph (if phase data available)
        .when(
            result.group_delay_before.is_some() || result.group_delay_after.is_some(),
            |div| {
                div.child(render_group_delay_graph(
                    result.group_delay_before.as_deref(),
                    result.group_delay_after.as_deref(),
                    text,
                    theme,
                ))
            },
        )
        // Impulse response plot (if IR data available)
        .when_some(result.impulse_response.as_ref(), |div, ir| {
            div.child(render_impulse_response_graph(ir, text, theme))
        })
        // EQ Filter details — main (IIR room correction) and broadband
        // pre-correction are shown as separate tables so users can tell them
        // apart. The `Applied to Rack` action creates one named plugin per
        // section, so the grouping here mirrors what lands in the rack.
        .when(!result.eq_filters.is_empty(), |el| {
            el.child(
                VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(
                        Text::new(text.room_eq_filters)
                            .weight(TextWeight::Semibold)
                            .size(TextSize::Xs)
                            .color(theme.text_primary),
                    )
                    .child(render_filter_table(d, &result.eq_filters, theme)),
            )
        })
        .when(!result.broadband_filters.is_empty(), |el| {
            el.child(
                VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(
                        Text::new(text.broadband_precorrection_filters)
                            .weight(TextWeight::Semibold)
                            .size(TextSize::Xs)
                            .color(theme.text_primary),
                    )
                    .child(render_filter_table(d, &result.broadband_filters, theme)),
            )
        })
        // Crossover info (if multi-driver)
        .when_some(result.crossover_freqs.as_ref(), |el, xover_freqs| {
            el.child(
                VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(
                        Text::new(text.crossover_frequencies)
                            .weight(TextWeight::Semibold)
                            .size(TextSize::Xs)
                            .color(theme.text_primary),
                    )
                    .child(
                        gpui::div()
                            .flex()
                            .gap(d.gap)
                            .children(xover_freqs.iter().map(|f| {
                                gpui::div()
                                    .px(d.pad_y)
                                    .py(d.pad_y_half)
                                    .bg(theme.background_secondary)
                                    .rounded(d.r_md)
                                    .child(
                                        Text::new(format_frequency(*f))
                                            .size(TextSize::Xs)
                                            .color(theme.text_primary),
                                    )
                            })),
                    ),
            )
        })
}

/// Render the frequency response comparison graph: Original vs Corrected with trendlines
/// If `interactive_state` is provided, the chart will support pan/zoom interactions
#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_response_comparison_graph(
    channel_name: &str,
    original: &[(f64, f64)],
    corrected: &[(f64, f64)],
    _preamp_gain_db: f64,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    smoothing_octaves: f64,
    interactive_state: Option<&gpui_px::interaction::InteractiveChartState>,
) -> impl IntoElement {
    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, line};

    const GRAPH_WIDTH: f32 = 800.0;
    const GRAPH_HEIGHT: f32 = 400.0;

    const BLUE: u32 = 0x001f_77b4;
    const ORANGE: u32 = 0x00ff_7f0e;
    const TARGET_GREY: u32 = 0x0099_9999;

    let original_frequencies: Vec<f64> = original.iter().map(|(f, _)| *f).collect();
    let corrected_frequencies: Vec<f64> = corrected.iter().map(|(f, _)| *f).collect();
    let original_values: Vec<f64> = original.iter().map(|(_, db)| *db).collect();
    let corrected_values: Vec<f64> = corrected.iter().map(|(_, db)| *db).collect();

    let sanitize = |v: &[f64]| -> Vec<f64> {
        v.iter()
            .map(|&x| if x.is_finite() { x } else { 0.0 })
            .collect()
    };

    let original_smooth = sanitize(&dsp::smooth_response_f64(
        &original_frequencies,
        &original_values,
        smoothing_octaves,
    ));
    let corrected_smooth = sanitize(&dsp::smooth_response_f64(
        &corrected_frequencies,
        &corrected_values,
        smoothing_octaves,
    ));

    if corrected_frequencies.is_empty() {
        return render_empty_state(IconName::AudioWaveform, "No data available", theme);
    }

    let (y_min_auto, y_max_auto) = {
        let mut min_val = f64::INFINITY;
        let mut max_val = f64::NEG_INFINITY;
        for &v in original_smooth.iter().chain(corrected_smooth.iter()) {
            min_val = min_val.min(v);
            max_val = max_val.max(v);
        }
        let max = if max_val.is_finite() {
            ((max_val / 5.0).ceil() * 5.0).max(5.0)
        } else {
            5.0
        };
        let min = if min_val.is_finite() {
            (min_val / 5.0).floor() * 5.0
        } else {
            -15.0
        };
        (min, max)
    };

    let chart_theme = theme_to_chart_theme(theme);
    let (x_min, x_max) = interactive_state.filter(|s| s.is_zoomed()).map_or(
        (20.0, 20000.0),
        gpui_px::interaction::InteractiveChartState::x_domain,
    );
    let (y_min_domain, y_max_domain) = interactive_state.filter(|s| s.is_zoomed()).map_or(
        (y_min_auto, y_max_auto),
        gpui_px::interaction::InteractiveChartState::y_domain,
    );

    let y_min_domain = if y_min_domain.is_finite() {
        y_min_domain
    } else {
        -15.0
    };
    let y_max_domain = if y_max_domain.is_finite() {
        y_max_domain
    } else {
        5.0
    };
    let y_max_domain = if y_max_domain <= y_min_domain {
        y_min_domain + 1.0
    } else {
        y_max_domain
    };

    let original_label = format!("{channel_name} Original");
    let corrected_label = format!("{channel_name} Corrected");

    let base_x = if original_frequencies.is_empty() {
        &corrected_frequencies
    } else {
        &original_frequencies
    };
    let base_y = if original_smooth.is_empty() {
        &corrected_smooth
    } else {
        &original_smooth
    };

    let mut chart_builder = line(base_x, base_y)
        .x_scale(ScaleType::Log)
        .x_range(x_min, x_max)
        .y_range(y_min_domain, y_max_domain)
        .y_label("SPL (dB)")
        .label(if original_smooth.is_empty() {
            corrected_label.clone()
        } else {
            original_label
        })
        .legend_position(LegendPosition::Right)
        .color(BLUE)
        .stroke_width(2.0)
        .opacity(1.0)
        .theme(chart_theme.clone())
        .size(GRAPH_WIDTH, GRAPH_HEIGHT);

    if !original_smooth.is_empty() {
        chart_builder = chart_builder.add_series_with_x(
            &corrected_frequencies,
            &corrected_smooth,
            Some(&corrected_label),
            ORANGE,
            2.0,
            1.0,
        );
    }

    if let (Some(&x0), Some(&x1)) = (base_x.first(), base_x.last()) {
        chart_builder = chart_builder.add_series_with_x(
            &[x0, x1],
            &[0.0, 0.0],
            Some("Target (0 dB)"),
            TARGET_GREY,
            1.0,
            0.5,
        );
    }

    let line_chart = chart_builder.build();

    let chart_element: Option<gpui::AnyElement> = line_chart.ok().map(|chart| {
        if let Some(state) = interactive_state {
            gpui_px::interaction::interactive("room-eq-response-chart", chart, state.clone())
                .build()
                .into_any_element()
        } else {
            chart.into_any_element()
        }
    });

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.original_vs_corrected)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(chart_element, gpui_ui_kit::VStack::child)
        .into_any_element()
}

/// Render the filter plot showing each individual filter and their combined response.
///
/// `has_fir` tells the plot whether the channel's DSP chain contains a
/// convolution/FIR block. We can't decompose FIR magnitude into parametric
/// bands, but at minimum the user deserves to know the chain includes an
/// FIR correction they won't see as individual lines.
#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_filter_plot(
    original: &[(f64, f64)],
    corrected: &[(f64, f64)],
    eq_filters: &[crate::app::types::EqFilterConfig],
    broadband_filters: &[crate::app::types::EqFilterConfig],
    preamp_gain_db: f64,
    has_fir: bool,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    _smoothing_octaves: f64,
    y_axis_auto: bool,
    interactive_state: Option<&gpui_px::interaction::InteractiveChartState>,
) -> impl IntoElement {
    const BB_COLOR: u32 = 0x008B_4513; // saddle brown — distinct from PK palette

    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, StrokeDashArray, line};
    use math_audio_iir_fir::{Biquad, BiquadFilterType};

    const GRAPH_WIDTH: f32 = 800.0;
    const GRAPH_HEIGHT: f32 = 400.0;
    const SAMPLE_RATE: f64 = sotf_plugins::DEFAULT_PREVIEW_SAMPLE_RATE;

    const BLUE: u32 = 0x001f_77b4;
    const GREEN: u32 = 0x002c_a02c;
    const PURPLE: u32 = 0x0094_67bd;
    const CYAN: u32 = 0x0017_becf;
    const MAGENTA: u32 = 0x00d6_2728;

    let frequencies: Vec<f64> = original.iter().map(|(f, _)| *f).collect();
    let original_values_raw: Vec<f64> = original.iter().map(|(_, db)| *db).collect();
    let corrected_values_raw: Vec<f64> = corrected.iter().map(|(_, db)| *db).collect();

    let offset = crate::app::types::RoomEqState::calculate_normalization_offset(
        &frequencies,
        &original_values_raw,
    );
    let _corrected_normalized: Vec<f64> =
        corrected_values_raw.iter().map(|&db| db - offset).collect();

    if frequencies.is_empty() || (eq_filters.is_empty() && broadband_filters.is_empty()) {
        return div()
            .child(render_empty_state(
                IconName::AudioWaveform,
                "No filter data available",
                theme,
            ))
            .into_any_element();
    }

    let chart_theme = theme_to_chart_theme(theme);

    let filter_colors = [
        BLUE,
        GREEN,
        PURPLE,
        CYAN,
        MAGENTA,
        0x008c_564b_u32,
        0x00e3_77c2_u32,
        0x007f_7f7f_u32,
        0x00bc_bd22_u32,
        0x001f_77b4_u32,
    ];

    let parse_type = |s: &str| -> BiquadFilterType {
        match s {
            "lowshelf" | "ls" | "Lowshelf" => BiquadFilterType::Lowshelf,
            "highshelf" | "hs" | "Highshelf" => BiquadFilterType::Highshelf,
            "lowpass" | "lp" | "Lowpass" => BiquadFilterType::Lowpass,
            "highpass" | "hp" | "Highpass" => BiquadFilterType::Highpass,
            _ => BiquadFilterType::Peak,
        }
    };

    let filter_response_at = |f: &crate::app::types::EqFilterConfig, freq: f64| -> f64 {
        let biquad = Biquad::new(
            parse_type(&f.filter_type),
            f.frequency,
            SAMPLE_RATE,
            f.q,
            f.gain_db,
        );
        biquad.log_result(freq)
    };

    let sanitize = |v: &[f64]| -> Vec<f64> {
        v.iter()
            .map(|&x| if x.is_finite() { x } else { 0.0 })
            .collect()
    };

    // Compute combined sum of main EQ + broadband, plus any flat preamp gain
    // applied by post-optimization stages (spectral-alignment, VoG). Without
    // including `preamp_gain_db` here, the Sum line drifts from the actual
    // correction visible in the "Original vs Corrected" plot whenever a
    // flat-gain plugin is present in the channel chain.
    let all_filters: Vec<&crate::app::types::EqFilterConfig> =
        eq_filters.iter().chain(broadband_filters.iter()).collect();
    let eq_response: Vec<f64> = sanitize(
        &frequencies
            .iter()
            .map(|&freq| {
                all_filters
                    .iter()
                    .map(|f| filter_response_at(f, freq))
                    .sum::<f64>()
                    + preamp_gain_db
            })
            .collect::<Vec<_>>(),
    );

    let mut chart_builder = line(&frequencies, &vec![0.0; frequencies.len()])
        .x_scale(ScaleType::Log)
        .x_range(20.0, 20000.0)
        .y_range(-12.0, 6.0)
        .y_label("EQ (dB)")
        .label(text.sum)
        .legend_position(LegendPosition::Right)
        .color(GREEN)
        .stroke_width(2.0)
        .opacity(1.0)
        .theme(chart_theme.clone())
        .size(GRAPH_WIDTH, GRAPH_HEIGHT);

    chart_builder = chart_builder.add_series(&eq_response, Some("Sum"), GREEN, 2.0, 1.0);

    // Main EQ filters (parametric IIR biquads from the room optimizer).
    for (i, filter) in eq_filters.iter().enumerate() {
        let resp = sanitize(
            &frequencies
                .iter()
                .map(|&f| filter_response_at(filter, f))
                .collect::<Vec<_>>(),
        );
        let color = filter_colors[i % filter_colors.len()];
        let label = format!(
            "IIR {} {} {:.0}Hz",
            i + 1,
            filter.filter_type,
            filter.frequency
        );
        chart_builder = chart_builder.add_series(&resp, Some(&label), color, 1.5, 0.7);
    }

    // Broadband pre-correction filters — same palette but drawn dashed so
    // the user can visually separate "room IIR correction" from "driver
    // tonal pre-tilt" without having to hunt the color legend.
    for (i, filter) in broadband_filters.iter().enumerate() {
        let resp = sanitize(
            &frequencies
                .iter()
                .map(|&f| filter_response_at(filter, f))
                .collect::<Vec<_>>(),
        );
        let label = format!(
            "Broadband {} {} {:.0}Hz",
            i + 1,
            filter.filter_type,
            filter.frequency
        );
        chart_builder = chart_builder
            .add_series(&resp, Some(&label), BB_COLOR, 1.5, 0.7)
            .series_dash_array(StrokeDashArray::Dashed);
    }

    let (x_min, x_max) = interactive_state.filter(|s| s.is_zoomed()).map_or(
        (20.0, 20000.0),
        gpui_px::interaction::InteractiveChartState::x_domain,
    );
    let (y_min, y_max) = if y_axis_auto {
        let mut min_val = f64::INFINITY;
        let mut max_val = f64::NEG_INFINITY;
        for &v in &eq_response {
            min_val = min_val.min(v);
            max_val = max_val.max(v);
        }
        for filter in eq_filters {
            let _ = filter;
        }
        let max = if max_val.is_finite() {
            ((max_val / 2.0).ceil() * 2.0).max(6.0)
        } else {
            6.0
        };
        let min = if min_val.is_finite() {
            (min_val / 2.0).floor() * 2.0
        } else {
            -12.0
        };
        (min, max)
    } else {
        (-12.0, 6.0)
    };

    let line_chart = chart_builder
        .x_range(x_min, x_max)
        .y_range(y_min, y_max)
        .build();

    let chart_element: Option<gpui::AnyElement> = line_chart.ok().map(|chart| {
        if let Some(state) = interactive_state {
            gpui_px::interaction::interactive("room-eq-filter-chart", chart, state.clone())
                .build()
                .into_any_element()
        } else {
            chart.into_any_element()
        }
    });

    let iir_count = eq_filters.len();
    let bb_count = broadband_filters.len();
    // Tell the user exactly what each line represents. This header line
    // doubles as a legend key so they can parse the chart without hunting
    // through the color-coded entries on the side.
    let mut subtitle_parts: Vec<String> = Vec::new();
    if iir_count > 0 {
        subtitle_parts.push(format!("{iir_count} IIR peak filters"));
    }
    if bb_count > 0 {
        subtitle_parts.push(format!("{bb_count} broadband pre-corrections (dashed)"));
    }
    if preamp_gain_db.abs() >= 0.05 {
        subtitle_parts.push(format!("preamp {preamp_gain_db:+.1} dB"));
    }
    if has_fir {
        subtitle_parts
            .push("FIR correction applied (magnitude included in Corrected curve)".to_string());
    }
    let subtitle = if subtitle_parts.is_empty() {
        None
    } else {
        Some(subtitle_parts.join(" + "))
    };

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.eq_filters)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(subtitle, |el, s| {
            el.child(Text::new(s).size(TextSize::Xs).color(theme.text_secondary))
        })
        .when_some(chart_element, gpui_ui_kit::VStack::child)
        .into_any_element()
}

/// Render the tonal balance histogram
#[expect(
    clippy::too_many_lines,
    reason = "Keep the declarative layout and its interaction handlers together"
)]
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
)]
fn render_tonal_histogram(
    channel_name: &str,
    original: &[(f64, f64)],
    corrected: &[(f64, f64)],
    preamp_gain_db: f64,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
    smoothing_octaves: f64,
) -> impl IntoElement {
    use gpui_px::{BarTheme, bar};

    const GRAPH_WIDTH: f32 = 800.0;
    const GRAPH_HEIGHT: f32 = 200.0;

    const BLUE: u32 = 0x001f_77b4;
    const ORANGE: u32 = 0x00ff_7f0e;

    let frequencies: Vec<f64> = original.iter().map(|(f, _)| *f).collect();
    let original_values_raw: Vec<f64> = original.iter().map(|(_, db)| *db).collect();
    // Strip the inter-channel level-match preamp from Corrected so the
    // histogram reflects EQ shape, not the per-channel gain shift.
    let corrected_values_raw: Vec<f64> = corrected
        .iter()
        .map(|(_, db)| *db - preamp_gain_db)
        .collect();

    let offset = crate::app::types::RoomEqState::calculate_normalization_offset(
        &frequencies,
        &original_values_raw,
    );
    let original_values: Vec<f64> = original_values_raw.iter().map(|&db| db - offset).collect();
    let corrected_values: Vec<f64> = corrected_values_raw.iter().map(|&db| db - offset).collect();

    let original_smooth =
        dsp::smooth_response_f64(&frequencies, &original_values, smoothing_octaves);
    let corrected_smooth =
        dsp::smooth_response_f64(&frequencies, &corrected_values, smoothing_octaves);

    let sanitize = |v: &[f64]| -> Vec<f64> {
        v.iter()
            .map(|&x| if x.is_finite() { x } else { 0.0 })
            .collect()
    };
    let original_smooth = sanitize(&original_smooth);
    let corrected_smooth = sanitize(&corrected_smooth);

    let is_sub_or_lfe = is_room_eq_sub_or_lfe_channel(channel_name);
    let orig_trend_domain = if is_sub_or_lfe {
        room_eq_passband_trend_fit_domain(&frequencies, &original_smooth)
    } else {
        room_eq_trend_fit_domain(channel_name, &frequencies)
    };
    let corr_trend_domain = if is_sub_or_lfe {
        room_eq_passband_trend_fit_domain(&frequencies, &corrected_smooth)
    } else {
        room_eq_trend_fit_domain(channel_name, &frequencies)
    };
    let orig_trend = orig_trend_domain
        .and_then(|domain| calculate_room_eq_log_trend(&frequencies, &original_smooth, domain));
    let corr_trend = corr_trend_domain
        .and_then(|domain| calculate_room_eq_log_trend(&frequencies, &corrected_smooth, domain));

    let hist_chart = if let (Some((slope_orig, int_orig)), Some((slope_corr, int_corr))) =
        (orig_trend, corr_trend)
    {
        let calculate_histogram = |freqs: &[f64],
                                   values: &[f64],
                                   domain: Option<(f64, f64)>,
                                   slope: f64,
                                   intercept: f64|
         -> Vec<f64> {
            let mut bins = vec![0.0; 9];

            for (i, &f) in freqs.iter().enumerate() {
                if let Some(domain) = domain
                    && f >= domain.0
                    && f <= domain.1
                    && let Some(&y) = values.get(i)
                {
                    let trend_y = slope * f.log10() + intercept;
                    let deviation = (y - trend_y).abs();

                    let bin_idx = (deviation / 0.5).floor() as usize;
                    if bin_idx < 8 {
                        bins[bin_idx] += 1.0;
                    } else {
                        bins[8] += 1.0;
                    }
                }
            }
            bins
        };

        let hist_orig = calculate_histogram(
            &frequencies,
            &original_smooth,
            orig_trend_domain,
            slope_orig,
            int_orig,
        );
        let hist_corr = calculate_histogram(
            &frequencies,
            &corrected_smooth,
            corr_trend_domain,
            slope_corr,
            int_corr,
        );

        let labels = vec![
            "0-0.5", "0.5-1", "1-1.5", "1.5-2", "2-2.5", "2.5-3", "3-3.5", "3.5-4", ">4",
        ];

        let bar_theme = BarTheme {
            axis_label_color: theme.text_secondary,
            axis_line_color: theme.border,
            plot_background: theme.surface,
            title_color: theme.text_primary,
            legend_text_color: theme.text_secondary,
        };

        bar(&labels, &hist_orig)
            .color(BLUE)
            .label(text.original)
            .theme(bar_theme)
            .size(GRAPH_WIDTH, GRAPH_HEIGHT)
            .bar_gap(4.0)
            .opacity(0.8)
            .legend_position(LegendPosition::Bottom)
            .add_series(&hist_corr, Some("Corrected"), ORANGE, 0.8)
            .build()
            .ok()
    } else {
        None
    };

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.tonal_balance)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(hist_chart, gpui_ui_kit::VStack::child)
        .into_any_element()
}

/// Render the phase response graph
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_phase_graph(
    phase_before: Option<&[(f64, f64)]>,
    phase_after: Option<&[(f64, f64)]>,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, line};

    const GRAPH_WIDTH: f32 = 800.0;
    const GRAPH_HEIGHT: f32 = 200.0;

    const BLUE: u32 = 0x001f_77b4;
    const ORANGE: u32 = 0x00ff_7f0e;

    let chart_theme = theme_to_chart_theme(theme);

    let Some(reference) = phase_before.or(phase_after) else {
        return div().into_any_element();
    };
    let frequencies: Vec<f64> = reference.iter().map(|(f, _)| *f).collect();

    let in_range = |f: f64| (20.0..=20000.0).contains(&f);

    let before_values: Option<Vec<f64>> = phase_before.map(|b| b.iter().map(|(_, p)| *p).collect());

    let after_values: Option<Vec<f64>> = phase_after.map(|after| {
        frequencies
            .iter()
            .map(|&f| {
                if let Some(pos) = after.windows(2).position(|w| w[0].0 <= f && f <= w[1].0) {
                    let (f0, p0) = after[pos];
                    let (f1, p1) = after[pos + 1];
                    let t = if (f1 - f0).abs() > 1e-12 {
                        (f - f0) / (f1 - f0)
                    } else {
                        0.0
                    };
                    p0 + t * (p1 - p0)
                } else {
                    after.last().map_or(0.0, |(_, p)| *p)
                }
            })
            .collect()
    });

    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for (i, &f) in frequencies.iter().enumerate() {
        if in_range(f) {
            for vals in [&before_values, &after_values].into_iter().flatten() {
                if let Some(&v) = vals.get(i)
                    && v.is_finite()
                {
                    y_min = y_min.min(v);
                    y_max = y_max.max(v);
                }
            }
        }
    }
    if !y_min.is_finite() || !y_max.is_finite() || y_min >= y_max {
        y_min = -std::f64::consts::PI;
        y_max = std::f64::consts::PI;
    }
    let margin = (y_max - y_min).max(1.0) * 0.1;
    y_min = (y_min - margin).floor();
    y_max = (y_max + margin).ceil();

    let (primary_values, primary_label, primary_color) = if let Some(ref bv) = before_values {
        (bv.as_slice(), "Before", BLUE)
    } else if let Some(ref av) = after_values {
        (av.as_slice(), "After", ORANGE)
    } else {
        return div().into_any_element();
    };

    let mut chart_builder = line(&frequencies, primary_values)
        .x_scale(ScaleType::Log)
        .x_range(20.0, 20000.0)
        .y_range(y_min, y_max)
        .y_label("Phase (rad)")
        .label(primary_label)
        .legend_position(LegendPosition::Bottom)
        .color(primary_color)
        .stroke_width(1.5)
        .opacity(0.7)
        .theme(chart_theme)
        .size(GRAPH_WIDTH, GRAPH_HEIGHT);

    if before_values.is_some()
        && let Some(ref av) = after_values
    {
        chart_builder = chart_builder.add_series(av, Some("After"), ORANGE, 1.5, 0.9);
    }

    let chart_element: Option<gpui::AnyElement> = chart_builder
        .build()
        .ok()
        .map(gpui::IntoElement::into_any_element);

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.phase_response)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(chart_element, gpui_ui_kit::VStack::child)
        .into_any_element()
}

/// Render the impulse response graph
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_impulse_response_graph(
    impulse_response: &[(f64, f64)],
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, line};

    const GRAPH_WIDTH: f32 = 800.0;
    const GRAPH_HEIGHT: f32 = 200.0;

    const BLUE: u32 = 0x001f_77b4;

    let chart_theme = theme_to_chart_theme(theme);

    let samples: Vec<f64> = impulse_response.iter().map(|(s, _)| *s).collect();
    let amplitudes: Vec<f64> = impulse_response.iter().map(|(_, a)| *a).collect();

    let sanitize: Vec<f64> = amplitudes
        .iter()
        .map(|&x| if x.is_finite() { x } else { 0.0 })
        .collect();

    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for &v in &sanitize {
        y_min = y_min.min(v);
        y_max = y_max.max(v);
    }
    if !y_min.is_finite() || !y_max.is_finite() || y_min >= y_max {
        y_min = -1.0;
        y_max = 1.0;
    }
    let margin = (y_max - y_min).max(1.0) * 0.1;
    y_min -= margin;
    y_max += margin;

    let chart_element: Option<gpui::AnyElement> = line(&samples, &sanitize)
        .x_scale(ScaleType::Linear)
        .x_range(
            samples.first().copied().unwrap_or(0.0),
            samples.last().copied().unwrap_or(1.0),
        )
        .y_range(y_min, y_max)
        .y_label("Amplitude")
        .label(text.ir)
        .legend_position(LegendPosition::Bottom)
        .color(BLUE)
        .stroke_width(1.5)
        .opacity(1.0)
        .theme(chart_theme)
        .size(GRAPH_WIDTH, GRAPH_HEIGHT)
        .build()
        .ok()
        .map(gpui::IntoElement::into_any_element);

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(text.impulse_response)
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(chart_element, gpui_ui_kit::VStack::child)
        .into_any_element()
}

/// Render the EQ filter table
fn render_filter_table(
    d: Ds,
    filters: &[crate::app::types::EqFilterConfig],
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    use crate::components::graphs::format_frequency;

    if filters.is_empty() {
        return div()
            .child(render_empty_state(
                IconName::AudioWaveform,
                "No filters",
                theme,
            ))
            .into_any_element();
    }

    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(d.gap)
        .children(filters.iter().enumerate().map(|(i, f)| {
            let gain_color = if f.gain_db > 0.5 {
                theme.success
            } else if f.gain_db < -0.5 {
                theme.error
            } else {
                theme.text_muted
            };

            div()
                .px(d.pad_x)
                .py(d.pad_y)
                .bg(theme.background_secondary)
                .rounded(d.r_md)
                .border_1()
                .border_color(theme.border)
                .flex()
                .flex_col()
                .gap(d.grid)
                .min_w(rems(5.0))
                // Filter number and type
                .child(
                    div()
                        .flex()
                        .gap(d.grid)
                        .items_center()
                        .child(
                            Text::new(format!("{}", i + 1))
                                .weight(TextWeight::Bold)
                                .size(TextSize::Xs)
                                .color(theme.text_primary),
                        )
                        .child(
                            Text::new(&f.filter_type)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        ),
                )
                // Frequency
                .child(
                    Text::new(format_frequency(f.frequency))
                        .weight(TextWeight::Semibold)
                        .size(TextSize::Xs)
                        .color(theme.text_primary),
                )
                // Gain and Q
                .child(
                    div()
                        .flex()
                        .gap(d.gap)
                        .child(
                            Text::new(format!("{:+.1}dB", f.gain_db))
                                .weight(TextWeight::Bold)
                                .size(TextSize::Xs)
                                .color(gain_color),
                        )
                        .child(Text::caption(format!("Q:{:.1}", f.q))),
                )
        }))
        .into_any_element()
}

/// Render group delay comparison graph (before vs after optimization)
#[expect(
    clippy::large_types_passed_by_value,
    reason = "Copy translation snapshots remain owned by returned elements and deferred callbacks"
)]
fn render_group_delay_graph(
    gd_before: Option<&[(f64, f64)]>,
    gd_after: Option<&[(f64, f64)]>,
    text: RoomEqReportTranslations,
    theme: &crate::theme::Theme,
) -> AnyElement {
    use crate::components::graphs::common::theme_to_chart_theme;
    use gpui_px::{ScaleType, line};

    const GRAPH_WIDTH: f32 = 800.0;
    const GRAPH_HEIGHT: f32 = 200.0;
    const BLUE: u32 = 0x001f_77b4;
    const ORANGE: u32 = 0x00ff_7f0e;

    let chart_theme = theme_to_chart_theme(theme);

    // Use the before curve for the x-axis, or after if before is missing
    let Some(reference) = gd_before.or(gd_after) else {
        return div().into_any_element();
    };
    let frequencies: Vec<f64> = reference.iter().map(|(f, _)| *f).collect();

    // Filter to 20Hz-20kHz and compute y range
    let in_range = |f: f64| (20.0..=20000.0).contains(&f);

    let before_values: Option<Vec<f64>> = gd_before.map(|b| b.iter().map(|(_, d)| *d).collect());

    let after_values: Option<Vec<f64>> = gd_after.map(|after| {
        // Interpolate after to match the reference frequency grid
        frequencies
            .iter()
            .map(|&f| {
                if let Some(pos) = after.windows(2).position(|w| w[0].0 <= f && f <= w[1].0) {
                    let (f0, d0) = after[pos];
                    let (f1, d1) = after[pos + 1];
                    let t = if (f1 - f0).abs() > 1e-12 {
                        (f - f0) / (f1 - f0)
                    } else {
                        0.0
                    };
                    d0 + t * (d1 - d0)
                } else {
                    after.last().map_or(0.0, |(_, d)| *d)
                }
            })
            .collect()
    });

    // Compute y range from whichever datasets are present
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for (i, &f) in frequencies.iter().enumerate() {
        if in_range(f) {
            for vals in [&before_values, &after_values].into_iter().flatten() {
                if let Some(&v) = vals.get(i)
                    && v.is_finite()
                {
                    y_min = y_min.min(v);
                    y_max = y_max.max(v);
                }
            }
        }
    }
    // Fallback if no valid data found in range
    if !y_min.is_finite() || !y_max.is_finite() || y_min >= y_max {
        y_min = -5.0;
        y_max = 50.0;
    }
    // Round to nice bounds with some padding
    let margin = (y_max - y_min).max(1.0) * 0.1;
    y_min = (y_min - margin).floor();
    y_max = (y_max + margin).ceil();

    // Build chart: use whichever series is available as primary.
    // Only show "Before" when the measurement actually had phase data —
    // don't draw a misleading flat line at 0ms.
    let (primary_values, primary_label, primary_color) = if let Some(ref bv) = before_values {
        (bv.as_slice(), "Before", BLUE)
    } else if let Some(ref av) = after_values {
        (av.as_slice(), "After (computed)", ORANGE)
    } else {
        // Should not happen due to .when() guard, but handle gracefully
        return div().into_any_element();
    };

    let mut chart_builder = line(&frequencies, primary_values)
        .x_scale(ScaleType::Log)
        .x_range(20.0, 20000.0)
        .y_range(y_min, y_max)
        .y_label("GD (ms)")
        .label(primary_label)
        .legend_position(LegendPosition::Bottom)
        .color(primary_color)
        .stroke_width(1.5)
        .opacity(0.7)
        .theme(chart_theme)
        .size(GRAPH_WIDTH, GRAPH_HEIGHT);

    // Add the secondary series only if it's different from the primary
    if before_values.is_some()
        && let Some(ref av) = after_values
    {
        chart_builder =
            chart_builder.add_series(av, Some("After (computed)"), ORANGE, 1.5, 0.9);
    }

    let chart_element: Option<gpui::AnyElement> = chart_builder
        .build()
        .ok()
        .map(gpui::IntoElement::into_any_element);

    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(
            Text::new(format!("{} (computed from response)", text.group_delay))
                .weight(TextWeight::Semibold)
                .size(TextSize::Xs)
                .color(theme.text_primary),
        )
        .when_some(chart_element, gpui_ui_kit::VStack::child)
        .into_any_element()
}
