#[cfg(feature = "dev-api")]
use crate::app::dev_api::DevTrackExt;
use crate::app::federation::test_federation_connection;
use crate::app::i18n::FederationTranslations;
use crate::components::design::Ds;
use crate::ui::PlayerView;
#[cfg(feature = "tidal")]
use gpui::MouseButton;

use gpui::prelude::*;
use gpui::{ClickEvent, FontWeight, SharedString, WeakEntity, div, relative, rems};
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Divider, HStack, Input, InputSize, StackSpacing, TabVariant,
    Tabs, Text, TextSize, VStack,
};
use sotf_audio_player::federation_config::ConnectionStatus;

macro_rules! dev_track {
    ($element:expr, $selector:expr) => {{
        #[cfg(feature = "dev-api")]
        {
            $element.dev_track($selector)
        }
        #[cfg(not(feature = "dev-api"))]
        {
            $element
        }
    }};
}

impl PlayerView {
    /// Render federation sources settings content
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(crate) fn render_federation_settings_content(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let text = FederationTranslations::for_language(state.app.ui_state.language);
        let sources = state.app.federation.sources.clone();
        let source_tabs = [
            (
                "remote_sotf",
                crate::app::i18n::ServerSettingsTranslations::for_language(
                    state.app.ui_state.language,
                )
                .remote_players,
            ),
            ("tidal", "Tidal"),
            ("spotify", "Spotify"),
            ("subsonic", "Subsonic"),
            ("mpd", "MPD"),
            ("dlna", "DLNA"),
            ("icy_radio", "Radio"),
        ];
        let selected_source = state.app.federation.streaming_source_tab.clone();
        let selected_index = source_tabs
            .iter()
            .position(|(key, _)| *key == selected_source)
            .unwrap_or(0);
        let (source_type, source_label) = source_tabs[selected_index];
        let source_state = self.state.downgrade();
        let service_login_error = state.app.federation.service_login_error.clone();

        let mut content = div()
            .flex()
            .flex_col()
            .gap(d.section_lg)
            .child(
                div()
                    .text_size(d.text_sm)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(text.streaming),
            )
            .child(
                div()
                    .text_size(d.text_xs)
                    .text_color(theme.text_secondary)
                    .child(text.description),
            )
            .when_some(service_login_error, |content, error| {
                content.child(dev_track!(
                    div()
                        .p(d.pad_x)
                        .rounded(d.r_md)
                        .border_1()
                        .border_color(theme.error)
                        .text_size(d.text_xs)
                        .text_color(theme.error)
                        .child(error),
                    "settings.federation.login-error"
                ))
            })
            .child(
                div()
                    .id("streaming-source-tabs-scroll")
                    .w_full()
                    .min_w_0()
                    .overflow_x_scroll()
                    .child(
                        Tabs::new("streaming-source-tabs")
                            .tabs(
                                source_tabs
                                    .iter()
                                    .map(|(key, label)| {
                                        super::super::navigation::preferences_tab(
                                            format!("streaming-source-{key}"),
                                            *label,
                                            format!("settings.federation.tab.{key}"),
                                        )
                                        .disabled(
                                            (*key == "tidal" && !cfg!(feature = "tidal"))
                                                || (*key == "spotify"
                                                    && !cfg!(feature = "spotify")),
                                        )
                                    })
                                    .collect(),
                            )
                            .selected_index(selected_index)
                            .variant(TabVariant::Underline)
                            .theme(gpui_ui_kit::TabsTheme {
                                text_selected: theme.accent,
                                icon_selected: Some(theme.accent),
                                ..theme.to_tabs_theme()
                            })
                            .aria_label(text.streaming_sources)
                            .on_change(move |index, _, cx| {
                                if let Some((key, _)) = source_tabs.get(index)
                                    && let Some(state) = source_state.upgrade()
                                {
                                    state.update(cx, |state, cx| {
                                        (*key).clone_into(
                                            &mut state.app.federation.streaming_source_tab,
                                        );
                                        state.app.settings.navigation.clear_setting_target();
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );

        if source_type == "remote_sotf" {
            for (source_idx, source) in sources
                .iter()
                .enumerate()
                .filter(|(_, source)| source.connection.source_type_key() == "peer")
            {
                content = content.child(self.render_source_card(
                    source_idx,
                    source,
                    &theme,
                    &translations,
                    cx,
                ));
            }
            return content.child(self.render_remote_sotf_section(&theme, &d, cx));
        }

        content = content.child(self.add_source_button(source_type, source_label, &theme, cx));
        let selected_sources: Vec<_> = sources
            .iter()
            .enumerate()
            .filter(|(_, source)| source.connection.source_type_key() == source_type)
            .collect();

        if selected_sources.is_empty() {
            content = content.child(
                div()
                    .p(d.card)
                    .bg(theme.background_secondary)
                    .rounded(d.r_md)
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        Text::new(text.no_remote_sources)
                            .size(TextSize::Sm)
                            .color(theme.text_muted),
                    ),
            );
        } else {
            for (source_idx, source) in selected_sources {
                content = content.child(self.render_source_card(
                    source_idx,
                    source,
                    &theme,
                    &translations,
                    cx,
                ));
            }
        }

        content
    }

    pub(super) fn add_source_button(
        &self,
        type_name: &'static str,
        label: &'static str,
        theme: &crate::app::theme::Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let button = Button::new(
            SharedString::from(format!("add-{type_name}-btn")),
            format!("+ {label}"),
        )
        .variant(ButtonVariant::Secondary)
        .size(ButtonSize::Xs)
        .theme(theme.to_button_theme());
        let button = if type_name == "subsonic" {
            self.preference_action(
                crate::app::types::PreferencesSetting::RemoteSources,
                button,
                false,
                move |view, _window, cx| {
                    view.state.update(cx, |state, _cx| {
                        state.app.add_federation_source(type_name);
                    });
                    cx.notify();
                },
                cx,
            )
        } else {
            button
                .on_click_event(cx.listener(move |view, _: &ClickEvent, _window, cx| {
                    view.state.update(cx, |state, _cx| {
                        state.app.add_federation_source(type_name);
                    });
                    cx.notify();
                }))
                .into_any_element()
        };
        dev_track!(button, format!("settings.federation.add.{type_name}"))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(super) fn render_source_card(
        &self,
        source_idx: usize,
        source: &sotf_audio_player::federation_config::FederationSourceEntry,
        theme: &crate::app::theme::Theme,
        translations: &crate::app::i18n::Translations,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let text = FederationTranslations::for_language(self.state.read(cx).app.ui_state.language);
        let type_name = source.connection.type_name();
        let is_enabled = source.is_enabled;
        let display_name = source.display_name.clone();
        let field_names = source.connection.field_names();
        let field_values: Vec<String> = (0..field_names.len())
            .map(|i| source.connection.field_value(i))
            .collect();
        let field_is_secret: Vec<bool> = (0..field_names.len())
            .map(|i| source.connection.is_secret_field(i))
            .collect();
        let field_has_secret: Vec<bool> = (0..field_names.len())
            .map(|i| source.connection.has_secret_value(i))
            .collect();

        let status = self
            .state
            .read(cx)
            .app
            .get_federation_source_status(&source.source_id)
            .cloned();
        let status_label = status
            .as_ref()
            .map_or_else(|| "untested".to_string(), |s| s.label().to_string());
        let status_color = match &status {
            Some(ConnectionStatus::Connected { .. }) => theme.success,
            Some(ConnectionStatus::Error(_)) => theme.error,
            Some(ConnectionStatus::Testing) => theme.warning,
            Some(ConnectionStatus::Diagnostic(d)) => {
                if d.is_success() {
                    theme.success
                } else {
                    theme.error
                }
            }
            _ => theme.text_muted,
        };
        let diagnostic = match &status {
            Some(ConnectionStatus::Diagnostic(d)) => Some(d.clone()),
            _ => None,
        };

        dev_track!(
            div()
            .flex()
            .flex_col()
            .gap(d.gap)
            .p(d.card)
            .bg(theme.background_secondary)
            .rounded(d.r_md)
            .border_1()
            .border_color(if is_enabled {
                theme.accent
            } else {
                theme.border
            })
            // Header row: name, type badge, enable/disable toggle, remove button
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(d.gap_md)
                    // Editable display name
                    .child(
                        Input::new(SharedString::from(format!("source-name-{source_idx}")))
                            .value(SharedString::from(display_name))
                            .size(InputSize::Sm)
                            .on_change({
                                let state_entity = self.state.clone();
                                move |value: &str, _window, cx| {
                                    let name = value.to_string();
                                    state_entity.update(cx, |state, _cx| {
                                        state.app.update_federation_source_name(source_idx, &name);
                                    });
                                }
                            }),
                    )
                    // Type badge
                    .child(
                        div()
                            .px(d.pad_y)
                            .py(d.half_grid)
                            .bg(theme.background)
                            .rounded(d.r_sm)
                            .text_size(d.text_xs)
                            .text_color(theme.text_secondary)
                            .child(type_name),
                    )
                    .child(div().flex_1())
                    // Enable/Disable toggle
                    .child(
                        Button::new(
                            SharedString::from(format!("toggle-source-{source_idx}")),
                            if is_enabled {
                                translations.settings_on
                            } else {
                                translations.settings_off
                            },
                        )
                        .variant(if is_enabled {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ButtonSize::Xs)
                        .theme(theme.to_button_theme())
                        .on_click_event(cx.listener(
                            move |view, _: &ClickEvent, _window, cx| {
                                view.state.update(cx, |state, _cx| {
                                    state.app.toggle_federation_source(source_idx);
                                });
                                cx.notify();
                            },
                        )),
                    )
                    // Remove button
                    .child(
                        Button::new(
                            SharedString::from(format!("remove-source-{source_idx}")),
                            translations.settings_remove,
                        )
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .theme(theme.to_button_theme())
                        .on_click_event(
                            cx.listener(move |view, _: &ClickEvent, _window, cx| {
                                view.state.update(cx, |state, _cx| {
                                    state.app.remove_federation_source(source_idx);
                                });
                                cx.notify();
                            }),
                        ),
                    )
                    // Test button
                    .child(
                        Button::new(
                            SharedString::from(format!("test-source-{source_idx}")),
                            text.test,
                        )
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Xs)
                        .theme(theme.to_button_theme())
                        .on_click_event(cx.listener(move |view, _: &ClickEvent, _window, cx| {
                            let source_idx = source_idx;
                            let state_entity = view.state.clone();

                            let test_result = state_entity.update(cx, |state, _cx| {
                                state.app.start_federation_source_test(source_idx)
                            });

                            if let Some((source_id, source)) = test_result {
                                cx.spawn(async move |_: WeakEntity<PlayerView>, cx| {
                                    let status = test_federation_connection(&source);
                                    state_entity.update(cx, |state, cx| {
                                        state.app.set_federation_source_status(&source_id, status);
                                        cx.notify();
                                    });
                                }).detach();
                            }
                            cx.notify();
                        })),
                    )
                    // Scan button
                    .child(
                        Button::new(
                            SharedString::from(format!("scan-source-{source_idx}")),
                            text.scan,
                        )
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Xs)
                        .theme(theme.to_button_theme())
                        .on_click_event(cx.listener(move |view, _: &ClickEvent, _window, cx| {
                            view.state.update(cx, |state, _cx| {
                                state.app.scan_federation_source(source_idx);
                            });
                            cx.notify();
                        })),
                    ),
            )
            .child(Divider::new().color(theme.border))
            // Status row
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(d.gap)
                    .child(
                        div()
                            .text_size(d.text_xs)
                            .text_color(theme.text_secondary)
                                .child(text.status),
                    )
                    .child(
                        div()
                            .text_size(d.text_xs)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(status_color)
                            .child(status_label),
                    ),
            )
            // Account actions are primary source controls; keep them above
            // provider credentials so Login/Cancel/Logout stay reachable.
            .when_some(
                self.render_service_login_section(source_idx, source, theme, cx),
                gpui::ParentElement::child,
            )
            // Diagnostic steps (shown after a test with diagnostic results)
            .when_some(diagnostic, {
                let theme = theme.clone();
                move |card, diag| {
                    let mut steps_col = div()
                        .flex()
                        .flex_col()
                        .gap(d.grid)
                        .p(d.pad_y)
                        .bg(theme.background)
                        .rounded(d.r_sm)
                        .child(
                            div()
                                .text_size(d.text_xs)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_secondary)
                                .child(format!("Connection diagnostic: {}:{}", diag.host, diag.port)),
                        );

                    for (label, result) in diag.steps() {
                        use sotf_audio_player::federation_config::StepResult;
                        let (icon, color) = match result {
                            StepResult::Ok(_) => ("OK ", theme.success),
                            StepResult::Fail(_) => ("FAIL", theme.error),
                            StepResult::Skipped(_) => ("SKIP", theme.text_muted),
                        };
                        steps_col = steps_col.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(d.gap)
                                .child(
                                    div()
                                        .text_size(d.text_xs)
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(color)
                                        .w(rems(2.25))
                                        .child(icon),
                                )
                                .child(
                                    div()
                                        .text_size(d.text_xs)
                                        .text_color(theme.text_secondary)
                                        .w(rems(6.25))
                                        .child(label),
                                )
                                .child(
                                    div()
                                        .text_size(d.text_xs)
                                        .text_color(color)
                                        .child(result.message().to_string()),
                                ),
                        );
                    }

                    card.child(steps_col)
                }
            })
            // Editable fields
            .child(
                VStack::new()
                    .spacing(StackSpacing::Sm)
                    .children(
                        field_names
                            .iter()
                            .enumerate()
                            .map(|(field_idx, &field_name)| {
                                let value = field_values[field_idx].clone();
                                let state_entity = self.state.clone();
                                let is_secret = field_is_secret[field_idx];
                                let has_secret = field_has_secret[field_idx];

                                if field_name == "Auth Mode" {
                                    // Render radio buttons for auth mode
                                    let auth_options = ["None", "Password", "SSL"];
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(d.gap)
                                        .child(
                                            div()
                                                .w(rems(7.5))
                                                .text_size(d.text_xs)
                                                .text_color(theme.text_secondary)
                                                .child(field_name),
                                        )
                                        .child(
                                            HStack::new()
                                                .spacing(StackSpacing::Xs)
                                                .children(auth_options.iter().map(|option| {
                                                    let is_selected = value == *option;
                                                    Button::new(
                                                        SharedString::from(format!("auth-{source_idx}-{option}")),
                                                        *option,
                                                    )
                                                    .variant(if is_selected {
                                                        ButtonVariant::Primary
                                                    } else {
                                                        ButtonVariant::Secondary
                                                    })
                                                    .size(ButtonSize::Xs)
                                                    .theme(theme.to_button_theme())
                                                    .on_click_event(cx.listener({
                                                        let option = (*option).to_string();
                                                        let state_entity = state_entity.clone();
                                                        move |_, _: &ClickEvent, _window, cx| {
                                                            state_entity.update(cx, |state, _cx| {
                                                                state.app.update_federation_source_field(
                                                                    source_idx, field_idx, &option,
                                                                );
                                                            });
                                                        }
                                                    }))
                                                    .into_any_element()
                                                }))
                                                .into_any_element(),
                                        )
                                        .into_any_element()
                                } else {
                                    // Regular input field
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(d.gap)
                                        .child(
                                            div()
                                                .w(rems(7.5))
                                                .text_size(d.text_xs)
                                                .text_color(theme.text_secondary)
                                                .child(field_name),
                                        )
                                        .child(
                                            div().flex_1().child(
                                                Input::new(SharedString::from(format!(
                                                    "source-{source_idx}-field-{field_idx}"
                                                )))
                                                    .value(SharedString::from(if is_secret {
                                                        String::new()
                                                    } else {
                                                        value
                                                    }))
                                                    .password(is_secret)
                                                    .aria_label(field_name)
                                                    .placeholder(SharedString::from(
                                                        if is_secret && has_secret {
                                                            "•••••••• (leave blank to keep)"
                                                                .to_string()
                                                        } else {
                                                            format!("Enter {field_name}")
                                                        },
                                                    ))
                                                    .size(InputSize::Sm)
                                                    .on_change(move |val: &str, _window, cx| {
                                                        if is_secret && val.is_empty() {
                                                            return;
                                                        }
                                                        let v = val.to_string();
                                                        state_entity.update(cx, |state, _cx| {
                                                            state.app.update_federation_source_field(
                                                                source_idx, field_idx, &v,
                                                            );
                                                        });
                                                    }),
                                            ),
                                        )
                                        .into_any_element()
                                }
                            })
                            .collect::<Vec<_>>(),
                    )
                    .build(),
            ),
            format!("settings.federation.source.{source_idx}")
        )
    }

    /// Login/logout controls and in-flight login progress for streaming
    /// service sources (Tidal device code, Spotify OAuth). Returns `None` for
    /// every other source type and when no streaming feature is compiled in.
    #[cfg_attr(
        not(any(feature = "tidal", feature = "spotify")),
        expect(
            clippy::unused_self,
            reason = "self is used by tidal and spotify login builders when those features are enabled"
        )
    )]
    fn render_service_login_section(
        &self,
        source_idx: usize,
        source: &sotf_audio_player::federation_config::FederationSourceEntry,
        theme: &crate::app::theme::Theme,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        #[cfg(feature = "tidal")]
        if let sotf_audio_player::federation_config::SourceConnectionConfig::Tidal {
            access_token,
            ..
        } = &source.connection
        {
            let logged_in = !access_token.trim().is_empty();
            return Some(
                self.render_tidal_login_section(
                    source_idx,
                    &source.source_id,
                    logged_in,
                    theme,
                    cx,
                )
                .into_any_element(),
            );
        }

        #[cfg(feature = "spotify")]
        if let sotf_audio_player::federation_config::SourceConnectionConfig::Spotify { .. } =
            &source.connection
        {
            return Some(
                self.render_spotify_login_section(source_idx, &source.source_id, theme, cx)
                    .into_any_element(),
            );
        }

        let _ = (source_idx, source, theme, cx);
        None
    }

    /// Tidal login controls: Login (device-code flow) / Logout plus, while a
    /// login runs, the verification URL (clickable) and user code (copyable).
    #[cfg(feature = "tidal")]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    fn render_tidal_login_section(
        &self,
        source_idx: usize,
        source_id: &str,
        logged_in: bool,
        theme: &crate::app::theme::Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let text = FederationTranslations::for_language(self.state.read(cx).app.ui_state.language);
        let active_login = self
            .state
            .read(cx)
            .app
            .federation
            .tidal_login
            .as_ref()
            .filter(|login| login.source_id == source_id)
            .map(|login| login.prompt.clone());
        let flow_active = active_login.is_some();

        let action_button: Option<gpui::AnyElement> = if flow_active {
            Some(
                dev_track!(
                    Button::new(
                        SharedString::from(format!("tidal-login-cancel-{source_idx}")),
                        text.cancel_login,
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .on_click_event(cx.listener(
                        |view, _: &ClickEvent, _window, cx| {
                            view.state.update(cx, |state, _cx| {
                                state.app.cancel_tidal_login();
                            });
                            cx.notify();
                        }
                    )),
                    "settings.federation.tidal.cancel"
                )
                .into_any_element(),
            )
        } else if logged_in {
            None
        } else {
            Some(
                dev_track!(
                    Button::new(
                        SharedString::from(format!("tidal-login-{source_idx}")),
                        text.login,
                    )
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .on_click_event(cx.listener(
                        move |view, _: &ClickEvent, _window, cx| {
                            view.state.update(cx, |state, _cx| {
                                state.app.start_tidal_login(source_idx);
                            });
                            cx.notify();
                        }
                    )),
                    "settings.federation.tidal.login"
                )
                .into_any_element(),
            )
        };

        let logout_button: Option<gpui::AnyElement> = (logged_in && !flow_active).then(|| {
            dev_track!(
                Button::new(
                    SharedString::from(format!("tidal-logout-{source_idx}")),
                    text.logout,
                )
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(
                    move |view, _: &ClickEvent, _window, cx| {
                        view.state.update(cx, |state, _cx| {
                            state.app.tidal_logout(source_idx);
                        });
                        cx.notify();
                    }
                )),
                "settings.federation.tidal.logout"
            )
            .into_any_element()
        });

        let mut section = div().flex().flex_col().gap(d.gap).child(
            div()
                .flex()
                .items_center()
                .gap(d.gap)
                .when_some(action_button, gpui::ParentElement::child)
                .when_some(logout_button, gpui::ParentElement::child)
                .child(
                    Text::new(if logged_in {
                        text.logged_in
                    } else {
                        text.not_logged_in
                    })
                    .size(TextSize::Xs)
                    .color(if logged_in {
                        theme.success
                    } else {
                        theme.text_muted
                    }),
                ),
        );

        if let Some(prompt) = active_login.flatten() {
            let url = prompt.verification_url.clone();
            let code = prompt.user_code.clone();
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(d.gap)
                    .p(d.pad_y)
                    .bg(theme.background)
                    .rounded(d.r_sm)
                    .child(Text::label(text.login_open_page))
                    .child(
                        div()
                            .id(SharedString::from(format!("tidal-login-url-{source_idx}")))
                            .cursor_pointer()
                            .child(
                                Text::new(url.clone())
                                    .size(TextSize::Sm)
                                    .color(theme.accent),
                            )
                            .on_mouse_up(MouseButton::Left, move |_event, _window, cx| {
                                crate::external_url::open(cx, &url);
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(d.gap)
                            .child(Text::label(text.login_code_label))
                            .child(
                                // intentional: numeric-value emphasis for the device login code
                                Text::new(code.clone())
                                    .size(TextSize::Md)
                                    .weight(gpui_ui_kit::TextWeight::Bold)
                                    .color(theme.text_primary),
                            )
                            .child(
                                Button::new(
                                    SharedString::from(format!("tidal-code-copy-{source_idx}")),
                                    text.copy_code,
                                )
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Xs)
                                .theme(theme.to_button_theme())
                                .on_click_event(cx.listener(
                                    move |view, _: &ClickEvent, _window, cx| {
                                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                            code.clone(),
                                        ));
                                        view.state.update(cx, |state, _cx| {
                                            state.app.ui_state.toast_message = Some(
                                                crate::app::ToastMessage::success("Code copied."),
                                            );
                                        });
                                        cx.notify();
                                    },
                                )),
                            ),
                    )
                    .child(Text::caption(text.login_code_expires)),
            );
        } else if flow_active {
            section = section.child(Text::caption(text.login_starting));
        }

        section
    }

    /// Spotify login controls: Login (OAuth in the system browser) / Logout
    /// plus, while a login runs, the authorize URL as a clickable fallback.
    #[cfg(feature = "spotify")]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    fn render_spotify_login_section(
        &self,
        source_idx: usize,
        source_id: &str,
        theme: &crate::app::theme::Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let text = FederationTranslations::for_language(self.state.read(cx).app.ui_state.language);
        let active_login = self
            .state
            .read(cx)
            .app
            .federation
            .spotify_login
            .as_ref()
            .filter(|login| login.source_id == source_id)
            .map(|login| login.authorize_url.clone());
        let flow_active = active_login.is_some();
        let logged_in = sotf_audio_player::service_login::spotify_cache_dir().is_some_and(|dir| {
            sotf_audio_player::service_login::spotify_credentials_path(&dir).exists()
        });

        let action_button: gpui::AnyElement = if flow_active {
            Button::new(
                SharedString::from(format!("spotify-login-cancel-{source_idx}")),
                text.cancel_login,
            )
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .theme(theme.to_button_theme())
            .on_click_event(cx.listener(|view, _: &ClickEvent, _window, cx| {
                view.state.update(cx, |state, _cx| {
                    state.app.cancel_spotify_login();
                });
                cx.notify();
            }))
            .into_any_element()
        } else {
            Button::new(
                SharedString::from(format!("spotify-login-{source_idx}")),
                text.login,
            )
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Xs)
            .theme(theme.to_button_theme())
            .on_click_event(cx.listener(move |view, _: &ClickEvent, _window, cx| {
                view.state.update(cx, |state, _cx| {
                    state.app.start_spotify_login(source_idx);
                });
                cx.notify();
            }))
            .into_any_element()
        };

        let logout_button: Option<gpui::AnyElement> = (logged_in && !flow_active).then(|| {
            Button::new(
                SharedString::from(format!("spotify-logout-{source_idx}")),
                text.logout,
            )
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .theme(theme.to_button_theme())
            .on_click_event(cx.listener(move |view, _: &ClickEvent, _window, cx| {
                view.state.update(cx, |state, _cx| {
                    state.app.spotify_logout(source_idx);
                });
                cx.notify();
            }))
            .into_any_element()
        });

        let mut section = div().flex().flex_col().gap(d.gap).child(
            div()
                .flex()
                .items_center()
                .gap(d.gap)
                .child(action_button)
                .when_some(logout_button, gpui::ParentElement::child)
                .child(
                    Text::new(if logged_in {
                        text.logged_in
                    } else {
                        text.not_logged_in
                    })
                    .size(TextSize::Xs)
                    .color(if logged_in {
                        theme.success
                    } else {
                        theme.text_muted
                    }),
                ),
        );

        if flow_active {
            let mut waiting = div()
                .flex()
                .flex_col()
                .gap(d.gap)
                .p(d.pad_y)
                .bg(theme.background)
                .rounded(d.r_sm)
                .child(Text::label(text.login_waiting_browser));
            if let Some(Some(url)) = active_login {
                waiting = waiting.child(
                    div()
                        .id(SharedString::from(format!(
                            "spotify-login-url-{source_idx}"
                        )))
                        .cursor_pointer()
                        .child(
                            Text::new(url.clone())
                                .size(TextSize::Sm)
                                .color(theme.accent),
                        )
                        .on_mouse_up(MouseButton::Left, move |_event, _window, cx| {
                            crate::external_url::open(cx, &url);
                        }),
                );
            }
            section = section.child(waiting);
        }

        section
    }

    /// Render a single-line progress row for an active federation scan.
    /// Shown above the footer.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Display ratios, coordinates, and durations use approximate floating-point values"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
    )]
    pub(crate) fn render_federation_scan_progress(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let ui_text = FederationTranslations::for_language(state.app.ui_state.language);
        let progress = state.app.federation.scan_progress.clone();

        let (text, pct) = match &progress {
            Some(p) if p.albums_total > 0 => {
                let pct = (p.albums_merged as f32 / p.albums_total as f32).min(1.0);
                (
                    format!(
                        "Syncing \"{}\" — {}/{} albums, {} tracks",
                        p.source_name, p.albums_merged, p.albums_total, p.tracks_merged
                    ),
                    pct,
                )
            }
            Some(p) => (
                format!("Fetching albums from \"{}\"...", p.source_name),
                0.0,
            ),
            None => return div().into_any_element(),
        };

        let bar_width_pct = (pct * 100.0) as i32;

        div()
            .flex()
            .items_center()
            .gap(d.gap)
            .px(d.card)
            .h(rems(1.75))
            .bg(theme.background_secondary)
            .border_t_1()
            .border_color(theme.border)
            // Progress bar background
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(d.gap)
                    // Thin progress bar
                    .child(
                        div()
                            .w(rems(7.5))
                            .h(rems(0.25))
                            .bg(theme.background)
                            .rounded(d.r_sm)
                            .child(
                                div()
                                    .h_full()
                                    .rounded(d.r_sm)
                                    .bg(theme.accent)
                                    .w(relative(bar_width_pct as f32 / 100.0)),
                            ),
                    )
                    // Status text
                    .child(
                        div()
                            .text_size(d.text_xs)
                            .text_color(theme.text_secondary)
                            .child(text),
                    ),
            )
            // Cancel button
            .child(
                Button::new("cancel-federation-scan", "\u{2715}")
                    .aria_label(ui_text.cancel_scan)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .on_click_event(cx.listener(|view, _: &ClickEvent, _window, cx| {
                        view.state.update(cx, |state, _cx| {
                            state.app.cancel_federation_scan();
                        });
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
