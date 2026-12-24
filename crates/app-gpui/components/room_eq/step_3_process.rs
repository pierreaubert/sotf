//! Room EQ wizard — Step 3: Process (wizard mode selector).
//!
//! Presents two cards — Simple Wizard and Full Wizard — so the user
//! chooses their Configure experience before advancing. The choice is
//! stored in `RoomEqState.wizard_mode` and read by the Configure step
//! to decide which layout to render.

use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, HStack, Heading, StackAlign, StackSpacing, Text,
    TextSize, VStack,
};
use sotf_audio_player::room_eq_types::RoomEqWizardMode;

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
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(crate) fn render_room_eq_process(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let workflow_text =
            crate::app::i18n::RoomEqWorkflowTranslations::for_language(state.app.ui_state.language);
        let current_mode = state.app.measurement_state.room_eq_state.wizard_mode;

        let simple_selected = current_mode == RoomEqWizardMode::Simple;
        let full_selected = current_mode == RoomEqWizardMode::Full;

        VStack::new()
            .spacing(StackSpacing::Md)
            .child(Heading::h4(translations.roomeq_choose_workflow))
            .child(
                Text::new(workflow_text.choose_configuration)
                    .size(TextSize::Xs)
                    .color(theme.text_secondary),
            )
            .child(
                HStack::new()
                    .spacing(StackSpacing::Lg)
                    .align(StackAlign::Start)
                    .child(
                        Card::new()
                            .background(if simple_selected {
                                theme.surface_selected
                            } else {
                                theme.surface
                            })
                            .border(if simple_selected {
                                theme.accent
                            } else {
                                theme.border
                            })
                            .content(
                                VStack::new()
                                    .spacing(StackSpacing::Sm)
                                    .child(
                                        Text::section_header(translations.roomeq_simple_wizard)
                                            .color(if simple_selected {
                                                theme.accent
                                            } else {
                                                theme.text_primary
                                            }),
                                    )
                                    .child(
                                        Text::new(workflow_text.simple_mode_description)
                                            .size(TextSize::Xs)
                                            .color(theme.text_secondary),
                                    )
                                    .child(dev_track!(
                                        Button::new("select-simple", workflow_text.select)
                                            .variant(if simple_selected {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            })
                                            .size(ButtonSize::Sm)
                                            .theme(theme.to_button_theme())
                                            .on_click_event(cx.listener(|view, _, _, cx| {
                                                view.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .wizard_mode = RoomEqWizardMode::Simple;
                                                    if let Some(next) = state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .step
                                                        .next()
                                                    {
                                                        state
                                                            .app
                                                            .measurement_state
                                                            .room_eq_state
                                                            .step = next;
                                                    }
                                                });
                                                cx.notify();
                                            })),
                                        "roomeq.select_simple"
                                    )),
                            ),
                    )
                    .child(
                        Card::new()
                            .background(if full_selected {
                                theme.surface_selected
                            } else {
                                theme.surface
                            })
                            .border(if full_selected {
                                theme.accent
                            } else {
                                theme.border
                            })
                            .content(
                                VStack::new()
                                    .spacing(StackSpacing::Sm)
                                    .child(
                                        Text::section_header(translations.roomeq_full_wizard)
                                            .color(if full_selected {
                                                theme.accent
                                            } else {
                                                theme.text_primary
                                            }),
                                    )
                                    .child(
                                        Text::new(workflow_text.full_mode_description)
                                            .size(TextSize::Xs)
                                            .color(theme.text_secondary),
                                    )
                                    .child(dev_track!(
                                        Button::new("select-full", workflow_text.select)
                                            .variant(if full_selected {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            })
                                            .size(ButtonSize::Sm)
                                            .theme(theme.to_button_theme())
                                            .on_click_event(cx.listener(|view, _, _, cx| {
                                                view.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .wizard_mode = RoomEqWizardMode::Full;
                                                    if let Some(next) = state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .step
                                                        .next()
                                                    {
                                                        state
                                                            .app
                                                            .measurement_state
                                                            .room_eq_state
                                                            .step = next;
                                                    }
                                                });
                                                cx.notify();
                                            })),
                                        "roomeq.select_full"
                                    )),
                            ),
                    ),
            )
    }
}
