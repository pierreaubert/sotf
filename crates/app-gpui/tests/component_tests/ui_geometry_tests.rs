//! Runtime layout geometry and design-token contract tests for GPUI controls.
//!
//! Verifies that:
//! - `DesignSystem::control_heights` presets are monotonic, WCAG 2.5.8 compliant
//!   (`>= 24 px`), and exported in Style Dictionary tokens.
//! - `IconSize::for_icon_button` and `IconSize::for_button` maintain balanced
//!   icon-to-button fill ratios in `[0.45, 0.72]`.
//! - Mixed-control toolbars (`Button`, `IconButton`, `Select`, `Input`,
//!   `NumberInput`, `ButtonSet`) align on one uniform height at `1.0x` and
//!   `1.25x` font scale.
//! - Equal-width `dialog_actions_row` and `choice_row` containers keep sibling
//!   buttons equal width and equal height regardless of label length.
//! - Custom `DesignSystem::control_heights` parameters propagate live through
//!   `Ds::from_cx` and all `gpui-ui-kit` controls.
//! - `Button` rendered via `RenderOnce` with `.selected(true)` and
//!   `.focus_handle(...)` registers `AriaState::Pressed(true)` in
//!   `AccessibilityTree`.

use gpui::{
    Context, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, TestAppContext, VisualTestContext, Window, div, px, rems,
};
use gpui_design::{ControlHeights, DesignSystem, DesignSystemState};
use gpui_ui_kit::accessibility::{AccessibilityTree, AriaState};
use gpui_ui_kit::{
    Button, ButtonSet, ButtonSetOption, ButtonSetSize, ButtonSize, ButtonVariant, IconButton,
    IconButtonSize, IconButtonVariant, Input, InputSize, NumberInput, NumberInputSize, Select,
    SelectOption, SelectSize,
};
use sotf_audio_player_gpui::components::action_row::{
    choice_row, dialog_actions_row, equal_action_slot, equal_choice_slot, toolbar_row,
};
use sotf_audio_player_gpui::components::design::Ds;
use sotf_audio_player_gpui::components::icons::{Icon, IconName, IconSize};

const HEIGHT_TOLERANCE_PX: f32 = 1.0;
const WIDTH_TOLERANCE_PX: f32 = 1.0;

fn px_f32(value: gpui::Pixels) -> f32 {
    f32::from(value)
}

#[test]
fn design_system_control_heights_presets_are_monotonic_and_wcag_compliant() {
    let presets = [
        DesignSystem::neutral(),
        DesignSystem::macos(),
        DesignSystem::apple_hig(),
        DesignSystem::material3(),
        DesignSystem::fluent(),
        DesignSystem::adwaita(),
        DesignSystem::breeze(),
        DesignSystem::carbon(),
    ];

    for ds in presets {
        let language = ds.language;
        let h = ds.control_heights;
        assert!(
            h.xs >= 24.0,
            "{language:?} control_heights.xs ({}) must meet WCAG 2.5.8 >= 24px",
            h.xs
        );
        assert!(
            h.xs < h.sm && h.sm < h.md && h.md < h.lg && h.lg < h.xl,
            "{language:?} control_heights must be strictly increasing: {h:?}"
        );

        let exported: serde_json::Value = serde_json::from_str(&ds.to_tailwind_theme_json())
            .expect("tailwind theme JSON must parse");
        for (tier, expected) in [
            ("xs", h.xs),
            ("sm", h.sm),
            ("md", h.md),
            ("lg", h.lg),
            ("xl", h.xl),
        ] {
            let key = format!("control.height.{tier}");
            let value = exported[&key]
                .as_f64()
                .unwrap_or_else(|| panic!("{language:?} missing {key}"));
            assert!(
                (value - f64::from(expected)).abs() < 1e-4,
                "{language:?} {key} mismatch: {value} vs {expected}"
            );
        }
    }
}

#[test]
fn icon_pairing_ratios_stay_within_target_band() {
    let heights = ControlHeights::default();
    let pairs = [
        (IconButtonSize::Xs, heights.xs),
        (IconButtonSize::Sm, heights.sm),
        (IconButtonSize::Md, heights.md),
        (IconButtonSize::Lg, heights.lg),
        (IconButtonSize::Xl, heights.xl),
    ];

    let mut prev_icon_px = 0.0_f32;
    for (btn_size, btn_px) in pairs {
        let icon_size = IconSize::for_icon_button(btn_size);
        let icon_px = icon_size.to_rems().0 * 16.0;
        let ratio = icon_px / btn_px;
        assert!(
            (0.45..=0.72).contains(&ratio),
            "IconButtonSize::{btn_size:?} ({btn_px}px) paired with {icon_size:?} ({icon_px}px) \
             gives ratio {ratio:.3} outside [0.45, 0.72]"
        );
        assert!(
            icon_px >= prev_icon_px,
            "icon size must be monotonic across IconButtonSize tiers"
        );
        prev_icon_px = icon_px;
    }

    let button_pairs = [
        (ButtonSize::Xs, heights.xs),
        (ButtonSize::Sm, heights.sm),
        (ButtonSize::Md, heights.md),
        (ButtonSize::Lg, heights.lg),
    ];
    let mut prev_btn_icon = 0.0_f32;
    for (btn_size, btn_px) in button_pairs {
        let icon_px = IconSize::for_button(btn_size).to_rems().0 * 16.0;
        assert!(
            icon_px < btn_px,
            "ButtonSize::{btn_size:?} icon ({icon_px}px) must fit inside {btn_px}px button"
        );
        assert!(icon_px >= prev_btn_icon);
        prev_btn_icon = icon_px;
    }
}

struct GeometryHarnessView {
    rem_px: f32,
    selected_focus: FocusHandle,
}

impl GeometryHarnessView {
    fn tracked_box(selector: &'static str, child: impl IntoElement) -> impl IntoElement {
        div()
            .flex_none()
            .debug_selector(move || selector.to_owned())
            .child(child)
    }

    fn render_toolbar_row(d: &Ds) -> impl IntoElement {
        toolbar_row(d)
            .child(Self::tracked_box(
                "row-button-sm",
                Button::new("geom-btn-sm", "Save")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Primary),
            ))
            .child(Self::tracked_box(
                "row-icon-button-sm",
                IconButton::with_child(
                    "geom-ibtn-sm",
                    Icon::for_icon_button(IconName::RotateCw, IconButtonSize::Sm),
                )
                .size(IconButtonSize::Sm)
                .variant(IconButtonVariant::Ghost),
            ))
            .child(Self::tracked_box(
                "row-select-sm",
                Select::new("geom-select-sm")
                    .size(SelectSize::Sm)
                    .selected("a")
                    .options(vec![
                        SelectOption::new("a", "Alpha"),
                        SelectOption::new("b", "Beta"),
                    ]),
            ))
            .child(Self::tracked_box(
                "row-input-sm",
                div().w(rems(8.0)).child(
                    Input::new("geom-input-sm")
                        .size(InputSize::Sm)
                        .placeholder("Search"),
                ),
            ))
            .child(Self::tracked_box(
                "row-number-input-sm",
                NumberInput::new("geom-num-sm")
                    .size(NumberInputSize::Sm)
                    .value(12.0),
            ))
            .child(Self::tracked_box(
                "row-button-set-sm",
                ButtonSet::new("geom-bset-sm")
                    .size(ButtonSetSize::Sm)
                    .selected("one")
                    .options(vec![
                        ButtonSetOption::new("one", "One"),
                        ButtonSetOption::new("two", "Two"),
                    ]),
            ))
    }

    fn render_icon_tiers(d: &Ds) -> impl IntoElement {
        toolbar_row(d)
            .child(Self::tracked_box(
                "tier-xs",
                IconButton::with_child(
                    "geom-tier-xs",
                    Icon::for_icon_button(IconName::X, IconButtonSize::Xs),
                )
                .size(IconButtonSize::Xs),
            ))
            .child(Self::tracked_box(
                "tier-sm",
                IconButton::with_child(
                    "geom-tier-sm",
                    Icon::for_icon_button(IconName::X, IconButtonSize::Sm),
                )
                .size(IconButtonSize::Sm),
            ))
            .child(Self::tracked_box(
                "tier-md",
                IconButton::with_child(
                    "geom-tier-md",
                    Icon::for_icon_button(IconName::X, IconButtonSize::Md),
                )
                .size(IconButtonSize::Md),
            ))
            .child(Self::tracked_box(
                "tier-lg",
                IconButton::with_child(
                    "geom-tier-lg",
                    Icon::for_icon_button(IconName::X, IconButtonSize::Lg),
                )
                .size(IconButtonSize::Lg),
            ))
            .child(Self::tracked_box(
                "tier-xl",
                IconButton::with_child(
                    "geom-tier-xl",
                    Icon::for_icon_button(IconName::X, IconButtonSize::Xl),
                )
                .size(IconButtonSize::Xl),
            ))
    }

    fn render_dialog_actions(d: &Ds) -> impl IntoElement {
        div().w(rems(36.0)).child(
            dialog_actions_row(d)
                .child(equal_action_slot(
                    div()
                        .w_full()
                        .debug_selector(|| "dialog-slot-short".to_owned())
                        .child(
                            Button::new("geom-dlg-no", "No")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .full_width(true),
                        ),
                ))
                .child(equal_action_slot(
                    div()
                        .w_full()
                        .debug_selector(|| "dialog-slot-medium".to_owned())
                        .child(
                            Button::new("geom-dlg-add", "Add Music Folder")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Primary)
                                .full_width(true),
                        ),
                ))
                .child(equal_action_slot(
                    div()
                        .w_full()
                        .debug_selector(|| "dialog-slot-long".to_owned())
                        .child(
                            Button::new("geom-dlg-remote", "Connect Remote Server")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .full_width(true),
                        ),
                )),
        )
    }

    fn render_choice_bar(d: &Ds, selected_focus: FocusHandle) -> impl IntoElement {
        div().w(rems(36.0)).child(
            choice_row(d)
                .child(equal_choice_slot(
                    div()
                        .w_full()
                        .debug_selector(|| "choice-slot-1".to_owned())
                        .child(
                            Button::new("geom-selected-preset", "Dark")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Primary)
                                .selected(true)
                                .full_width(true)
                                .focus_handle(selected_focus),
                        ),
                ))
                .child(equal_choice_slot(
                    div()
                        .w_full()
                        .debug_selector(|| "choice-slot-2".to_owned())
                        .child(
                            Button::new("geom-choice-2", "Follow System")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .full_width(true),
                        ),
                ))
                .child(equal_choice_slot(
                    div()
                        .w_full()
                        .debug_selector(|| "choice-slot-3".to_owned())
                        .child(
                            Button::new("geom-choice-3", "Scheduled")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Secondary)
                                .full_width(true),
                        ),
                )),
        )
    }
}

impl Render for GeometryHarnessView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(self.rem_px));
        let d = Ds::from_cx(cx);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(d.section)
            .p(d.card)
            .child(Self::render_toolbar_row(&d))
            .child(Self::render_icon_tiers(&d))
            .child(Self::render_dialog_actions(&d))
            .child(Self::render_choice_bar(&d, self.selected_focus.clone()))
    }
}

fn assert_uniform_row_heights(
    cx: &mut VisualTestContext,
    selectors: &[&'static str],
    scale_label: &str,
) {
    let measured: Vec<(&'static str, f32)> = selectors
        .iter()
        .map(|selector| {
            let bounds = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{scale_label}: missing bounds for {selector}"));
            (*selector, px_f32(bounds.size.height))
        })
        .collect();

    let (first_name, first_h) = measured[0];
    for (name, h) in &measured[1..] {
        assert!(
            (h - first_h).abs() <= HEIGHT_TOLERANCE_PX,
            "{scale_label}: sibling height mismatch in toolbar: {first_name}={first_h:.2}px vs \
             {name}={h:.2}px (all: {measured:?})"
        );
    }
}

fn assert_equal_slot_geometry(
    cx: &mut VisualTestContext,
    selectors: &[&'static str],
    scale_label: &str,
) {
    let measured: Vec<(&'static str, f32, f32)> = selectors
        .iter()
        .map(|selector| {
            let bounds = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{scale_label}: missing bounds for {selector}"));
            (
                *selector,
                px_f32(bounds.size.width),
                px_f32(bounds.size.height),
            )
        })
        .collect();

    let (first_name, first_w, first_h) = measured[0];
    for (name, w, h) in &measured[1..] {
        assert!(
            (w - first_w).abs() <= WIDTH_TOLERANCE_PX,
            "{scale_label}: sibling width mismatch: {first_name}={first_w:.2}px vs \
             {name}={w:.2}px (all: {measured:?})"
        );
        assert!(
            (h - first_h).abs() <= HEIGHT_TOLERANCE_PX,
            "{scale_label}: sibling height mismatch: {first_name}={first_h:.2}px vs \
             {name}={h:.2}px (all: {measured:?})"
        );
    }
}

#[gpui::test]
fn toolbar_dialog_and_choice_geometry_holds_at_1x_and_125x(cx: &mut TestAppContext) {
    cx.update(|cx| {
        cx.set_global(DesignSystemState::with_system(DesignSystem::neutral()));
        cx.set_global(AccessibilityTree::new());
    });

    let toolbar_selectors = [
        "row-button-sm",
        "row-icon-button-sm",
        "row-select-sm",
        "row-input-sm",
        "row-number-input-sm",
        "row-button-set-sm",
    ];
    let dialog_selectors = [
        "dialog-slot-short",
        "dialog-slot-medium",
        "dialog-slot-long",
    ];
    let choice_selectors = ["choice-slot-1", "choice-slot-2", "choice-slot-3"];

    let mut heights_by_scale = Vec::new();
    for (scale_label, rem_px) in [("1.0x", 16.0_f32), ("1.25x", 20.0_f32)] {
        let window = cx.add_window(move |_, cx| GeometryHarnessView {
            rem_px,
            selected_focus: cx.focus_handle(),
        });
        let mut visual = VisualTestContext::from_window(window.into(), cx);
        visual.run_until_parked();

        assert_uniform_row_heights(&mut visual, &toolbar_selectors, scale_label);
        assert_equal_slot_geometry(&mut visual, &dialog_selectors, scale_label);
        assert_equal_slot_geometry(&mut visual, &choice_selectors, scale_label);

        let tiers = ["tier-xs", "tier-sm", "tier-md", "tier-lg", "tier-xl"];
        let mut prev_h = 0.0_f32;
        for tier in tiers {
            let bounds = visual
                .debug_bounds(tier)
                .unwrap_or_else(|| panic!("{scale_label}: missing bounds for {tier}"));
            let w = px_f32(bounds.size.width);
            let h = px_f32(bounds.size.height);
            assert!(
                w >= 24.0 && h >= 24.0,
                "{scale_label}: {tier} ({w:.1}x{h:.1}px) violates WCAG 2.5.8 24px minimum"
            );
            assert!(
                h > prev_h + 1.0,
                "{scale_label}: {tier} height ({h:.1}px) must exceed previous tier ({prev_h:.1}px)"
            );
            prev_h = h;
        }

        let btn_h = px_f32(
            visual
                .debug_bounds("row-button-sm")
                .expect("row-button-sm bounds")
                .size
                .height,
        );
        heights_by_scale.push(btn_h);

        // Verify RenderOnce Button accessibility registration with Pressed state.
        let pressed_registered = visual.update(|_window, cx| {
            let tree = cx.global::<AccessibilityTree>();
            tree.get(&ElementId::from("geom-selected-preset"))
                .is_some_and(|node| node.props.states.contains(&AriaState::Pressed(true)))
        });
        assert!(
            pressed_registered,
            "{scale_label}: selected RenderOnce Button must register AriaState::Pressed(true)"
        );
    }

    let ratio = heights_by_scale[1] / heights_by_scale[0];
    assert!(
        (1.20..=1.30).contains(&ratio),
        "control heights must scale with font zoom: 1.0x={:.2}px, 1.25x={:.2}px (ratio={ratio:.3})",
        heights_by_scale[0],
        heights_by_scale[1]
    );
}

#[gpui::test]
fn custom_control_heights_parameter_drives_all_controls(cx: &mut TestAppContext) {
    let mut custom = DesignSystem::neutral();
    custom.control_heights.sm = 32.0;
    custom.control_heights.md = 38.0;

    cx.update(|cx| {
        cx.set_global(DesignSystemState::with_system(custom.clone()));
        cx.set_global(AccessibilityTree::new());
        let d = Ds::from_cx(cx);
        assert_eq!(d.control_sm, rems(32.0 / 16.0));
        assert_eq!(d.control_md, rems(38.0 / 16.0));
    });

    let window = cx.add_window(|_, cx| GeometryHarnessView {
        rem_px: 16.0,
        selected_focus: cx.focus_handle(),
    });
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();

    for selector in [
        "row-button-sm",
        "row-icon-button-sm",
        "row-select-sm",
        "row-input-sm",
        "row-number-input-sm",
        "row-button-set-sm",
    ] {
        let h = px_f32(
            visual
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("missing bounds for {selector}"))
                .size
                .height,
        );
        assert!(
            (h - 32.0).abs() <= HEIGHT_TOLERANCE_PX,
            "custom control_heights.sm=32.0 must drive {selector}: got {h:.2}px"
        );
    }

    let md_h = px_f32(
        visual
            .debug_bounds("tier-md")
            .expect("missing bounds for tier-md")
            .size
            .height,
    );
    assert!(
        (md_h - 38.0).abs() <= HEIGHT_TOLERANCE_PX,
        "custom control_heights.md=38.0 must drive IconButtonSize::Md: got {md_h:.2}px"
    );
}
