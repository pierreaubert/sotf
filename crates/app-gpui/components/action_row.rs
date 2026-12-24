//! Shared layout helpers for consistent horizontal button and control rows.
//!
//! Three row conventions keep sibling controls aligned across all screens:
//! - [`toolbar_row`]: wrapping row with natural content widths and vertical centering.
//! - [`dialog_actions_row`] + [`equal_action_slot`]: right-aligned confirmation bar
//!   with equal-width slots so sibling dialog actions match in both width and height.
//! - [`choice_row`] + [`equal_choice_slot`]: wrapping row of mutually exclusive
//!   choice buttons where options share equal widths.

use crate::components::design::Ds;
use gpui::prelude::*;
use gpui::{Div, div, rems};

/// Wrapping horizontal toolbar/action row with vertical centering and standard control gap.
#[must_use]
pub fn toolbar_row(d: &Ds) -> Div {
    div().flex().flex_wrap().items_center().gap(d.gap)
}

/// Right-aligned horizontal row for modal/dialog footer actions.
#[must_use]
pub fn dialog_actions_row(d: &Ds) -> Div {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(d.gap)
}

/// Equal-width slot for a dialog action button (pair with [`Button::full_width(true)`]).
#[must_use]
pub fn equal_action_slot(child: impl IntoElement) -> Div {
    div().flex_1().min_w(rems(6.5)).child(child)
}

/// Wrapping horizontal row for mutually exclusive option buttons.
#[must_use]
pub fn choice_row(d: &Ds) -> Div {
    div().flex().flex_wrap().items_center().gap(d.gap)
}

/// Equal-width slot for a choice button (pair with [`Button::full_width(true)`]).
#[must_use]
pub fn equal_choice_slot(child: impl IntoElement) -> Div {
    div().flex_1().min_w(rems(6.0)).child(child)
}
