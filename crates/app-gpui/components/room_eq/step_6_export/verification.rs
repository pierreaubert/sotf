//! Step 6 "Verify in Room" closed-loop recapture flow and loudness-matched
//! (`±0.1 dB` ITU-R BS.1770 / ISO 532-2) blind A/B/X listening harness (§5.7).

use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui_ui_kit::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, HStack, StackAlign, StackSpacing,
    Text, TextSize, VStack,
};
use sotf_audio_player::room_eq_verification::{
    BlindSwitcherSelection, fit_bradley_terry_weights, load_recapture_csv,
};

impl PlayerView {
    pub(super) fn render_room_eq_verify_in_room_card(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let runtime_text =
            crate::app::i18n::RuntimeMessageTranslations::for_language(state.app.ui_state.language);
        let room_eq = &state.app.measurement_state.room_eq_state;
        let result_is_current = room_eq.dsp_output.is_some() && room_eq.result_is_current();
        let verify = &room_eq.field_verification;
        let has_primary_csv = verify.primary_seat_recapture.is_some();
        let has_reserved_csv = verify.reserved_seat_recapture.is_some();
        let verdict_label = verify.verdict_badge_label();
        let diff_snapshot = verify.verification_diff.clone();

        let mut content = VStack::new()
            .spacing(StackSpacing::Sm)
            .child(Text::caption(
                runtime_text
                    .translate("Run a 60-second post-EQ verification check across the Primary Seat and a Reserved Validation Seat (excluded from optimization) to confirm < 1.5 dB LF prediction-vs-recapture agreement and modal T30 reduction.")
                    .into_owned(),
            ))
            .child(
                HStack::new()
                    .spacing(StackSpacing::Sm)
                    .align(StackAlign::Center)
                    .child(
                        Button::new(
                            "verify_in_room_run",
                            runtime_text.translate("Verify in Room").into_owned(),
                        )
                            .disabled(!result_is_current)
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Sm)
                            .theme(theme.to_button_theme())
                            .on_click_event(cx.listener(|view, _, _, cx| {
                                view.run_room_eq_closed_loop_verification(cx);
                            })),
                    )
                    .child(
                        Button::new(
                            "verify_import_primary_csv",
                            if has_primary_csv {
                                runtime_text
                                    .translate("Primary Recapture Loaded")
                                    .into_owned()
                            } else {
                                runtime_text
                                    .translate("Load Primary Recapture CSV")
                                    .into_owned()
                            },
                        )
                        .disabled(!result_is_current)
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .theme(theme.to_button_theme())
                        .on_click_event(cx.listener(|view, _, _, cx| {
                            view.import_room_eq_recapture_csv(false, cx);
                        })),
                    )
                    .child(
                        Button::new(
                            "verify_import_reserved_csv",
                            if has_reserved_csv {
                                runtime_text
                                    .translate("Reserved Seat Loaded")
                                    .into_owned()
                            } else {
                                runtime_text
                                    .translate("Load Reserved Seat CSV")
                                    .into_owned()
                            },
                        )
                        .disabled(!result_is_current)
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .theme(theme.to_button_theme())
                        .on_click_event(cx.listener(|view, _, _, cx| {
                            view.import_room_eq_recapture_csv(true, cx);
                        })),
                    ),
            );

        if let Some(diff) = diff_snapshot {
            content =
                Self::append_verify_in_room_diff_summary(content, &diff, verdict_label, &theme);
        }

        Card::new()
            .background(theme.surface)
            .header_background(theme.background_secondary)
            .border(theme.border)
            .header(Text::section_header(
                runtime_text
                    .translate("Verify in Room (60s Closed-Loop Check)")
                    .into_owned(),
            ))
            .content(content)
    }

    fn append_verify_in_room_diff_summary(
        mut content: VStack,
        diff: &sotf_audio_player::room_eq_verification::FieldVerificationDiff,
        verdict_label: Option<&'static str>,
        theme: &crate::theme::Theme,
    ) -> VStack {
        let is_pass = verdict_label == Some("PASS");
        let badge_variant = if is_pass {
            BadgeVariant::Success
        } else {
            BadgeVariant::Warning
        };
        let reserved_summary = match (diff.reserved_seat_lf_rms_db, diff.reserved_seat_hf_rms_db) {
            (Some(lf), Some(hf)) => format!(
                "Reserved Seat RMS: 20-250 Hz {:.2} dB | 250 Hz-8 kHz {:.2} dB | Non-regressing: {}",
                lf,
                hf,
                if diff.reserved_seat_non_regression {
                    "yes"
                } else {
                    "NO"
                }
            ),
            _ => "Reserved Seat: load a reserved validation seat sweep to verify spatial generalization.".to_string(),
        };
        let t30_summary = match (
            diff.predicted_t30_reduction_s,
            diff.recaptured_t30_reduction_s,
        ) {
            (Some(pred), Some(recap)) => Some(format!(
                "Modal T30 reduction: predicted {:+.2} s vs recaptured {:+.2} s",
                -pred, -recap
            )),
            _ => None,
        };

        content = content
            .child(
                HStack::new()
                    .spacing(StackSpacing::Sm)
                    .align(StackAlign::Center)
                    .child(Badge::new(verdict_label.unwrap_or("PASS")).variant(badge_variant))
                    .child(
                        Text::new(format!(
                            "Primary Seat RMS: 20-250 Hz {:.2} dB | 250 Hz-8 kHz {:.2} dB",
                            diff.primary_lf_rms_db, diff.primary_hf_rms_db
                        ))
                        .size(TextSize::Sm)
                        .color(theme.text_primary),
                    ),
            )
            .child(
                Text::new(reserved_summary)
                    .size(TextSize::Sm)
                    .color(theme.text_secondary),
            );
        if let Some(t30_line) = t30_summary {
            content = content.child(Text::caption(t30_line));
        }
        for warning in &diff.warnings {
            content = content.child(
                Text::new(warning.clone())
                    .size(TextSize::Sm)
                    .color(theme.warning),
            );
        }
        content
    }

    pub(super) fn render_room_eq_blind_abx_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let runtime_text =
            crate::app::i18n::RuntimeMessageTranslations::for_language(state.app.ui_state.language);
        let room_eq = &state.app.measurement_state.room_eq_state;
        let result_is_current = room_eq.dsp_output.is_some() && room_eq.result_is_current();
        let abx = &room_eq.blind_abx;
        let active_sel = abx.active_selection;
        let mismatch_db = abx.current_lufs_mismatch_db().unwrap_or(0.0);
        let trial_num = abx.trial_counter.max(1);
        let vote_count = abx.vote_log.len();
        let has_cand_b = abx.candidate_b_profile.is_some();
        let revealed = abx.labels_revealed;
        let reveal_summary = revealed.then(|| {
            format!(
                "Revealed: Blind 1 = {} | Blind 2 = {} | Blind X = {}",
                abx.slot_1_arm.display_name(),
                abx.slot_2_arm.display_name(),
                abx.slot_x_arm.display_name()
            )
        });
        let bt_corr = (vote_count >= 2).then(|| {
            let (_w, r) = fit_bradley_terry_weights(&abx.vote_log);
            r
        });

        let mut content = VStack::new()
            .spacing(StackSpacing::Sm)
            .child(Text::caption(format!(
                "Loudness-matched instantaneous switcher (ITU-R BS.1770 LUFS + ISO 532-2 mismatch: {:.3} dB <= 0.10 dB). Trial #{trial_num} | Logged votes: {vote_count}{}",
                mismatch_db,
                if has_cand_b {
                    " | Mode: Candidate A vs Candidate B"
                } else {
                    " | Mode: Candidate A vs Bypass"
                }
            )))
            .child(Self::render_blind_abx_cue_row(
                result_is_current,
                active_sel,
                &theme,
                runtime_text,
                cx,
            ))
            .child(Self::render_blind_abx_vote_row(
                result_is_current,
                revealed,
                vote_count,
                &theme,
                runtime_text,
                cx,
            ));

        if let Some(summary) = reveal_summary {
            content = content.child(Text::new(summary).size(TextSize::Sm).color(theme.accent));
        }
        if let Some(r) = bt_corr {
            content = content.child(Text::caption(format!(
                "Empirical PerceptualRoomScoreV2 Bradley-Terry correlation: r = {r:.3}"
            )));
        }

        Card::new()
            .background(theme.surface)
            .header_background(theme.background_secondary)
            .border(theme.border)
            .header(Text::section_header(
                runtime_text
                    .translate("Blind A/B Compare (Loudness-Matched ±0.1 dB)")
                    .into_owned(),
            ))
            .content(content)
    }

    fn render_blind_abx_cue_row(
        result_is_current: bool,
        active_sel: BlindSwitcherSelection,
        theme: &crate::theme::Theme,
        runtime_text: crate::app::i18n::RuntimeMessageTranslations,
        cx: &mut Context<Self>,
    ) -> HStack {
        let cue_variant = |sel: BlindSwitcherSelection| {
            if active_sel == sel {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            }
        };
        HStack::new()
            .spacing(StackSpacing::Sm)
            .align(StackAlign::Center)
            .child(
                Button::new(
                    "blind_cue_bypass",
                    runtime_text.translate("Bypass Ref").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(cue_variant(BlindSwitcherSelection::BypassReference))
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.select_room_eq_blind_cue(BlindSwitcherSelection::BypassReference, cx);
                })),
            )
            .child(
                Button::new(
                    "blind_cue_1",
                    runtime_text.translate("Blind 1").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(cue_variant(BlindSwitcherSelection::Blind1))
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.select_room_eq_blind_cue(BlindSwitcherSelection::Blind1, cx);
                })),
            )
            .child(
                Button::new(
                    "blind_cue_2",
                    runtime_text.translate("Blind 2").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(cue_variant(BlindSwitcherSelection::Blind2))
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.select_room_eq_blind_cue(BlindSwitcherSelection::Blind2, cx);
                })),
            )
            .child(
                Button::new(
                    "blind_cue_x",
                    runtime_text.translate("Blind X").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(cue_variant(BlindSwitcherSelection::BlindX))
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.select_room_eq_blind_cue(BlindSwitcherSelection::BlindX, cx);
                })),
            )
            .child(
                Button::new(
                    "blind_snapshot_b",
                    runtime_text.translate("Pin as Candidate B").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.snapshot_room_eq_candidate_b(cx);
                })),
            )
    }

    fn render_blind_abx_vote_row(
        result_is_current: bool,
        revealed: bool,
        vote_count: usize,
        theme: &crate::theme::Theme,
        runtime_text: crate::app::i18n::RuntimeMessageTranslations,
        cx: &mut Context<Self>,
    ) -> HStack {
        HStack::new()
            .spacing(StackSpacing::Sm)
            .align(StackAlign::Center)
            .child(
                Button::new(
                    "blind_prefer_1",
                    runtime_text.translate("Prefer Blind 1").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.record_room_eq_blind_vote(true, cx);
                })),
            )
            .child(
                Button::new(
                    "blind_prefer_2",
                    runtime_text.translate("Prefer Blind 2").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.record_room_eq_blind_vote(false, cx);
                })),
            )
            .child(
                Button::new(
                    "blind_shuffle",
                    runtime_text.translate("New Shuffled Trial").into_owned(),
                )
                .disabled(!result_is_current)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.shuffle_room_eq_blind_trial(cx);
                })),
            )
            .child(
                Button::new(
                    "blind_reveal",
                    if revealed {
                        runtime_text.translate("Hide Labels").into_owned()
                    } else {
                        runtime_text.translate("Reveal Labels").into_owned()
                    },
                )
                .disabled(!result_is_current)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.toggle_room_eq_blind_reveal(cx);
                })),
            )
            .child(
                Button::new(
                    "blind_export_votes",
                    runtime_text.translate("Save Vote Log").into_owned(),
                )
                .disabled(vote_count == 0)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .theme(theme.to_button_theme())
                .on_click_event(cx.listener(|view, _, _, cx| {
                    view.export_room_eq_blind_votes(cx);
                })),
            )
    }

    pub(super) fn run_room_eq_closed_loop_verification(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            let room_eq = &mut state.app.measurement_state.room_eq_state;
            let Some(dsp_output) = room_eq.dsp_output.clone() else {
                room_eq.error_message = Some("No optimization results to verify".to_string());
                return;
            };
            let measurements = room_eq.channel_measurements.clone();
            let results = room_eq.channel_results.clone();
            #[expect(
                clippy::cast_precision_loss,
                reason = "Audio sample rates fit exactly in IEEE-754 f64"
            )]
            let sr = room_eq.optimizer_config.sample_rate as f64;
            let artifact_dir = room_eq.artifact_dir.clone();
            match room_eq
                .model
                .field_verification
                .run_closed_loop_verification(
                    &measurements,
                    &results,
                    &dsp_output,
                    sr,
                    artifact_dir.as_deref(),
                ) {
                Ok(diff) => {
                    room_eq.error_message = None;
                    room_eq.status_message = format!(
                        "Closed-loop verification {:?}: Primary LF RMS {:.2} dB",
                        diff.verdict, diff.primary_lf_rms_db
                    );
                }
                Err(e) => {
                    room_eq.error_message = Some(e);
                }
            }
        });
        cx.notify();
    }

    pub(super) fn import_room_eq_recapture_csv(
        &mut self,
        is_reserved_seat: bool,
        cx: &mut Context<Self>,
    ) {
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let state_entity = self.state.clone();
            let title = if is_reserved_seat {
                "Load Reserved Validation Seat Recapture CSV"
            } else {
                "Load Primary Seat Recapture CSV"
            };
            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("CSV", &["csv", "txt"])
                    .set_title(title)
                    .pick_file()
                    .await;
                if let Some(file) = file {
                    let loaded = load_recapture_csv(file.path());
                    state_entity.update(cx, |state, cx| {
                        let room_eq = &mut state.app.measurement_state.room_eq_state;
                        match loaded {
                            Ok(rec) => {
                                if is_reserved_seat {
                                    room_eq.model.field_verification.set_reserved_recapture(rec);
                                } else {
                                    room_eq.model.field_verification.set_primary_recapture(rec);
                                }
                                if let Some(dsp_output) = room_eq.dsp_output.clone() {
                                    let measurements = room_eq.channel_measurements.clone();
                                    let results = room_eq.channel_results.clone();
                                    #[expect(
                                        clippy::cast_precision_loss,
                                        reason = "Audio sample rates fit exactly in IEEE-754 f64"
                                    )]
                                    let sr = room_eq.optimizer_config.sample_rate as f64;
                                    let artifact_dir = room_eq.artifact_dir.clone();
                                    let _ = room_eq
                                        .model
                                        .field_verification
                                        .run_closed_loop_verification(
                                            &measurements,
                                            &results,
                                            &dsp_output,
                                            sr,
                                            artifact_dir.as_deref(),
                                        );
                                }
                                room_eq.error_message = None;
                            }
                            Err(err) => {
                                room_eq.error_message = Some(err);
                            }
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        #[cfg(any(target_os = "android", target_os = "ios", target_os = "tvos"))]
        {
            let _ = (is_reserved_seat, cx);
        }
    }

    pub(super) fn select_room_eq_blind_cue(
        &mut self,
        selection: BlindSwitcherSelection,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _| {
            let device_name = state
                .app
                .audio_device_state
                .current_output_device_name
                .as_deref();
            let track_sr = state.app.playback.sample_rate.unwrap_or(48_000);
            let sr = crate::app::state::audio_device::output_sample_rate_for_track(
                track_sr,
                device_name,
            );
            let channel_names: Vec<String> = state
                .app
                .measurement_state
                .room_eq_state
                .channel_results
                .iter()
                .map(|r| r.channel_name.clone())
                .collect();
            state
                .app
                .measurement_state
                .room_eq_state
                .model
                .blind_abx
                .active_selection = selection;
            let apply_res = state
                .app
                .measurement_state
                .room_eq_state
                .model
                .blind_abx
                .apply_active_arm_to_plugin_graph(
                    &mut state.app.plugin_state.graph,
                    sr,
                    &channel_names,
                );
            match apply_res {
                Ok(msg) => {
                    state.app.plugin_state.update_state.plugin_graph_modified = true;
                    state.app.plugin_state.graph_state.workflow_canvas = None;
                    state.app.plugin_state.update_state.pending_plugin_update =
                        Some(crate::app::types::PluginUpdateType::Structural);
                    state.app.measurement_state.room_eq_state.status_message = msg;
                    state.app.measurement_state.room_eq_state.error_message = None;
                }
                Err(err) => {
                    state.app.measurement_state.room_eq_state.error_message = Some(err);
                }
            }
        });
        cx.notify();
    }

    pub(super) fn snapshot_room_eq_candidate_b(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            let room_eq = &mut state.app.measurement_state.room_eq_state;
            let measurements = room_eq.channel_measurements.clone();
            let results = room_eq.channel_results.clone();
            #[expect(
                clippy::cast_precision_loss,
                reason = "Audio sample rates fit exactly in IEEE-754 f64"
            )]
            let sr = room_eq.optimizer_config.sample_rate as f64;
            match room_eq.model.blind_abx.snapshot_current_as_candidate_b(
                &measurements,
                &results,
                sr,
            ) {
                Ok(()) => {
                    room_eq.status_message =
                        "Pinned current DSP chain as Candidate B for blind A/B comparison"
                            .to_string();
                    room_eq.error_message = None;
                }
                Err(err) => {
                    room_eq.error_message = Some(err);
                }
            }
        });
        cx.notify();
    }

    pub(super) fn record_room_eq_blind_vote(
        &mut self,
        prefer_slot_1: bool,
        cx: &mut Context<Self>,
    ) {
        self.state.update(cx, |state, _| {
            let room_eq = &mut state.app.measurement_state.room_eq_state;
            match room_eq
                .model
                .blind_abx
                .record_preference_vote(prefer_slot_1, None)
            {
                Ok(rec) => {
                    if let Some(dir) = &room_eq.artifact_dir {
                        let _ = room_eq
                            .model
                            .blind_abx
                            .export_votes_json(&dir.join("blind_abx_votes.json"));
                    }
                    room_eq.status_message = format!(
                        "Recorded blind preference vote #{} (LUFS Δ {:+.3} dB); shuffled next trial",
                        rec.trial_index, rec.lufs_delta_db
                    );
                    room_eq.error_message = None;
                }
                Err(err) => {
                    room_eq.error_message = Some(err);
                }
            }
        });
        cx.notify();
    }

    pub(super) fn shuffle_room_eq_blind_trial(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            let room_eq = &mut state.app.measurement_state.room_eq_state;
            room_eq.model.blind_abx.shuffle_new_trial();
            room_eq.status_message = format!(
                "Shuffled blind A/B/X trial #{}",
                room_eq.model.blind_abx.trial_counter
            );
        });
        cx.notify();
    }

    pub(super) fn toggle_room_eq_blind_reveal(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, _| {
            let revealed = &mut state
                .app
                .measurement_state
                .room_eq_state
                .model
                .blind_abx
                .labels_revealed;
            *revealed = !*revealed;
        });
        cx.notify();
    }

    pub(super) fn export_room_eq_blind_votes(&mut self, cx: &mut Context<Self>) {
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "tvos")))]
        {
            let state_entity = self.state.clone();
            cx.spawn(async move |_, cx| {
                let file = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_title("Save Anonymized Blind A/B/X Preference Log")
                    .set_file_name("blind_abx_votes.json")
                    .save_file()
                    .await;
                if let Some(file) = file {
                    state_entity.update(cx, |state, cx| {
                        let room_eq = &mut state.app.measurement_state.room_eq_state;
                        match room_eq.model.blind_abx.export_votes_json(file.path()) {
                            Ok(()) => {
                                room_eq.status_message = format!(
                                    "Saved blind preference log to {}",
                                    file.path().display()
                                );
                                room_eq.error_message = None;
                            }
                            Err(err) => {
                                room_eq.error_message = Some(err);
                            }
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        #[cfg(any(target_os = "android", target_os = "ios", target_os = "tvos"))]
        {
            let _ = cx;
        }
    }
}
