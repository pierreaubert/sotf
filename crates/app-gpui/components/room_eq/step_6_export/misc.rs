use crate::components::design::Ds;
use crate::ui::PlayerView;
#[cfg(feature = "dev-api")]
use gpui::Result;

use gpui::prelude::*;
use gpui::{MouseButton, SharedString, div, px};
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, HStack, StackAlign, StackSpacing, Text, TextSize,
    TextWeight, VStack,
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

/// Export format options shown in the dropdown. Index 0 is the native
/// `SotF` JSON; indices 1–6 map to `roomeq_workflow::ExportFormat` variants.
pub(in crate::components::room_eq) const EXPORT_FORMATS: &[(&str, &str)] = &[
    ("SotF JSON", "json"),
    ("CamillaDSP", "yaml"),
    ("Equalizer APO", "txt"),
    ("EasyEffects", "json"),
    ("Wavelet / GraphicEQ", "txt"),
    ("PipeWire filter-chain", "conf"),
    ("Roon DSP", "json"),
];

/// Backend format for a dropdown index (0 = native `SotF` JSON).
pub(in crate::components::room_eq) fn export_format_for_index(
    index: usize,
) -> Option<roomeq_workflow::ExportFormat> {
    match index {
        1 => Some(roomeq_workflow::ExportFormat::CamillaDsp),
        2 => Some(roomeq_workflow::ExportFormat::EqualizerApo),
        3 => Some(roomeq_workflow::ExportFormat::EasyEffects),
        4 => Some(roomeq_workflow::ExportFormat::Wavelet),
        5 => Some(roomeq_workflow::ExportFormat::PipeWire),
        6 => Some(roomeq_workflow::ExportFormat::RoonDsp),
        _ => None,
    }
}

impl PlayerView {
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(crate) fn render_room_eq_export(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let theme = state.app.ui_state.theme.clone();
        let room_eq = &state.app.measurement_state.room_eq_state;
        let has_result = room_eq.dsp_output.is_some();
        let result_is_current = has_result && room_eq.result_is_current();
        let application_pending = state.app.correction_application_status(&room_eq.delivery, result_is_current)
            == sotf_audio_player::ui_models::correction_delivery::CorrectionApplicationStatus::Pending;
        let stale_text =
            crate::app::i18n::DesktopTranslations::for_language(state.app.ui_state.language)
                .stale_result;
        let has_eq_in_rack = state
            .app
            .plugin_state
            .graph
            .find_plugin_index(&sotf_audio_player::PluginType::EQ)
            .is_some();
        let is_rack_compatible = state
            .app
            .measurement_state
            .room_eq_state
            .dsp_output
            .as_ref()
            .is_none_or(sotf_audio_player::room_eq_types::DspChainOutputExt::is_rack_compatible);
        let selected_format_idx = state
            .app
            .measurement_state
            .room_eq_state
            .export_format_index;
        let format_dropdown_open = state
            .app
            .measurement_state
            .room_eq_state
            .dropdowns
            .export_format_open;

        let (format_name, format_ext) = EXPORT_FORMATS
            .get(selected_format_idx)
            .copied()
            .unwrap_or(EXPORT_FORMATS[0]);

        // Export compatibility of the current result (computed when
        // results landed): unsupported formats are disabled in the
        // dropdown with their reason instead of failing at export
        // time after a full optimization (sotf#192).
        let capabilities = &room_eq.export_capabilities;
        let format_supported = |index: usize| -> bool {
            export_format_for_index(index).is_none_or(|format| {
                capabilities
                    .iter()
                    .find(|capability| capability.format == format)
                    .is_none_or(|capability| capability.supported)
            })
        };
        let selected_unsupported_reason: Option<String> =
            export_format_for_index(selected_format_idx)
                .and_then(|format| {
                    capabilities
                        .iter()
                        .find(|capability| capability.format == format)
                })
                .filter(|capability| !capability.supported)
                .map(|capability| {
                    capability.reasons.first().map_or_else(
                        || "This format cannot represent the current DSP graph.".to_string(),
                        |reason| reason.message.clone(),
                    )
                });

        let mut stack = VStack::new()
            .spacing(StackSpacing::Md)
            .when(has_result && !result_is_current, |stack| {
                stack.child(Text::body(stale_text).color(theme.warning))
            })
            .child(
                Text::new(translations.roomeq_export_and_apply)
                    .weight(TextWeight::Bold)
                    .size(TextSize::Md),
            )
            .child(
                Text::new(translations.roomeq_export_desc)
                    .size(TextSize::Xs)
                    .color(theme.text_secondary),
            )
            .child(self.render_correction_export_status(cx, &room_eq.delivery, result_is_current));
        if is_rack_compatible {
            // Simple case: EQ (+ optional delay/gain) — apply to linear rack
            stack = stack.child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        Text::new(translations.roomeq_apply_to_rack)
                            .color(theme.text_primary)
                            .weight(TextWeight::Semibold),
                    )
                    .content(
                        VStack::new()
                            .spacing(StackSpacing::Sm)
                            .child(
                                Text::new(if has_eq_in_rack {
                                    translations.roomeq_eq_exists_in_rack
                                } else {
                                    translations.roomeq_no_eq_in_rack
                                })
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                            )
                            .child(dev_track!(
                                Button::new("apply_to_player", translations.roomeq_apply_to_rack)
                                    .disabled(!result_is_current || application_pending)
                                    .variant(ButtonVariant::Secondary)
                                    .theme(theme.to_button_theme())
                                    .on_click_event(cx.listener(|view, _, _, cx| {
                                        view.apply_room_eq_to_player(cx);
                                    })),
                                "roomeq.apply_to_player"
                            )),
                    ),
            );
        } else {
            // Complex case: multi-driver crossovers — requires graph
            stack = stack.child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        Text::new(translations.roomeq_apply_as_graph)
                            .color(theme.text_primary)
                            .weight(TextWeight::Semibold),
                    )
                    .content(
                        VStack::new()
                            .spacing(StackSpacing::Sm)
                            .child(
                                Text::new(translations.roomeq_apply_graph_help)
                                    .size(TextSize::Xs)
                                    .color(theme.text_secondary),
                            )
                            .child(
                                Button::new("apply_as_graph", translations.roomeq_apply_as_graph)
                                    .disabled(!result_is_current || application_pending)
                                    .variant(ButtonVariant::Secondary)
                                    .theme(theme.to_button_theme())
                                    .on_click_event(cx.listener(|view, _, _, cx| {
                                        view.apply_room_eq_as_graph(cx);
                                    })),
                            ),
                    ),
            );
        }

        stack = stack
            .child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        Text::new(translations.roomeq_backup_current_rack)
                            .color(theme.text_primary)
                            .weight(TextWeight::Semibold),
                    )
                    .content(
                        VStack::new()
                            .spacing(StackSpacing::Sm)
                            .child(
                                Text::new(translations.roomeq_backup_rack_help)
                                    .size(TextSize::Xs)
                                    .color(theme.text_secondary),
                            )
                            .child(
                                Button::new("backup_rack", translations.roomeq_save_rack_backup)
                                    .variant(ButtonVariant::Secondary)
                                    .theme(theme.to_button_theme())
                                    .on_click_event(cx.listener(|view, _, _, cx| {
                                        view.save_rack_backup(cx);
                                    })),
                            ),
                    ),
            )
            // ── Export Options with format selector ──────────────────
            .child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        Text::new(translations.roomeq_export_options)
                            .color(theme.text_primary)
                            .weight(TextWeight::Semibold),
                    )
                    .content({
                        let mut export_content = VStack::new().spacing(StackSpacing::Sm);

                        // Format selector — click to toggle dropdown
                        export_content = export_content.child(
                            HStack::new()
                                .spacing(StackSpacing::Md)
                                .align(StackAlign::Center)
                                .child(
                                    Text::new(translations.roomeq_format_label)
                                        .size(TextSize::Xs)
                                        .color(theme.text_secondary),
                                )
                                .child(dev_track!(
                                    div()
                                        .id("export-format-selector")
                                        .px(d.pad_x)
                                        .py(px(6.0)) // intentional: between pad_y_half (4) and pad_y (8), matches rounded(6) selector pill
                                        .rounded(d.r_md)
                                        .border_1()
                                        .border_color(theme.accent)
                                        .cursor_pointer()
                                        .hover(|s| s.bg(theme.surface_hover))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|view, _, _, cx| {
                                                view.state.update(cx, |state, _| {
                                                    let open = &mut state
                                                        .app
                                                        .measurement_state
                                                        .room_eq_state
                                                        .dropdowns
                                                        .export_format_open;
                                                    *open = !*open;
                                                });
                                                cx.notify();
                                            }),
                                        )
                                        .child(
                                            Text::label(format!("{format_name} (.{format_ext})"))
                                                .color(theme.text_primary),
                                        ),
                                    "roomeq.export_target"
                                ))
                                .child({
                                    let enabled =
                                        result_is_current && selected_unsupported_reason.is_none();
                                    let button = Button::new(
                                        "export_file",
                                        translations.roomeq_export_button,
                                    )
                                    .disabled(!enabled)
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click_event(cx.listener(|view, _, _, cx| {
                                        view.export_room_eq_format(cx);
                                    }));
                                    #[cfg(feature = "dev-api")]
                                    let button = {
                                        use crate::app::dev_api::{DevElementState, DevTrackExt};
                                        button.dev_track_with_state(
                                            "roomeq.export_file",
                                            DevElementState::default().enabled(enabled),
                                        )
                                    };
                                    button
                                }),
                        );

                        if let Some(reason) = &selected_unsupported_reason {
                            let message = Text::body(reason.clone()).color(theme.warning);
                            #[cfg(feature = "dev-api")]
                            let message = {
                                use crate::app::dev_api::{DevElementState, DevTrackExt};
                                message.dev_track_with_state(
                                    "roomeq.export_unsupported_reason",
                                    DevElementState::default().text(reason.clone()),
                                )
                            };
                            export_content = export_content.child(message);
                        }

                        // Keep failure feedback beside the action even when the wizard's
                        // general status banner has scrolled out of view.
                        if let Some(error) = &room_eq.error_message {
                            export_content = export_content.child(dev_track!(
                                Text::body(
                                    crate::app::i18n::RuntimeMessageTranslations::for_language(
                                        state.app.ui_state.language,
                                    )
                                    .translate(error)
                                    .into_owned(),
                                )
                                .color(theme.error),
                                "roomeq.export_error"
                            ));
                        }

                        // Dropdown list (visible when open)
                        if format_dropdown_open {
                            export_content = export_content.child(
                                div()
                                    .id("export-format-dropdown")
                                    .w(px(300.0)) // intentional: dropdown layout width
                                    .max_h(px(250.0)) // intentional: dropdown layout height
                                    .overflow_y_scroll()
                                    .bg(theme.surface)
                                    .rounded(d.r_md)
                                    .border_1()
                                    .border_color(theme.border)
                                    .children(EXPORT_FORMATS.iter().enumerate().map(
                                        |(i, (name, ext))| {
                                            let is_selected = i == selected_format_idx;
                                            let supported = format_supported(i);
                                            let name = name.to_string();
                                            let ext = ext.to_string();
                                            let item = div()
                                                .id(SharedString::from(format!("export-fmt-{i}")))
                                                .px(px(10.0)) // intentional: compact dropdown item padding, no matching token
                                                .py(px(5.0)) // intentional: compact dropdown item padding, no matching token
                                                .bg(if is_selected {
                                                    theme.accent_muted
                                                } else {
                                                    theme.surface
                                                })
                                                .child(
                                                    Text::new(format!("{name} (.{ext})"))
                                                        .size(TextSize::Xs)
                                                        .color(if !supported {
                                                            theme.text_secondary
                                                        } else if is_selected {
                                                            theme.accent
                                                        } else {
                                                            theme.text_primary
                                                        }),
                                                );
                                            if supported {
                                                dev_track!(
                                                    item.cursor_pointer()
                                                        .hover(|s| s.bg(theme.surface_hover))
                                                        .on_mouse_down(MouseButton::Left, {
                                                            cx.listener(move |view, _, _, cx| {
                                                                view.state.update(
                                                                    cx,
                                                                    |state, _| {
                                                                        state
                                                                            .app
                                                                            .measurement_state
                                                                            .room_eq_state
                                                                            .export_format_index =
                                                                            i;
                                                                        state
                                                                            .app
                                                                            .measurement_state
                                                                            .room_eq_state
                                                                            .dropdowns
                                                                            .export_format_open =
                                                                            false;
                                                                    },
                                                                );
                                                                cx.notify();
                                                            })
                                                        }),
                                                    format!("roomeq.export_target.{i}")
                                                )
                                                .into_any_element()
                                            } else {
                                                item.into_any_element()
                                            }
                                        },
                                    )),
                            );
                        }

                        export_content
                    }),
            )
            .when(has_result, |s| {
                s.child(self.render_room_eq_verify_in_room_card(cx))
                    .child(self.render_room_eq_blind_abx_card(cx))
            });

        stack
    }

    /// Export DSP chain in the user-selected format (JSON, `CamillaDSP`,
    /// APO, `EasyEffects`, Wavelet, `PipeWire`, Roon). Index 0 = `SotF` JSON
    /// (pretty-printed `DspChainOutput`); indices 1–6 delegate to
    /// `roomeq_workflow::export::export_dsp_chain`.
    fn check_room_result_freshness(&mut self, cx: &mut Context<Self>) -> bool {
        let state = self.state.read(cx);
        if state
            .app
            .measurement_state
            .room_eq_state
            .result_is_current()
        {
            return true;
        }
        self.state.update(cx, |state, cx| {
            let text =
                crate::app::i18n::DesktopTranslations::for_language(state.app.ui_state.language);
            state.app.ui_state.toast_message =
                Some(crate::app::ToastMessage::warning(text.stale_result));
            cx.notify();
        });
        false
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn export_room_eq_format(&mut self, cx: &mut Context<Self>) {
        if !self.check_room_result_freshness(cx) {
            return;
        }
        let (dsp_output, format_idx, sample_rate, artifact_dir) = {
            let state = self.state.read(cx);
            let room_eq = &state.app.measurement_state.room_eq_state;
            (
                room_eq.dsp_output.clone(),
                room_eq.export_format_index,
                room_eq.optimizer_config.sample_rate as f64,
                room_eq.artifact_dir.clone().unwrap_or_else(|| {
                    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
                }),
            )
        };

        let Some(dsp_output) = dsp_output else {
            log::warn!("No DSP output to export");
            self.state.update(cx, |state, _| {
                state.app.measurement_state.room_eq_state.error_message =
                    Some("No optimization results to export".to_string());
            });
            return;
        };

        let export_revision = self
            .state
            .read(cx)
            .app
            .measurement_state
            .room_eq_state
            .delivery
            .revision();
        if format_idx == 0 {
            // SotF JSON — use existing JSON export path
            self.export_room_eq_json(cx);
            return;
        }

        // External format via roomeq_workflow::export
        let Some(format) = export_format_for_index(format_idx) else {
            log::warn!("Unknown export format index {format_idx}");
            return;
        };
        let ext = format.default_extension();
        let file_name = format.default_file_name();
        let (format_name, _) = EXPORT_FORMATS
            .get(format_idx)
            .copied()
            .unwrap_or(("Unknown", "bin"));

        #[cfg(feature = "dev-api")]
        if std::env::var_os("SOTF_QA_DIR").is_some() {
            let path = sotf_audio_player::config::get_app_config_dir()
                .unwrap_or_else(|| std::env::temp_dir().join("sotf-qa"))
                .join(format!("qa-{file_name}"));
            let result = (|| -> Result<(), String> {
                let parent = path
                    .parent()
                    .ok_or_else(|| "missing export parent".to_string())?;
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                roomeq_workflow::export_dsp_chain_with_convolution_sidecars(
                    &dsp_output,
                    format,
                    &path,
                    sample_rate,
                    &artifact_dir,
                )
                .map_err(|error| error.to_string())
            })();
            self.state.update(cx, |state, _| match result {
                Ok(()) => {
                    state.app.measurement_state.room_eq_state.delivery.exported(
                        export_revision,
                        format_name.to_string(),
                        path.clone(),
                    );
                    // The export destination is shown by the dedicated result row.
                    // Keep transient status text catalog-backed instead of creating
                    // a new, untranslated template around a filesystem path.
                    state.app.measurement_state.room_eq_state.status_message = state
                        .app
                        .ui_state
                        .translations
                        .roomeq_export_and_apply
                        .into();
                    state.app.measurement_state.room_eq_state.error_message = None;
                }
                Err(error) => {
                    state.app.measurement_state.room_eq_state.error_message =
                        Some(format!("Export failed: {error}"));
                }
            });
            cx.notify();
            return;
        }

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
            let state_entity = self.state.clone();
            // Convert DspChainOutput (player type) to the autoeq output
            // type expected by export_dsp_chain. They're the same shape
            // — the player re-exports from autoeq. Use serde round-trip
            // for type conversion since they may be different crate types.
            let dsp_json = match serde_json::to_string(&dsp_output) {
                Ok(j) => j,
                Err(e) => {
                    log::error!("Failed to serialize DSP output: {e}");
                    return;
                }
            };

            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter(format_name, &[ext])
                    .set_title(format!("Export Room EQ — {format_name}"))
                    .set_file_name(file_name)
                    .save_file()
                    .await;

                if let Some(file) = file {
                    // Parse back into autoeq DspChainOutput
                    match serde_json::from_str::<roomeq_model::DspChainOutput>(&dsp_json) {
                        Ok(autoeq_output) => {
                            match roomeq_workflow::export_dsp_chain_with_convolution_sidecars(
                                &autoeq_output,
                                format,
                                file.path(),
                                sample_rate,
                                &artifact_dir,
                            ) {
                                Ok(()) => {
                                    log::info!(
                                        "Exported room EQ as {} to {}",
                                        format_name,
                                        file.path().display()
                                    );
                                    state_entity.update(cx, |state, cx| {
                                        cx.notify();
                                        state.app.measurement_state.room_eq_state.delivery.exported(
                                            export_revision,
                                            format_name.to_string(),
                                            file.path().to_path_buf(),
                                        );
                                        state.app.measurement_state.room_eq_state.error_message = None;
                                        state
                                            .app
                                            .measurement_state
                                            .room_eq_state
                                            .status_message = format!(
                                            "Exported {} to {}",
                                            format_name,
                                            file.path().display()
                                        );
                                    });
                                }
                                Err(e) => {
                                    log::error!("Export failed: {e}");
                                    state_entity.update(cx, |state, cx| {
                                        cx.notify();
                                        state.app.measurement_state.room_eq_state.error_message =
                                            Some(format!("Export failed: {e}"));
                                    });
                                }
                            }
                        }
                        Err(e) => {
                            log::error!("Failed to parse DSP output for export: {e}");
                            state_entity.update(cx, |state, cx| {
                                cx.notify();
                                state.app.measurement_state.room_eq_state.error_message =
                                    Some(format!("Internal error: {e}"));
                            });
                        }
                    }
                }
            })
            .detach();
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the ordered UI workflow and its state updates in one operation"
    )]
    pub(super) fn export_room_eq_json(&mut self, cx: &mut Context<Self>) {
        if !self.check_room_result_freshness(cx) {
            return;
        }
        let export_revision = self
            .state
            .read(cx)
            .app
            .measurement_state
            .room_eq_state
            .delivery
            .revision();
        // Get the DSP output from state
        let (dsp_output, artifact_dir) = {
            let state = self.state.read(cx);
            let room_eq = &state.app.measurement_state.room_eq_state;
            (
                room_eq.dsp_output.clone(),
                room_eq.artifact_dir.clone().unwrap_or_else(|| {
                    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
                }),
            )
        };

        let Some(dsp_output) = dsp_output else {
            log::warn!("No DSP output to export");
            self.state.update(cx, |state, _| {
                state.app.measurement_state.room_eq_state.error_message =
                    Some("No optimization results to export".to_string());
            });
            return;
        };

        #[cfg(feature = "dev-api")]
        if std::env::var_os("SOTF_QA_DIR").is_some() {
            let path = sotf_audio_player::config::get_app_config_dir()
                .unwrap_or_else(|| std::env::temp_dir().join("sotf-qa"))
                .join("qa-room-eq-export.json");
            let result = (|| -> Result<(), String> {
                let parent = path
                    .parent()
                    .ok_or_else(|| "missing export parent".to_string())?;
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                let packaged = roomeq_workflow::package_convolution_sidecars(
                    &dsp_output,
                    &artifact_dir,
                    parent,
                )
                .map_err(|error| error.to_string())?;
                let json =
                    serde_json::to_string_pretty(&packaged).map_err(|error| error.to_string())?;
                std::fs::write(&path, json).map_err(|error| error.to_string())
            })();
            self.state.update(cx, |state, _| match result {
                Ok(()) => {
                    state.app.measurement_state.room_eq_state.delivery.exported(
                        export_revision,
                        "SotF JSON".to_string(),
                        path.clone(),
                    );
                    state.app.measurement_state.room_eq_state.status_message = state
                        .app
                        .ui_state
                        .translations
                        .roomeq_export_and_apply
                        .into();
                    state.app.measurement_state.room_eq_state.error_message = None;
                }
                Err(error) => {
                    state.app.measurement_state.room_eq_state.error_message =
                        Some(format!("Export failed: {error}"));
                }
            });
            cx.notify();
            return;
        }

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
            let state_entity = self.state.clone();

            cx.spawn(async move |_, cx| {
                // Open save file dialog
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_title("Export Room EQ Configuration")
                    .set_file_name("room_eq.json")
                    .save_file()
                    .await;

                if let Some(file) = file {
                    let dest_dir = file.path().parent().unwrap_or(std::path::Path::new("."));
                    let packaged_output = match roomeq_workflow::package_convolution_sidecars(
                        &dsp_output,
                        &artifact_dir,
                        dest_dir,
                    ) {
                        Ok(output) => output,
                        Err(e) => {
                            log::error!("Failed to package Room EQ sidecars: {e}");
                            state_entity.update(cx, |state, cx| {
                                cx.notify();
                                state.app.measurement_state.room_eq_state.error_message =
                                    Some(format!("Failed to package WAV files: {e}"));
                            });
                            return;
                        }
                    };

                    // Serialize DSP output
                    match serde_json::to_string_pretty(&packaged_output) {
                        Ok(json) => {
                            // Write to file
                            match std::fs::write(file.path(), &json) {
                                Ok(()) => {
                                    log::info!(
                                        "Exported room EQ config to {}",
                                        file.path().display()
                                    );
                                    state_entity.update(cx, |state, cx| {
                                        cx.notify();
                                        state
                                            .app
                                            .measurement_state
                                            .room_eq_state
                                            .delivery
                                            .exported(
                                                export_revision,
                                                "SotF JSON".to_string(),
                                                file.path().to_path_buf(),
                                            );
                                        state.app.measurement_state.room_eq_state.error_message =
                                            None;
                                        state.app.measurement_state.room_eq_state.status_message =
                                            format!("Saved to {}", file.path().display());
                                    });
                                }
                                Err(e) => {
                                    log::error!("Failed to write room EQ file: {e}");
                                    state_entity.update(cx, |state, cx| {
                                        cx.notify();
                                        state.app.measurement_state.room_eq_state.error_message =
                                            Some(format!("Failed to write: {e}"));
                                    });
                                }
                            }
                        }
                        Err(e) => {
                            log::error!("Failed to serialize room EQ JSON: {e}");
                            state_entity.update(cx, |state, cx| {
                                cx.notify();
                                state.app.measurement_state.room_eq_state.error_message =
                                    Some(format!("Failed to serialize: {e}"));
                            });
                        }
                    }
                }
            })
            .detach();
        }
    }

    pub(super) fn save_rack_backup(&mut self, cx: &mut Context<Self>) {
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
            // Get the current plugin graph
            let plugin_graph = {
                let state = self.state.read(cx);
                state.app.plugin_state.graph.clone()
            };

            let state_entity = self.state.clone();

            cx.spawn(async move |_, cx| {
                // Generate default filename with timestamp
                let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
                let default_name = format!("rack_backup_{timestamp}.json");

                // Open save file dialog
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_title("Save Rack Backup")
                    .set_file_name(&default_name)
                    .save_file()
                    .await;

                if let Some(file) = file {
                    let file_path = file.path().to_path_buf();
                    let parent_dir = file_path.parent().unwrap_or(std::path::Path::new("."));
                    let filename = file_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("backup.json");

                    match plugin_graph.save_to_file(parent_dir, filename) {
                        Ok(()) => {
                            log::info!("Saved rack backup to {}", file_path.display());
                            state_entity.update(cx, |state, _| {
                                state.app.measurement_state.room_eq_state.status_message =
                                    format!("Backup saved to {}", file_path.display());
                                state.app.ui_state.toast_message =
                                    Some(crate::app::ToastMessage::success("Rack backup saved"));
                            });
                        }
                        Err(e) => {
                            log::error!("Failed to save rack backup: {e}");
                            state_entity.update(cx, |state, _| {
                                state.app.measurement_state.room_eq_state.error_message =
                                    Some(format!("Failed to save backup: {e}"));
                            });
                        }
                    }
                }
            })
            .detach();
        }
    }

    /// Apply the captured Room EQ optimization output to the live plugin
    /// chain. Auto-dispatches between the linear-rack and routed-graph
    /// paths based on `dsp_output.requires_room_eq_graph()`, mirroring the
    /// TUI's apply behavior so the user only needs one "Apply" button.
    /// The status toast reports which path was taken.
    pub(super) fn apply_room_eq_to_player(&mut self, cx: &mut Context<Self>) {
        use sotf_audio_player::autoeq::RoomEqApplyOutcome;

        {
            let app = &self.state.read(cx).app;
            let correction = &app.measurement_state.room_eq_state;
            if app.correction_application_status(&correction.delivery, correction.result_is_current())
                == sotf_audio_player::ui_models::correction_delivery::CorrectionApplicationStatus::Pending
            { return; }
        }
        if !self.check_room_result_freshness(cx) {
            return;
        }

        let (dsp_output, channel_result_names) = {
            let state = self.state.read(cx);
            let names: Vec<String> = state
                .app
                .measurement_state
                .room_eq_state
                .channel_results
                .iter()
                .map(|r| r.channel_name.clone())
                .collect();
            (
                state.app.measurement_state.room_eq_state.dsp_output.clone(),
                names,
            )
        };

        let Some(dsp_output) = dsp_output else {
            log::warn!("No DSP output to apply");
            self.state.update(cx, |state, _| {
                state.app.measurement_state.room_eq_state.error_message =
                    Some("No optimization results to apply".to_string());
                state.app.ui_state.toast_message = Some(crate::app::ToastMessage::error(
                    "No optimization results to apply. Run the optimizer first.",
                ));
            });
            return;
        };

        self.state.update(cx, |state, _| {
            let device_name = state
                .app
                .audio_device_state
                .current_output_device_name
                .as_deref();
            let track_sr = state.app.playback.sample_rate.unwrap_or(48000);
            let sr = crate::app::state::audio_device::output_sample_rate_for_track(
                track_sr,
                device_name,
            );

            let outcome = match sotf_audio_player::autoeq::apply_room_eq_to_chain(
                &mut state.app.plugin_state.graph,
                &dsp_output,
                sr,
                &channel_result_names,
            ) {
                Ok(o) => o,
                Err(e) => {
                    log::error!("Apply room EQ failed: {e}");
                    state.app.measurement_state.room_eq_state.error_message =
                        Some(format!("Failed to apply room EQ: {e}"));
                    return;
                }
            };

            state.app.plugin_state.update_state.plugin_graph_modified = true;
            // Invalidate the workflow canvas so the graph view rebuilds.
            state.app.plugin_state.graph_state.workflow_canvas = None;

            // Flush the right way for each path: rack → `update_plugins`
            // from the linear-chain projection; graph → `update_plugin_graph`
            // with the routed `PluginGraphConfig`.
            if matches!(outcome, RoomEqApplyOutcome::Graph(_)) {
                state.app.ui_state.current_screen = crate::app::Screen::PluginGraph;
            }
            if let Some(graph) = state.app.correction_processing_snapshot() {
                state
                    .app
                    .measurement_state
                    .room_eq_state
                    .delivery
                    .request_application(graph);
            }
            state.app.plugin_state.update_state.pending_plugin_update =
                Some(crate::app::types::PluginUpdateType::Structural);
            let text = crate::app::i18n::CorrectionApplicationTranslations::for_language(
                state.app.ui_state.language,
            );
            state.app.ui_state.toast_message = Some(crate::app::ToastMessage::info(text.pending));
        });

        cx.notify();
    }

    /// Apply roomeq results as a graph (for multi-driver crossover setups).
    ///
    /// Thin GPUI wrapper around
    /// [`sotf_audio_player::autoeq::apply_room_eq_graph_to_chain`]: builds
    /// the routed `PluginGraphConfig`, replaces the UI plugin graph with a
    /// matching topology, and flushes both to the engine.
    pub(super) fn apply_room_eq_as_graph(&mut self, cx: &mut Context<Self>) {
        {
            let app = &self.state.read(cx).app;
            let correction = &app.measurement_state.room_eq_state;
            if app.correction_application_status(&correction.delivery, correction.result_is_current())
                == sotf_audio_player::ui_models::correction_delivery::CorrectionApplicationStatus::Pending
            { return; }
        }
        if !self.check_room_result_freshness(cx) {
            return;
        }
        let dsp_output = {
            let state = self.state.read(cx);
            state.app.measurement_state.room_eq_state.dsp_output.clone()
        };

        let Some(dsp_output) = dsp_output else {
            log::warn!("No DSP output to apply as graph");
            self.state.update(cx, |state, _| {
                state.app.measurement_state.room_eq_state.error_message =
                    Some("No optimization results to apply".to_string());
            });
            return;
        };

        let sample_rate = {
            let state = self.state.read(cx);
            let device_name = state
                .app
                .audio_device_state
                .current_output_device_name
                .as_deref();
            let track_sr = state.app.playback.sample_rate.unwrap_or(48000);
            crate::app::state::audio_device::output_sample_rate_for_track(track_sr, device_name)
        };

        self.state.update(cx, |state, _| {
            let _outcome = match sotf_audio_player::autoeq::apply_room_eq_graph_to_chain(
                &mut state.app.plugin_state.graph,
                &dsp_output,
                sample_rate,
            ) {
                Ok(o) => o,
                Err(e) => {
                    log::warn!("Apply-as-graph failed: {e}");
                    state.app.measurement_state.room_eq_state.error_message = Some(e);
                    return;
                }
            };

            // The shared function already mutated `state.app.plugin_state.graph`
            // with the routed UI graph. Invalidate the canvas so the graph
            // view rebuilds against the new model and switch to it (the
            // rack can't represent the topology).
            state.app.plugin_state.graph_state.workflow_canvas = None;
            state.app.plugin_state.update_state.plugin_graph_modified = true;
            state.app.ui_state.current_screen = crate::app::Screen::PluginGraph;

            if let Some(graph) = state.app.correction_processing_snapshot() {
                state
                    .app
                    .measurement_state
                    .room_eq_state
                    .delivery
                    .request_application(graph);
            }
            state.app.plugin_state.update_state.pending_plugin_update =
                Some(crate::app::types::PluginUpdateType::Structural);
            let text = crate::app::i18n::CorrectionApplicationTranslations::for_language(
                state.app.ui_state.language,
            );
            state.app.ui_state.toast_message = Some(crate::app::ToastMessage::info(text.pending));
        });

        cx.notify();
    }
}
