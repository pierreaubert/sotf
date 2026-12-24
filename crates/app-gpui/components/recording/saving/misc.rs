// intentional-file: fixed pixel values here are graph and plugin control geometry.
use crate::app::types::recording::RoomDimensionUnit;
use crate::components::design::Ds;
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{MouseButton, SharedString, div, px};
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, HStack, Heading, Input, InputSize, NumberInput,
    NumberInputSize, StackAlign, StackSpacing, Text, TextSize, VStack,
};

/// Filter the available-speakers list to the top matches for a query.
/// Case-insensitive substring match with a hard ceiling so the dropdown
/// never blows up even if every speaker in the catalog is a match.
fn filter_speakers(catalog: &[String], query: &str, limit: usize) -> Vec<String> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let q = query.to_lowercase();
    catalog
        .iter()
        .filter(|name| name.to_lowercase().contains(&q))
        .take(limit)
        .cloned()
        .collect()
}

impl PlayerView {
    fn run_room_eq_from_saved_recording(&mut self, cx: &mut Context<Self>) {
        let Some(saved_path) = self
            .state
            .read(cx)
            .app
            .measurement_state
            .recording_state
            .take_review
            .saved_to
            .as_ref()
            .map(|path| std::path::PathBuf::from(path.as_str()))
        else {
            return;
        };

        let state_entity = self.state.clone();
        let weak_state = self.state.downgrade();
        let weak_view = cx.weak_entity();
        cx.spawn(async move |_, cx| {
            let json = match std::fs::read_to_string(&saved_path) {
                Ok(json) => json,
                Err(error) => {
                    if let Some(state_entity) = weak_state.upgrade() {
                        state_entity.update(&mut cx.clone(), |state, cx| {
                            state.app.measurement_state.recording_state.set_status(
                                format!("Failed to read saved RoomEQ session: {error}"),
                                crate::app::types::recording::RecordingStatusSeverity::Error,
                            );
                            cx.notify();
                        });
                    }
                    return;
                }
            };

            let parent = saved_path.parent().map(std::path::Path::to_path_buf);
            Self::load_recordings_internal(
                state_entity,
                &mut cx.clone(),
                &json,
                &saved_path,
                parent,
            );

            let Some(view) = weak_view.upgrade() else {
                return;
            };
            view.update(&mut cx.clone(), |this, cx| {
                let imported = this
                    .state
                    .read(cx)
                    .app
                    .measurement_state
                    .recording_state
                    .imported_session
                    .is_some();
                if imported {
                    this.load_room_eq_from_recording(cx);
                    this.switch_screen(crate::app::Screen::RoomEq, cx);
                }
            });
        })
        .detach();
    }

    /// Render the saving step UI
    pub(crate) fn render_recording_saving_step(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // IMPORTANT: render paths run INSIDE a GPUI entity update, so any
        // `state.update(...)` or `view.update(...)` called directly from
        // here triggers a re-entrant update and panics with
        // `cannot update PlayerView while it is already being updated`.
        //
        // We therefore:
        //   1. Read-only snapshots only during render.
        //   2. Any state mutation (syncing the channel_speakers vec,
        //      kicking off the spinorama catalog fetch) is scheduled
        //      via `cx.defer` so it runs after this update finishes.
        //   3. The render code tolerates an un-synced state by using
        //      `.get(i).cloned().unwrap_or_default()` for all lookups.
        let needs_fetch = {
            let snap = self.state.read(cx);
            let sp = &snap.app.measurement_state.spinorama_eq_state;
            let rec = &snap.app.measurement_state.recording_state;
            let catalog_missing = sp.available_speakers.is_empty() && !sp.loading_speakers;
            let speakers_unsynced =
                rec.channel_speakers.len() != rec.metadata_channel_names().len();
            catalog_missing || speakers_unsynced
        };
        if needs_fetch {
            // Capture the PlayerView entity outside the defer closure so
            // the deferred block can call `update` on it after the
            // current render finishes. `cx.defer` takes a single `cx`
            // argument — see `components/room_eq/custom_target_modal.rs`
            // for the same pattern.
            let view = cx.entity().clone();
            cx.defer(move |cx| {
                view.update(cx, |this, cx| {
                    this.state.update(cx, |state, _| {
                        state
                            .app
                            .measurement_state
                            .recording_state
                            .sync_channel_speakers_length();
                    });
                    let need_catalog = {
                        let snap = this.state.read(cx);
                        let sp = &snap.app.measurement_state.spinorama_eq_state;
                        sp.available_speakers.is_empty() && !sp.loading_speakers
                    };
                    if need_catalog {
                        this.fetch_spinorama_speakers(cx);
                    }
                });
            });
        }

        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_state = &state.app.measurement_state.recording_state;

        let has_recordings = recording_state.all_takes_accepted();

        let recording_dir = recording_state.recording_directory.clone();

        VStack::new()
            .spacing(StackSpacing::Md)
            .child(
                // Header
                VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(Heading::h4(translations.recording_save_recordings))
                    .child(
                        Text::new(translations.recording_saving_desc)
                            .size(TextSize::Xs)
                            .color(theme.text_secondary),
                    ),
            )
            .child({
                use sotf_audio_player::ui_models::take_review::RecordingSaveStatus;
                let status = recording_state.save_status();
                let color = match status {
                    RecordingSaveStatus::Current => theme.success,
                    RecordingSaveStatus::Previous => theme.warning,
                    RecordingSaveStatus::NotSaved => theme.text_secondary,
                };
                let receipt = VStack::new()
                    .spacing(StackSpacing::Xs)
                    .child(
                        Text::body(crate::app::i18n::TakeReviewTranslations::save_status(
                            state.app.ui_state.language,
                            status,
                        ))
                        .color(color),
                    )
                    .when_some(
                        recording_state.take_review.saved_to.as_ref(),
                        |view, path| {
                            view.child(Text::caption(path.clone()).color(theme.text_secondary))
                        },
                    );
                #[cfg(feature = "dev-api")]
                {
                    use crate::app::dev_api::DevTrackExt;
                    receipt.dev_track("recording.save_status")
                }
                #[cfg(not(feature = "dev-api"))]
                {
                    receipt
                }
            })
            .child(self.render_save_name_card(cx))
            .child(self.render_save_location_card(cx))
            .child(self.render_room_info_card(cx))
            .child(self.render_setup_description_card(cx))
            .child(self.render_channel_speakers_card(cx))
            .child(self.render_save_contents_card(cx))
            .child(self.render_save_actions(has_recordings, recording_dir, cx))
    }

    /// Render the save name input card
    pub(super) fn render_save_name_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let save_name = state
            .app
            .measurement_state
            .recording_state
            .save_name
            .clone();
        let view = cx.entity().clone();
        let input = Input::new("save_name_input")
            .value(save_name)
            .size(InputSize::Sm)
            .placeholder(translations.recording_enter_name_placeholder)
            .on_text_change(move |value, _window, cx| {
                view.update(cx, |this, cx| {
                    this.state.update(cx, |state, _| {
                        state.app.measurement_state.recording_state.save_name = value.to_string();
                    });
                    cx.notify();
                });
            });
        #[cfg(feature = "dev-api")]
        let input = {
            use crate::app::dev_api::DevTrackExt;
            input.dev_track("recording.save_name")
        };
        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_name_eyebrow).color(theme.accent))
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Sm)
                        .align(StackAlign::Center)
                        .child(
                            Text::new(translations.recording_name_label)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(
                            div()
                                .w(px(300.0)) // intentional: fixed name input field width
                                .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
                                    cx.stop_propagation();
                                })
                                .child(input),
                        ),
                )
                .child(Text::caption(translations.recording_save_name_help)),
        )
    }

    /// Render the save location card
    pub(super) fn render_save_location_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording_state = &state.app.measurement_state.recording_state;
        let view = cx.entity().clone();

        let base_dir = recording_state.recording_base_directory.clone();
        let base_dir_display = base_dir
            .clone()
            .unwrap_or_else(|| translations.recording_not_set.to_string());

        let save_name = recording_state.safe_save_name();
        let full_path = if base_dir.is_some() {
            format!("{base_dir_display}/{save_name}/")
        } else {
            translations.recording_not_set.to_string()
        };

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(
                    Text::eyebrow(translations.recording_save_location_eyebrow).color(theme.accent),
                )
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Sm)
                        .align(StackAlign::Center)
                        .child(
                            Text::new(translations.recording_base_directory)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(
                            Text::new(base_dir_display.clone())
                                .size(TextSize::Xs)
                                .color(theme.text_primary),
                        )
                        .child(
                            Button::new("browse_save_dir", translations.recording_browse)
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .theme(theme.to_button_theme())
                                .on_click({
                                    let view = view.clone();
                                    move |_, cx| {
                                        view.update(cx, |this, cx| {
                                            this.browse_recording_directory(cx);
                                        });
                                    }
                                }),
                        )
                        .when(base_dir.is_some(), |stack| {
                            let view = view.clone();
                            let theme = theme.clone();
                            stack.child(
                                Button::new("clear_save_dir", translations.recording_clear)
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .theme(theme.to_button_theme())
                                    .on_click({
                                        move |_, cx| {
                                            view.update(cx, |this, cx| {
                                                this.state.update(cx, |state, _| {
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .recording_base_directory = None;
                                                    state
                                                        .app
                                                        .measurement_state
                                                        .recording_state
                                                        .recording_directory = None;
                                                });
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                        }),
                )
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Xs)
                        .align(StackAlign::Center)
                        .child(
                            Text::new(translations.recording_full_path)
                                .size(TextSize::Xs)
                                .color(theme.text_secondary),
                        )
                        .child(Text::label(full_path).color(theme.text_primary)),
                ),
        )
    }

    /// Render the save contents card showing what will be saved
    pub(super) fn render_save_contents_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = &state.app.ui_state.theme;
        let translations = &state.app.ui_state.translations;
        let recording = &state.app.measurement_state.recording_state;
        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_files_to_save).color(theme.accent))
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(Text::label(
                            sotf_audio_player::recording_helpers::RECORDINGS_FILENAME,
                        ))
                        .child(Text::caption(translations.recording_files_config_data)),
                )
                .child(div().w_full().min_w_0().child(Text::caption(
                    crate::app::i18n::TakeReviewTranslations::references_help(
                        state.app.ui_state.language,
                    ),
                )))
                .children(recording.channel_recordings.iter().filter_map(|take| {
                    let result = take.result.as_ref()?;
                    if result.wav_path.is_none() && result.csv_path.is_none() {
                        return None;
                    }
                    Some(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(Text::label(take.channel_name.clone()))
                            .children(
                                [result.wav_path.as_deref(), result.csv_path.as_deref()]
                                    .into_iter()
                                    .flatten()
                                    .map(|path| {
                                        let name =
                                            std::path::Path::new(path).file_name().map_or_else(
                                                || path.to_owned(),
                                                |name| name.to_string_lossy().into_owned(),
                                            );
                                        Text::caption(name)
                                    }),
                            ),
                    )
                })),
        )
    }

    /// Render save action buttons
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Element builders accept owned snapshots and clone handles into deferred callbacks"
    )]
    pub(super) fn render_save_actions(
        &self,
        has_recordings: bool,
        recording_dir: Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let recording = &state.app.measurement_state.recording_state;
        let status_message =
            crate::app::i18n::RuntimeMessageTranslations::for_language(state.app.ui_state.language)
                .translate(&recording.status_message)
                .into_owned();
        let status_severity = recording.status_severity;
        let show_status = !(status_message.is_empty()
            || recording.take_review.saved_to.is_some()
                && matches!(
                    status_severity,
                    crate::app::types::recording::RecordingStatusSeverity::Success
                ));
        let can_save = has_recordings
            && (recording_dir.is_some() || recording.named_recording_directory().is_some())
            && !recording.workflow_is_busy()
            && recording.session_metadata_is_valid();
        let saved_room_eq_path = recording
            .take_review
            .saved_to
            .as_deref()
            .map(std::path::Path::new);
        let can_run_room_eq = can_save
            && matches!(
                recording.save_status(),
                sotf_audio_player::ui_models::take_review::RecordingSaveStatus::Current
            )
            && saved_room_eq_path.is_some_and(std::path::Path::is_file);
        let save_view = cx.entity().clone();
        let load_view = cx.entity().clone();
        let room_eq_view = cx.entity().clone();
        let workflow_text =
            crate::app::i18n::RoomEqWorkflowTranslations::for_language(state.app.ui_state.language);
        let save_button = Button::new("save_recordings", translations.recording_save_all)
            .variant(ButtonVariant::Primary)
            .size(ButtonSize::Sm)
            .disabled(!can_save)
            .theme(theme.to_button_theme())
            .on_click(move |_, cx| {
                save_view.update(cx, crate::ui::PlayerView::save_recordings);
            });
        #[cfg(feature = "dev-api")]
        let save_button = {
            use crate::app::dev_api::DevTrackExt;
            save_button.dev_track_with_state(
                "recording.save",
                crate::app::dev_api::DevElementState::default().enabled(can_save),
            )
        };
        let run_room_eq_button = Button::new(
            "run_room_eq_from_recording",
            workflow_text.run_from_recording,
        )
        .variant(ButtonVariant::Secondary)
        .size(ButtonSize::Sm)
        .disabled(!can_run_room_eq)
        .theme(theme.to_button_theme())
        .on_click(move |_, cx| {
            room_eq_view.update(cx, |this, cx| {
                this.run_room_eq_from_saved_recording(cx);
            });
        });
        #[cfg(feature = "dev-api")]
        let run_room_eq_button = {
            use crate::app::dev_api::DevTrackExt;
            run_room_eq_button.dev_track_with_state(
                "recording.run_room_eq",
                crate::app::dev_api::DevElementState::default().enabled(can_run_room_eq),
            )
        };
        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_actions).color(theme.accent))
                .child(
                    HStack::new()
                        .spacing(StackSpacing::Sm)
                        .child(save_button)
                        .child(run_room_eq_button)
                        .child(
                            Button::new("load_recordings", translations.recording_load_previous)
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .theme(theme.to_button_theme())
                                .on_click(move |_, cx| {
                                    load_view.update(
                                        cx,
                                        crate::ui::PlayerView::load_recordings_from_file,
                                    );
                                }),
                        ),
                )
                .when(show_status, |stack| {
                    let color = match status_severity {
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
                        crate::app::types::recording::RecordingStatusSeverity::Error => theme.error,
                    };
                    stack.child(
                        Text::new(status_message.clone())
                            .size(TextSize::Xs)
                            .color(color),
                    )
                })
                .when(!can_save, |stack| {
                    let reason = if !has_recordings {
                        translations.recording_no_recordings_warning
                    } else if !recording.session_metadata_is_valid() {
                        crate::app::i18n::TakeReviewTranslations::dimensions_warning(
                            state.app.ui_state.language,
                        )
                    } else {
                        translations.recording_no_dir_warning
                    };
                    stack.child(Text::new(reason).size(TextSize::Xs).color(theme.warning))
                }),
        )
    }

    /// Render the room-dimensions card (3 number inputs + unit toggle).
    ///
    /// The three inputs (W × D × H) are always interpreted in the
    /// currently-selected unit; the toggle to the right swaps between
    /// metric (meters) and imperial (feet). Conversion to canonical
    /// meters happens at save time via
    /// [`RecordingState::room_dimensions_for_save`] — the state on the
    /// UI side never carries mixed units.
    pub(super) fn render_room_info_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = &state.app.ui_state.translations;
        let rec = &state.app.measurement_state.recording_state;
        let labels =
            crate::app::i18n::TakeReviewTranslations::dimension_labels(state.app.ui_state.language);
        let d = Ds::from_cx(cx);
        let unit = rec.room_dimension_unit;
        let view = cx.entity().clone();
        let toggle_view = view.clone();
        let toggle = Button::new("room_unit_toggle", unit.label())
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Sm)
            .theme(theme.to_button_theme())
            .on_click(move |_, cx| {
                toggle_view.update(cx, |this, cx| {
                    this.state.update(cx, |state, _| {
                        let rec = &mut state.app.measurement_state.recording_state;
                        let unit = rec.room_dimension_unit.toggled();
                        rec.set_room_dimension_unit(unit);
                    });
                    cx.notify();
                });
            });
        #[cfg(feature = "dev-api")]
        let toggle = {
            use crate::app::dev_api::DevTrackExt;
            toggle.dev_track("recording.metadata.unit")
        };
        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::eyebrow(translations.recording_room_dimensions).color(theme.accent))
                .child(Text::caption(translations.recording_room_dimensions_help))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(d.gap)
                        .child(dimension_field(
                            "room_width",
                            labels[0],
                            rec.room_width_input,
                            unit,
                            theme.clone(),
                            view.clone(),
                            |rec, value| rec.room_width_input = value,
                        ))
                        .child(dimension_field(
                            "room_depth",
                            labels[1],
                            rec.room_depth_input,
                            unit,
                            theme.clone(),
                            view.clone(),
                            |rec, value| rec.room_depth_input = value,
                        ))
                        .child(dimension_field(
                            "room_height",
                            labels[2],
                            rec.room_height_input,
                            unit,
                            theme.clone(),
                            view,
                            |rec, value| rec.room_height_input = value,
                        ))
                        .child(toggle),
                ),
        )
    }

    /// Render the free-form "setup description" text card.
    pub(super) fn render_setup_description_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = &state.app.ui_state.theme;
        let translations = &state.app.ui_state.translations;
        let description = state
            .app
            .measurement_state
            .recording_state
            .setup_description
            .clone();
        let view = cx.entity().clone();
        let input = Input::new("setup_description_input")
            .value(description)
            .size(InputSize::Sm)
            .placeholder(translations.recording_setup_placeholder)
            .on_text_change(move |value, _, cx| {
                view.update(cx, |this, cx| {
                    this.state.update(cx, |state, _| {
                        state
                            .app
                            .measurement_state
                            .recording_state
                            .setup_description = value.to_string();
                    });
                    cx.notify();
                });
            });
        #[cfg(feature = "dev-api")]
        let input = {
            use crate::app::dev_api::DevTrackExt;
            input.dev_track("recording.metadata.setup")
        };
        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(
                    Text::eyebrow(translations.recording_setup_description_label)
                        .color(theme.accent),
                )
                .child(Text::caption(translations.recording_setup_description_help))
                .child(div().w_full().min_w_0().child(input)),
        )
    }

    /// Render the per-channel speaker-identity card.
    ///
    /// One row per recorded channel. Each row has a text input for the
    /// speaker brand+model and renders a filtered-autocomplete dropdown
    /// of suggestions from the spinorama.org catalog
    /// (`spinorama_eq_state.available_speakers`). The catalog is
    /// populated the first time the save step renders — see
    /// [`render_recording_saving_step`].
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(super) fn render_channel_speakers_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let translations = state.app.ui_state.translations.clone();
        let rec = &state.app.measurement_state.recording_state;
        let catalog = state
            .app
            .measurement_state
            .spinorama_eq_state
            .available_speakers
            .clone();
        let is_loading = state
            .app
            .measurement_state
            .spinorama_eq_state
            .loading_speakers;
        let open_row = rec.channel_speaker_autocomplete_open;

        // Snapshot the per-row (channel_name, current_value) pairs so we
        // can build the dropdown without borrowing `state` into the
        // listeners. Speaker identity is per physical playback channel,
        // not per captured mic/position row.
        let rows: Vec<(usize, String, String)> = rec
            .metadata_channel_names()
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                let current = rec.channel_speakers.get(i).cloned().unwrap_or_default();
                (i, name, current)
            })
            .collect();
        let view = cx.entity().clone();

        Card::new().content(
            VStack::new()
                .spacing(StackSpacing::Sm)
                .child(
                    Text::eyebrow(translations.recording_speakers_per_channel).color(theme.accent),
                )
                .child(Text::caption(if is_loading {
                    translations.recording_speakers_loading_catalog
                } else if catalog.is_empty() {
                    translations.recording_speakers_catalog_unavailable
                } else {
                    translations.recording_speakers_filter_help
                }))
                .children(rows.into_iter().map(|(row, channel_name, current)| {
                    let suggestions = if open_row == Some(row) {
                        filter_speakers(&catalog, &current, 8)
                    } else {
                        Vec::new()
                    };
                    let exact_match = catalog.iter().any(|c| c == &current);
                    let show_dropdown = !suggestions.is_empty() && !exact_match;

                    VStack::new()
                        .spacing(StackSpacing::Xs)
                        .child(
                            HStack::new()
                                .spacing(StackSpacing::Sm)
                                .align(StackAlign::Center)
                                .child(div().w(px(80.0)).child(
                                    // intentional: channel label column
                                    Text::label(channel_name.clone()).color(theme.text_primary),
                                ))
                                .child(
                                    div()
                                        .w(px(380.0)) // intentional: speaker input field width
                                        .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
                                            cx.stop_propagation();
                                        })
                                        .child(
                                            Input::new(SharedString::from(format!(
                                                "channel_speaker_input_{row}"
                                            )))
                                            .value(current.clone())
                                            .size(InputSize::Sm)
                                            .placeholder(
                                                translations.recording_speakers_placeholder,
                                            )
                                            .on_text_change({
                                                let view = view.clone();
                                                move |value, _window, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.state.update(cx, |state, _| {
                                                            let rec = &mut state
                                                                .app
                                                                .measurement_state
                                                                .recording_state;
                                                            rec.sync_channel_speakers_length();
                                                            if let Some(slot) =
                                                                rec.channel_speakers.get_mut(row)
                                                            {
                                                                *slot = value.to_string();
                                                            }
                                                            rec.channel_speaker_autocomplete_open =
                                                                Some(row);
                                                        });
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                        ),
                                ),
                        )
                        .when(show_dropdown, |el| {
                            el.child(
                                div()
                                    .id(SharedString::from(format!(
                                        "channel_speaker_suggestions_{row}"
                                    )))
                                    .ml(px(88.0)) // intentional: align under the input (label col + gap)
                                    .w(px(380.0)) // intentional: match input field width
                                    .max_h(px(220.0)) // intentional: dropdown scroll viewport
                                    .overflow_y_scroll()
                                    .bg(theme.surface)
                                    .rounded(d.r_md)
                                    .border_1()
                                    .border_color(theme.border)
                                    .children(suggestions.into_iter().map(|s| {
                                        let suggestion = s.clone();
                                        div()
                                            .id(SharedString::from(format!(
                                                "channel_speaker_opt_{row}_{suggestion}"
                                            )))
                                            .px(d.pad_y)
                                            .py(d.pad_y_half)
                                            .cursor_pointer()
                                            .hover(|s| s.bg(theme.surface_hover))
                                            .child(Text::new(suggestion.clone()).size(TextSize::Xs))
                                            .on_mouse_down(MouseButton::Left, {
                                                let view = view.clone();
                                                let picked = suggestion.clone();
                                                move |_event, _window, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.state.update(cx, |state, _| {
                                                            let rec = &mut state
                                                                .app
                                                                .measurement_state
                                                                .recording_state;
                                                            rec.sync_channel_speakers_length();
                                                            if let Some(slot) =
                                                                rec.channel_speakers.get_mut(row)
                                                            {
                                                                slot.clone_from(&picked);
                                                            }
                                                            rec.channel_speaker_autocomplete_open =
                                                                None;
                                                        });
                                                        cx.notify();
                                                    });
                                                }
                                            })
                                    })),
                            )
                        })
                })),
        )
    }
}

/// Build a single "label + number input" block for the room-dimensions
/// card. Kept as a free function (not a method) to sidestep lifetime
/// gymnastics inside the `HStack` chain.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Element builders accept owned snapshots and clone handles into deferred callbacks"
)]
fn dimension_field(
    id: &'static str,
    label: &'static str,
    current: f64,
    unit: RoomDimensionUnit,
    theme: crate::app::theme::Theme,
    view: gpui::Entity<PlayerView>,
    apply: fn(&mut crate::app::types::recording::RecordingState, f64),
) -> impl IntoElement {
    let input = NumberInput::new(id)
        .value(current)
        .min(0.0)
        .step(0.1)
        .decimals(2)
        .size(NumberInputSize::Sm)
        .width(100.0)
        .on_change(move |value, _, cx| {
            view.update(cx, |this, cx| {
                this.state.update(cx, |state, _| {
                    apply(&mut state.app.measurement_state.recording_state, value);
                });
                cx.notify();
            });
        });
    #[cfg(feature = "dev-api")]
    let input = {
        use crate::app::dev_api::DevTrackExt;
        input.dev_track(format!("recording.metadata.{id}"))
    };
    VStack::new()
        .spacing(StackSpacing::Xs)
        .child(Text::caption(format!("{} ({})", label, unit.label())).color(theme.text_secondary))
        .child(input)
}
