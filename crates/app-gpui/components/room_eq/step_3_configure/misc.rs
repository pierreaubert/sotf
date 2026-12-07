use super::super::render::render_channel_config_row;
use crate::app::i18n::RoomEqReportTranslations;
use crate::app::types::RoomEqOptimizationMode;
use crate::components::autoeq::{
    AlgorithmConfig, AutoEqConfig, AutoEqForm, AutoEqFormUiState, AutoEqLayoutMode, AutoEqStage,
    EqDesignConfig, GoalsConfig, RoomCorrectionConfig, SystemOptimizationConfig, V2Config,
};
use crate::components::design::Ds;
use crate::ui::PlayerView;
use gpui::prelude::*;
use gpui::{AnyElement, MouseButton, SharedString, div, px};
use gpui_ui_kit::{
    Button, ButtonSize, ButtonVariant, Card, HStack, StackSpacing, Text, TextSize, TextWeight,
    VStack,
};

impl PlayerView {
    pub(crate) fn render_room_eq_configure(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let wizard_mode = state.app.measurement_state.room_eq_state.wizard_mode;

        match wizard_mode {
            crate::app::types::room_eq::RoomEqWizardMode::Simple => {
                self.render_simple_configure(cx).into_any_element()
            }
            crate::app::types::room_eq::RoomEqWizardMode::Full => {
                self.render_full_configure(cx).into_any_element()
            }
        }
    }

    /// Full wizard — all parameters in Acoustic + Optimizer blocks.
    /// This is the pre-existing Configure layout, now gated behind
    /// `wizard_mode == Full`.
    #[expect(
        clippy::similar_names,
        reason = "Related UI values retain the domain names used by their paired controls"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
    )]
    pub(super) fn render_full_configure(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let theme = state.app.ui_state.theme.clone();
        let room_eq = &state.app.measurement_state.room_eq_state;
        let release_channel = state.app.ui_state.release_channel;
        let has_phase_data = room_eq.has_phase_data();
        let has_multi_driver = room_eq.has_multi_driver();
        let stage = room_eq.autoeq_stage;

        // Build AutoEqConfig from our RoomEqOptimizerConfig
        let config = &room_eq.optimizer_config;
        let autoeq_config = AutoEqConfig {
            eq_design: EqDesignConfig {
                opt_mode: config.mode.to_code().to_string(),
                fir_taps: config.fir.taps,
                fir_phase: config.fir.phase.clone(),
                num_filters: config.num_filters,
                sample_rate: config.sample_rate as u32,
                min_db: config.min_db,
                max_db: config.max_db,
                min_q: config.min_q,
                max_q: config.max_q,
                min_freq: config.min_freq,
                max_freq: config.max_freq,
                peq_model: config.peq_model.clone(),
                spacing_weight: config.spacing_weight,
                min_spacing_oct: config.min_spacing_oct,
            },
            algorithm: AlgorithmConfig {
                algo: config.algorithm.clone(),
                population: config.population,
                maxeval: config.max_iter,
                bo_initial_samples: config.bo_initial_samples,
                bo_batch_size: config.bo_batch_size,
                bo_posterior_std_threshold: config.bo_posterior_std_threshold,
                bo_acquisition: config.bo_acquisition.clone(),
                bo_ehvi: config.bo_ehvi,
                de_f: config.de_f,
                de_cr: config.de_cr,
                strategy: config.strategy.clone(),
                adaptive_weight_f: config.adaptive_weight_f,
                adaptive_weight_cr: config.adaptive_weight_cr,
                refine: config.refine,
                local_algo: config.local_algo.clone(),
                smooth: config.smooth,
                smooth_n: config.smooth_n,
                tolerance: config.tolerance,
                atolerance: config.atolerance,
                psychoacoustic: config.psychoacoustic,
                asymmetric_loss: config.asymmetric_loss,
            },
            goals: GoalsConfig {
                loss_type: config.loss_type.clone(),
                target_curve: config.target_curve.clone(),
                system_type: config.system_type.clone(),
            },
            room_correction: RoomCorrectionConfig {
                use_target_tilt: config.target_response.enabled,
                tilt_type: config.target_response.shape.clone(),
                tilt_slope: config.target_response.slope_db_per_octave,
                tilt_reference_freq: config.target_response.reference_freq,
                tilt_bass_shelf_db: config.target_response.bass_shelf_db,
                tilt_bass_shelf_freq: config.target_response.bass_shelf_freq,

                use_excursion_protection: config.excursion_protection.enabled,
                excursion_auto_detect_f3: config.excursion_protection.auto_detect_f3,
                excursion_manual_f3: config.excursion_protection.manual_f3_hz,
                excursion_filter_order: config.excursion_protection.filter_order,
                excursion_filter_type: config.excursion_protection.filter_type.clone(),
                excursion_margin_octaves: config.excursion_protection.margin_octaves,

                use_schroeder_split: config.schroeder_split.enabled,
                schroeder_freq: config.schroeder_split.schroeder_freq,
                schroeder_low_max_q: config.schroeder_split.low_freq_max_q,
                schroeder_low_allow_boost: config.schroeder_split.low_freq_allow_boost,
                schroeder_high_max_q: config.schroeder_split.high_freq_max_q,
                schroeder_high_shelving_only: config.schroeder_split.high_freq_shelving_only,
                schroeder_low_max_db: config.schroeder_split.low_freq_max_db,

                use_sub_config: config.sub_config.enabled,
                sub_num_filters: config.sub_config.num_filters,
                sub_max_db: config.sub_config.max_db,
                sub_min_db: config.sub_config.min_db,
                sub_min_q: config.sub_config.min_q,
                sub_max_q: config.sub_config.max_q,
                use_channel_matching: config.channel_matching.enabled,
                channel_matching_threshold_db: config.channel_matching.threshold_db,
                channel_matching_max_filters: config.channel_matching.max_filters,
            },
            v2: V2Config {
                allow_delay: config.allow_delay,
                seed_enabled: config.seed.is_some(),
                seed: config.seed.unwrap_or(42),
                vog_enabled: config.vog.enabled,
                vog_reference_channel: config.vog.reference_channel.clone(),
                broadband_target_matching: config.target_response.broadband_precorrection,
                mixed_crossover_freq: config.mixed_config.crossover_freq,
                mixed_crossover_type: config.mixed_config.crossover_type.clone(),
                mixed_fir_band: config.mixed_config.fir_band.clone(),
            },
            system_optimization: SystemOptimizationConfig {
                use_phase_alignment: config.phase_alignment.enabled,
                phase_min_freq: config.phase_alignment.min_freq,
                phase_max_freq: config.phase_alignment.max_freq,
                phase_optimize_polarity: config.phase_alignment.optimize_polarity,
                phase_max_delay_ms: config.phase_alignment.max_delay_ms,

                use_multi_seat: config.multi_seat.enabled,
                multi_seat_strategy: config.multi_seat.strategy.clone(),
                multi_seat_primary_seat: config.multi_seat.primary_seat,
                multi_seat_max_deviation_db: config.multi_seat.max_deviation_db,

                use_multi_measurement: config.multi_measurement.enabled,
                multi_measurement_strategy: config.multi_measurement.strategy.clone(),
                multi_measurement_variance_lambda: config.multi_measurement.variance_lambda,
                multi_measurement_weights: config.multi_measurement.weights.clone(),
                multi_measurement_labels: {
                    let max_count = room_eq
                        .multi_position_counts
                        .iter()
                        .map(|(_, c)| *c)
                        .max()
                        .unwrap_or(0);
                    (0..max_count)
                        .map(|i| format!("Position {}", i + 1))
                        .collect()
                },
            },
        };

        // Build AutoEqFormUiState from our dropdowns
        let autoeq_ui_state = AutoEqFormUiState {
            stage: room_eq.autoeq_stage,
            detail_level: room_eq.detail_level,
            selected_preset: Some(room_eq.selected_preset.clone()),
            opt_mode_open: room_eq.dropdowns.opt_mode_open,
            fir_phase_open: room_eq.dropdowns.fir_phase_open,
            algo_open: room_eq.dropdowns.algorithm_open,
            peq_model_open: room_eq.dropdowns.peq_model_open,
            strategy_open: room_eq.dropdowns.strategy_open,
            local_algo_open: room_eq.dropdowns.local_algo_open,
            bo_acquisition_open: room_eq.dropdowns.bo_acquisition_open,
            loss_type_open: room_eq.dropdowns.loss_type_open,
            target_curve_open: room_eq.dropdowns.target_curve_open,
            system_type_open: room_eq.dropdowns.system_type_open,
            tilt_type_open: room_eq.dropdowns.tilt_type_open,
            excursion_filter_type_open: room_eq.dropdowns.excursion_filter_type_open,
            multi_seat_strategy_open: room_eq.dropdowns.multi_seat_strategy_open,
            mixed_crossover_type_open: room_eq.dropdowns.mixed_crossover_type_open,
            mixed_fir_band_open: room_eq.dropdowns.mixed_fir_band_open,
            vog_reference_channel_open: room_eq.dropdowns.vog_reference_channel_open,
            multi_measurement_strategy_open: room_eq.dropdowns.multi_measurement_strategy_open,
            focused_block: None,
            ..Default::default()
        };

        // Compute available modes: if no phase data, only IIR
        let available_modes: Vec<String> = if has_phase_data {
            RoomEqOptimizationMode::available(release_channel)
                .iter()
                .map(|m| m.to_code().to_string())
                .collect()
        } else {
            vec!["iir".to_string()]
        };

        let window_width = state.app.ui_state.window_width;

        // Build the AutoEQ form — Full Wizard shows everything.
        let autoeq_form = AutoEqForm::new("room-eq-optimizer-form")
            .language(state.app.ui_state.language)
            .layout_mode(AutoEqLayoutMode::Default)
            .available_width(window_width)
            .config(autoeq_config)
            .ui_state(autoeq_ui_state)
            .show_goals(false)
            .show_optimization_tuning(true)
            .hide_de_params(false)
            .hide_smoothing(false)
            .hide_spacing(false)
            .hide_tolerance(false)
            .hide_sample_rate(false)
            .hide_phase_alignment(false)
            .hide_scenario_a_text(true)
            .hide_multi_measurement(!room_eq.has_multiple_measurements())
            .allowed_opt_modes(available_modes)
            .on_opt_mode_change({
                let state = self.state.clone();
                move |mode, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .mode = RoomEqOptimizationMode::from_code(mode);
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .opt_mode_open = false;
                        cx.notify();
                    });
                }
            })
            .on_opt_mode_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .opt_mode_open = open;
                        cx.notify();
                    });
                }
            })
            .on_fir_taps_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .fir
                            .taps = value;
                        cx.notify();
                    });
                }
            })
            .on_fir_phase_change({
                let state = self.state.clone();
                move |phase, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .fir
                            .phase = phase.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .fir_phase_open = false;
                        cx.notify();
                    });
                }
            })
            .on_fir_phase_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .fir_phase_open = open;
                        cx.notify();
                    });
                }
            })
            .on_algo_change({
                let state = self.state.clone();
                move |algo, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .algorithm = algo.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .algorithm_open = false;
                        cx.notify();
                    });
                }
            })
            .on_algo_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .algorithm_open = open;
                        cx.notify();
                    });
                }
            })
            .on_peq_model_change({
                let state = self.state.clone();
                move |model, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .peq_model = model.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .peq_model_open = false;
                        cx.notify();
                    });
                }
            })
            .on_peq_model_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .peq_model_open = open;
                        cx.notify();
                    });
                }
            })
            .on_num_filters_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .num_filters = value;
                        cx.notify();
                    });
                }
            })
            .on_sample_rate_change({
                let state = self.state.clone();
                move |raw, _window, cx| {
                    use sotf_audio_player::room_eq_types::{next_sample_rate, prev_sample_rate};
                    state.update(cx, |state, cx| {
                        let current = state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .sample_rate;
                        let snapped = match raw.partial_cmp(&current) {
                            Some(std::cmp::Ordering::Greater) => next_sample_rate(current),
                            Some(std::cmp::Ordering::Less) => prev_sample_rate(current),
                            _ => current,
                        };
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .sample_rate = snapped;
                        cx.notify();
                    });
                }
            })
            .on_min_q_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .min_q = value;
                        cx.notify();
                    });
                }
            })
            .on_max_q_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .max_q = value;
                        cx.notify();
                    });
                }
            })
            .on_min_db_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .min_db = value;
                        cx.notify();
                    });
                }
            })
            .on_max_db_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .max_db = value;
                        cx.notify();
                    });
                }
            })
            .on_min_freq_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .min_freq = value;
                        cx.notify();
                    });
                }
            })
            .on_max_freq_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .max_freq = value;
                        cx.notify();
                    });
                }
            })
            .on_maxeval_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .max_iter = value;
                        cx.notify();
                    });
                }
            })
            .on_population_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .population = value;
                        cx.notify();
                    });
                }
            })
            .on_bo_initial_samples_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .bo_initial_samples = value;
                        cx.notify();
                    });
                }
            })
            .on_bo_batch_size_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .bo_batch_size = value;
                        cx.notify();
                    });
                }
            })
            .on_bo_posterior_std_threshold_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .bo_posterior_std_threshold = value;
                        cx.notify();
                    });
                }
            })
            .on_bo_acquisition_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .bo_acquisition = value.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .bo_acquisition_open = false;
                        cx.notify();
                    });
                }
            })
            .on_bo_acquisition_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .bo_acquisition_open = open;
                        cx.notify();
                    });
                }
            })
            .on_bo_ehvi_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .bo_ehvi = value;
                        cx.notify();
                    });
                }
            })
            .on_tolerance_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .tolerance = value;
                        cx.notify();
                    });
                }
            })
            .on_atolerance_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .atolerance = value;
                        cx.notify();
                    });
                }
            })
            .on_de_f_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .de_f = value;
                        cx.notify();
                    });
                }
            })
            .on_de_cr_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .de_cr = value;
                        cx.notify();
                    });
                }
            })
            .on_strategy_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .strategy = value.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .strategy_open = false;
                        cx.notify();
                    });
                }
            })
            .on_strategy_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .strategy_open = open;
                        cx.notify();
                    });
                }
            })
            .on_adaptive_weight_f_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .adaptive_weight_f = value;
                        cx.notify();
                    });
                }
            })
            .on_adaptive_weight_cr_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .adaptive_weight_cr = value;
                        cx.notify();
                    });
                }
            })
            .on_spacing_weight_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .spacing_weight = value;
                        cx.notify();
                    });
                }
            })
            .on_min_spacing_oct_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .min_spacing_oct = value;
                        cx.notify();
                    });
                }
            })
            .on_refine_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .refine = value;
                        cx.notify();
                    });
                }
            })
            .on_local_algo_change({
                let state = self.state.clone();
                move |algo, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .local_algo = algo.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .local_algo_open = false;
                        cx.notify();
                    });
                }
            })
            .on_local_algo_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .local_algo_open = open;
                        cx.notify();
                    });
                }
            })
            .on_psychoacoustic_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        let cfg = &mut state.app.measurement_state.room_eq_state.optimizer_config;
                        cfg.psychoacoustic = value;
                        if value {
                            cfg.smooth = false;
                        }
                        cx.notify();
                    });
                }
            })
            .on_smooth_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        let cfg = &mut state.app.measurement_state.room_eq_state.optimizer_config;
                        cfg.smooth = value;
                        if value {
                            cfg.psychoacoustic = false;
                        }
                        cx.notify();
                    });
                }
            })
            .on_smooth_n_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .smooth_n = value;
                        cx.notify();
                    });
                }
            })
            .on_asymmetric_loss_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .asymmetric_loss = value;
                        cx.notify();
                    });
                }
            })
            .on_loss_type_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .loss_type = value.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .loss_type_open = false;
                        cx.notify();
                    });
                }
            })
            .on_loss_type_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .loss_type_open = open;
                        cx.notify();
                    });
                }
            })
            .on_target_curve_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_curve = value.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .target_curve_open = false;

                        // Open custom target curve modal when "custom" is selected
                        if value == "custom" {
                            state
                                .app
                                .measurement_state
                                .room_eq_state
                                .dropdowns
                                .custom_target_modal_open = true;
                        }
                        cx.notify();
                    });
                }
            })
            .on_target_curve_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .target_curve_open = open;
                        cx.notify();
                    });
                }
            })
            .on_edit_custom_target({
                let state = self.state.clone();
                move |_window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .custom_target_modal_open = true;
                        cx.notify();
                    });
                }
            })
            .on_system_type_change({
                let state = self.state.clone();
                move |value, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .system_type = value.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .system_type_open = false;
                        cx.notify();
                    });
                }
            })
            .on_system_type_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .system_type_open = open;
                        cx.notify();
                    });
                }
            })
            // Target Response
            .on_use_target_tilt_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_tilt_type_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .shape = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .tilt_type_open = false;
                        cx.notify();
                    });
                }
            })
            .on_tilt_type_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .tilt_type_open = open;
                        cx.notify();
                    });
                }
            })
            .on_tilt_slope_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .slope_db_per_octave = v;
                        cx.notify();
                    });
                }
            })
            .on_tilt_reference_freq_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .reference_freq = v;
                        cx.notify();
                    });
                }
            })
            .on_tilt_bass_shelf_db_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .bass_shelf_db = v;
                        cx.notify();
                    });
                }
            })
            .on_tilt_bass_shelf_freq_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .bass_shelf_freq = v;
                        cx.notify();
                    });
                }
            })
            // Excursion Protection
            .on_use_excursion_protection_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .excursion_protection
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_excursion_auto_detect_f3_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .excursion_protection
                            .auto_detect_f3 = v;
                        cx.notify();
                    });
                }
            })
            .on_excursion_manual_f3_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .excursion_protection
                            .manual_f3_hz = v;
                        cx.notify();
                    });
                }
            })
            .on_excursion_filter_order_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .excursion_protection
                            .filter_order = v;
                        cx.notify();
                    });
                }
            })
            .on_excursion_filter_type_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .excursion_protection
                            .filter_type = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .excursion_filter_type_open = false;
                        cx.notify();
                    });
                }
            })
            .on_excursion_filter_type_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .excursion_filter_type_open = open;
                        cx.notify();
                    });
                }
            })
            .on_excursion_margin_octaves_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .excursion_protection
                            .margin_octaves = v;
                        cx.notify();
                    });
                }
            })
            // Schroeder Split
            .on_use_schroeder_split_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .schroeder_split
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_schroeder_freq_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .schroeder_split
                            .schroeder_freq = v;
                        cx.notify();
                    });
                }
            })
            .on_schroeder_low_max_q_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .schroeder_split
                            .low_freq_max_q = v;
                        cx.notify();
                    });
                }
            })
            .on_schroeder_low_allow_boost_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .schroeder_split
                            .low_freq_allow_boost = v;
                        cx.notify();
                    });
                }
            })
            .on_schroeder_high_max_q_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .schroeder_split
                            .high_freq_max_q = v;
                        cx.notify();
                    });
                }
            })
            .on_schroeder_high_shelving_only_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .schroeder_split
                            .high_freq_shelving_only = v;
                        cx.notify();
                    });
                }
            })
            // Phase Alignment
            .on_use_phase_alignment_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .phase_alignment
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_phase_min_freq_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .phase_alignment
                            .min_freq = v;
                        cx.notify();
                    });
                }
            })
            .on_phase_max_freq_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .phase_alignment
                            .max_freq = v;
                        cx.notify();
                    });
                }
            })
            .on_phase_optimize_polarity_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .phase_alignment
                            .optimize_polarity = v;
                        cx.notify();
                    });
                }
            })
            .on_phase_max_delay_ms_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .phase_alignment
                            .max_delay_ms = v;
                        cx.notify();
                    });
                }
            })
            // Multi-Seat
            .on_use_multi_seat_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_seat
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_multi_seat_strategy_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_seat
                            .strategy = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .multi_seat_strategy_open = false;
                        cx.notify();
                    });
                }
            })
            .on_multi_seat_strategy_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .multi_seat_strategy_open = open;
                        cx.notify();
                    });
                }
            })
            .on_multi_seat_primary_seat_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_seat
                            .primary_seat = v;
                        cx.notify();
                    });
                }
            })
            .on_multi_seat_max_deviation_db_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_seat
                            .max_deviation_db = v;
                        cx.notify();
                    });
                }
            })
            // Multi-Measurement
            .on_use_multi_measurement_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_measurement
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_multi_measurement_strategy_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_measurement
                            .strategy = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .multi_measurement_strategy_open = false;
                        cx.notify();
                    });
                }
            })
            .on_multi_measurement_strategy_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .multi_measurement_strategy_open = open;
                        cx.notify();
                    });
                }
            })
            .on_multi_measurement_variance_lambda_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_measurement
                            .variance_lambda = v;
                        cx.notify();
                    });
                }
            })
            .on_multi_measurement_weight_change({
                let state = self.state.clone();
                move |idx, v, _window, cx| {
                    state.update(cx, |state, cx| {
                        let weights = &mut state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .multi_measurement
                            .weights;
                        if idx < weights.len() {
                            weights[idx] = v;
                        }
                        cx.notify();
                    });
                }
            })
            // v2 features
            .on_allow_delay_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .allow_delay = v;
                        cx.notify();
                    });
                }
            })
            .on_seed_enabled_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        let config =
                            &mut state.app.measurement_state.room_eq_state.optimizer_config;
                        if v {
                            config.seed = Some(config.seed.unwrap_or(42));
                        } else {
                            config.seed = None;
                        }
                        cx.notify();
                    });
                }
            })
            .on_seed_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .seed = Some(v as u64);
                        cx.notify();
                    });
                }
            })
            .on_vog_enabled_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .vog
                            .enabled = v;
                        cx.notify();
                    });
                }
            })
            .on_vog_reference_channel_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .vog
                            .reference_channel = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .vog_reference_channel_open = false;
                        cx.notify();
                    });
                }
            })
            .on_vog_reference_channel_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .vog_reference_channel_open = open;
                        cx.notify();
                    });
                }
            })
            .on_broadband_target_matching_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .target_response
                            .broadband_precorrection = v;
                        cx.notify();
                    });
                }
            })
            .on_mixed_crossover_freq_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .mixed_config
                            .crossover_freq = v;
                        cx.notify();
                    });
                }
            })
            .on_mixed_crossover_type_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .mixed_config
                            .crossover_type = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .mixed_crossover_type_open = false;
                        cx.notify();
                    });
                }
            })
            .on_mixed_crossover_type_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .mixed_crossover_type_open = open;
                        cx.notify();
                    });
                }
            })
            .on_mixed_fir_band_change({
                let state = self.state.clone();
                move |v, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .mixed_config
                            .fir_band = v.to_string();
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .mixed_fir_band_open = false;
                        cx.notify();
                    });
                }
            })
            .on_mixed_fir_band_toggle({
                let state = self.state.clone();
                move |open, _window, cx| {
                    state.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .dropdowns
                            .mixed_fir_band_open = open;
                        cx.notify();
                    });
                }
            })
            .on_stage_change({
                let state = self.state.clone();
                move |stage, _window, cx| {
                    state.update(cx, |state, cx| {
                        state.app.measurement_state.room_eq_state.autoeq_stage = stage;
                        cx.notify();
                    });
                }
            })
            .on_detail_level_change({
                let state = self.state.clone();
                move |level, _window, cx| {
                    use sotf_audio_player::autoeq::DetailLevel;
                    state.update(cx, |state, cx| {
                        state.app.measurement_state.room_eq_state.detail_level = match level {
                            "intermediate" => DetailLevel::Intermediate,
                            "expert" => DetailLevel::Expert,
                            _ => DetailLevel::Simple,
                        };
                        cx.notify();
                    });
                }
            })
            .on_preset_change({
                let state = self.state.clone();
                move |preset_id, _window, cx| {
                    use sotf_audio_player::autoeq::{DetailLevel, EqWorkflow, find_preset};
                    state.update(cx, |state, cx| {
                        let req = &mut state.app.measurement_state.room_eq_state;
                        req.selected_preset = preset_id.to_string();
                        if let Some(preset) = find_preset(EqWorkflow::RoomEq, preset_id) {
                            if preset.is_custom() {
                                req.detail_level = DetailLevel::Expert;
                            } else if let Some(params) = preset.apply() {
                                let c = &mut req.optimizer_config;
                                c.num_filters = params.num_filters;
                                c.min_freq = params.min_freq;
                                c.max_freq = params.max_freq;
                                c.min_db = params.min_db;
                                c.max_db = params.max_db;
                                c.min_q = params.min_q;
                                c.max_q = params.max_q;
                                c.peq_model = params.peq_model;
                                c.population = params.population;
                                c.max_iter = params.maxeval;
                                c.bo_initial_samples = params.bo_initial_samples;
                                c.bo_batch_size = params.bo_batch_size;
                                c.bo_posterior_std_threshold = params.bo_posterior_std_threshold;
                                c.bo_acquisition.clone_from(&params.bo_acquisition);
                                c.bo_ehvi = params.bo_ehvi;
                                c.refine = params.refine;
                            }
                        }
                        cx.notify();
                    });
                }
            })
            .on_preset_toggle({
                let state = self.state.clone();
                move |_open, _window, cx| {
                    state.update(cx, |state, cx| {
                        cx.notify();
                        let _ = state;
                    });
                }
            });

        // Build compact mode selector buttons (75px each)
        let current_mode = room_eq.optimizer_config.mode;
        let _mode_selector = {
            let modes: Vec<RoomEqOptimizationMode> = if has_phase_data {
                RoomEqOptimizationMode::available(release_channel)
            } else {
                vec![RoomEqOptimizationMode::Iir]
            };

            HStack::new()
                .spacing(StackSpacing::Xs)
                .children(modes.iter().map(|mode| {
                    let is_selected = current_mode == *mode;
                    let mode_val = *mode;
                    let short_name = match mode_val {
                        RoomEqOptimizationMode::Iir => "IIR",
                        RoomEqOptimizationMode::Fir => "FIR",
                        RoomEqOptimizationMode::Mixed => translations.autoeq_form.mixed,
                        RoomEqOptimizationMode::MixedPhase => translations.autoeq_form.mixed_phase,
                    };

                    Button::new(
                        SharedString::from(format!("cfg-select-mode-{mode:?}")),
                        short_name,
                    )
                    .variant(if is_selected {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .build()
                    // intentional: .w() is a Stateful Div method, not on Button itself —
                    // keep .build() so the segmented-button mode-selector width applies.
                    .w(px(75.0))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |view, _, _, cx| {
                            view.state.update(cx, |state, _| {
                                state
                                    .app
                                    .measurement_state
                                    .room_eq_state
                                    .optimizer_config
                                    .mode = mode_val;
                            });
                            cx.notify();
                        }),
                    )
                    .into_any_element()
                }))
        };

        // Speed preset row: moves only the work knobs (iteration
        // budget, population, per-channel time budget) so a slow
        // machine can bound optimization time up front (#222).
        let workflow_text =
            crate::app::i18n::WorkflowTranslations::for_language(state.app.ui_state.language);
        let speed_selector = {
            use sotf_audio_player::room_eq_types::{
                OptimizationSpeedPreset, apply_speed_preset, detect_speed_preset,
            };
            let current_preset = detect_speed_preset(&room_eq.optimizer_config);
            HStack::new()
                .spacing(StackSpacing::Xs)
                .child(
                    Text::new(workflow_text.speed_preset)
                        .size(TextSize::Sm)
                        .color(theme.text_primary),
                )
                .children(OptimizationSpeedPreset::ALL.iter().map(|preset| {
                    let is_selected = current_preset == Some(*preset);
                    let preset_val = *preset;
                    let label = match preset_val {
                        OptimizationSpeedPreset::Fast => workflow_text.speed_fast,
                        OptimizationSpeedPreset::Balanced => workflow_text.speed_balanced,
                        OptimizationSpeedPreset::Thorough => workflow_text.speed_thorough,
                    };
                    Button::new(
                        SharedString::from(format!("cfg-speed-{}", preset_val.code())),
                        label,
                    )
                    .variant(if is_selected {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .build()
                    // intentional: uniform fixed width across speed-preset buttons
                    .w(px(90.0))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |view, _, _, cx| {
                            view.state.update(cx, |state, _| {
                                apply_speed_preset(
                                    preset_val,
                                    &mut state.app.measurement_state.room_eq_state.optimizer_config,
                                );
                            });
                            cx.notify();
                        }),
                    )
                    .into_any_element()
                }))
        };

        // Full Wizard: all parameters in two visual sections —
        // Acoustic (what to correct) and Optimizer (how to optimize).
        // The AutoEqForm renders them sequentially; we add section
        // dividers and force all params visible.
        let mut content = VStack::new()
            .spacing(StackSpacing::Md)
            .child(
                Text::new(translations.roomeq_full_configuration)
                    .weight(TextWeight::Bold)
                    .size(TextSize::Md),
            )
            .child(speed_selector)
            // Early export warning (sotf#192): say before the run,
            // not at export time after it, that routed
            // multichannel results only fit some formats.
            .when(room_eq.channel_measurements.len() > 2, |stack| {
                stack.child(
                    Text::new(workflow_text.export_limited_hint)
                        .size(TextSize::Xs)
                        .color(theme.warning),
                )
            })
            .child(autoeq_form);

        // Only show channel configuration for multi-driver measurements
        if has_multi_driver && matches!(stage, AutoEqStage::Timing | AutoEqStage::Review) {
            content = content.child(
                Card::new()
                    .background(theme.surface)
                    .header_background(theme.background_secondary)
                    .border(theme.border)
                    .header(
                        Text::new(translations.roomeq_channel_configuration)
                            .color(theme.text_primary)
                            .weight(TextWeight::Semibold),
                    )
                    .content(self.render_channel_config_list(stage == AutoEqStage::Review, cx)),
            );
        }

        if matches!(stage, AutoEqStage::Timing | AutoEqStage::Review) {
            content = content
                .child(self.render_epa_temporal_masking_card(stage == AutoEqStage::Review, cx));
        }

        content.child(self.render_room_eq_validation_summary(cx))
    }

    /// Render the EPA Temporal Masking configuration card.
    ///
    /// Surfaces the most actionable knobs from
    /// [`sotf_audio_player::room_eq_types::EpaTemporalMaskingConfig`]:
    /// enable / weight / profile for modal masking, plus enable / weight for
    /// FIR IR masking. The remaining pre/post window numerics stay at their
    /// autoeq defaults (3 ms / 120 ms) unless a future iteration wires
    /// dedicated numeric editors. The full-detail Step-3 form is already
    /// dense, so the card keeps its inputs as cycling buttons.
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        reason = "Display values deliberately quantize bounded coordinates, choices, and progress ratios"
    )]
    pub(super) fn render_epa_temporal_masking_card(
        &self,
        read_only: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const WEIGHT_CHOICES: &[f64] = &[0.0, 0.05, 0.1, 0.15, 0.2, 0.3, 0.5];

        use sotf_audio_player::room_eq_types::{EpaTemporalMaskingConfig, EpaTemporalProfile};
        let state = self.state.read(cx);
        let d = Ds::from_cx(cx);
        let theme = state.app.ui_state.theme.clone();
        let text = RoomEqReportTranslations::for_language(state.app.ui_state.language);
        let workflow_text =
            crate::app::i18n::RoomEqWorkflowTranslations::for_language(state.app.ui_state.language);
        let cfg = state
            .app
            .measurement_state
            .room_eq_state
            .optimizer_config
            .epa_temporal_masking
            .clone();
        let _ = state;

        // Snap then step on the WEIGHT_CHOICES table, clamping at both ends
        // so dialing down from the default doesn't wrap to the maximum.
        // Imported configs with weights outside the table snap to the
        // nearest entry on the first step.
        let step_weight = |current: f64, delta: i32| -> f64 {
            let idx = WEIGHT_CHOICES
                .iter()
                .position(|w| *w >= current - 1e-9)
                .unwrap_or(WEIGHT_CHOICES.len() - 1);
            let next = (idx as i32 + delta).clamp(0, WEIGHT_CHOICES.len() as i32 - 1) as usize;
            WEIGHT_CHOICES[next]
        };

        let toggle_btn = |id: &'static str, label: String, active: bool| -> AnyElement {
            Button::new(SharedString::from(id), label)
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .size(ButtonSize::Xs)
                .theme(theme.to_button_theme())
                .build()
                .into_any_element()
        };

        let header = HStack::new()
            .spacing(StackSpacing::Md)
            .child(
                Text::new(text.epa_temporal_masking)
                    .color(theme.text_primary)
                    .weight(TextWeight::Semibold),
            )
            .child(Text::caption(if cfg.differs_from_default() {
                "(custom)"
            } else {
                "(defaults)"
            }));

        let enabled = cfg.enabled;
        let weight = cfg.weight;
        let profile = cfg.profile;
        let ir_enabled = cfg.ir_enabled;
        let ir_weight = cfg.ir_weight;

        if read_only {
            let labels = crate::app::i18n::AutoEqStageTranslations::for_language(
                self.state.read(cx).app.ui_state.language,
            );
            return Card::new()
                .header(header)
                .content(
                    VStack::new()
                        .spacing(StackSpacing::Sm)
                        .child(Text::body(format!(
                            "{}: {} · {} · {}",
                            text.modal,
                            if enabled {
                                labels.enabled
                            } else {
                                labels.disabled
                            },
                            weight,
                            profile.as_str()
                        )))
                        .child(Text::body(format!(
                            "{}: {} · {}",
                            text.fir_ir,
                            if ir_enabled {
                                labels.enabled
                            } else {
                                labels.disabled
                            },
                            ir_weight
                        ))),
                )
                .into_any_element();
        }

        let row_modal = HStack::new()
            .spacing(StackSpacing::Md)
            .child(
                Text::new(text.modal)
                    .size(TextSize::Xs)
                    .color(theme.text_secondary),
            )
            .child({
                let state_entity = self.state.clone();
                let mut btn = toggle_btn(
                    "epa-tm-enable",
                    if enabled { "On" } else { "Off" }.to_string(),
                    enabled,
                );
                btn = div()
                    .id("epa-tm-enable-wrap")
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        state_entity.update(cx, |state, cx| {
                            let c = &mut state
                                .app
                                .measurement_state
                                .room_eq_state
                                .optimizer_config
                                .epa_temporal_masking;
                            c.enabled = !c.enabled;
                            cx.notify();
                        });
                    })
                    .child(btn)
                    .into_any_element();
                btn
            })
            .child(render_weight_stepper(
                "epa-tm-weight",
                weight,
                self.state.clone(),
                step_weight,
                |c| c.weight,
                |c, w| c.weight = w,
                theme.clone(),
            ))
            .child({
                let state_entity = self.state.clone();
                div()
                    .id("epa-tm-profile")
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        state_entity.update(cx, |state, cx| {
                            let c = &mut state
                                .app
                                .measurement_state
                                .room_eq_state
                                .optimizer_config
                                .epa_temporal_masking;
                            let all = EpaTemporalProfile::all();
                            let idx = all.iter().position(|p| *p == c.profile).unwrap_or(0);
                            c.profile = all[(idx + 1) % all.len()];
                            cx.notify();
                        });
                    })
                    .child(
                        Button::new(
                            SharedString::from("epa-tm-profile-btn"),
                            format!("Profile: {}", profile.as_str()),
                        )
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Xs)
                        .theme(theme.to_button_theme())
                        .build(),
                    )
                    .into_any_element()
            });

        let row_ir = HStack::new()
            .spacing(StackSpacing::Md)
            .child(
                Text::new(text.fir_ir)
                    .size(TextSize::Xs)
                    .color(theme.text_secondary),
            )
            .child({
                let state_entity = self.state.clone();
                div()
                    .id("epa-tm-ir-enable-wrap")
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        state_entity.update(cx, |state, cx| {
                            let c = &mut state
                                .app
                                .measurement_state
                                .room_eq_state
                                .optimizer_config
                                .epa_temporal_masking;
                            c.ir_enabled = !c.ir_enabled;
                            cx.notify();
                        });
                    })
                    .child(toggle_btn(
                        "epa-tm-ir-enable",
                        if ir_enabled { "On" } else { "Off" }.to_string(),
                        ir_enabled,
                    ))
                    .into_any_element()
            })
            .child(render_weight_stepper(
                "epa-tm-ir-weight",
                ir_weight,
                self.state.clone(),
                step_weight,
                |c| c.ir_weight,
                |c, w| c.ir_weight = w,
                theme.clone(),
            ));

        let reset_btn = {
            let state_entity = self.state.clone();
            div()
                .id("epa-tm-reset")
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    state_entity.update(cx, |state, cx| {
                        state
                            .app
                            .measurement_state
                            .room_eq_state
                            .optimizer_config
                            .epa_temporal_masking = EpaTemporalMaskingConfig::default();
                        cx.notify();
                    });
                })
                .child(
                    Button::new(
                        SharedString::from("epa-tm-reset-btn"),
                        workflow_text.reset_to_defaults,
                    )
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Xs)
                    .theme(theme.to_button_theme())
                    .build(),
                )
                .into_any_element()
        };

        let _ = d;
        Card::new()
            .background(theme.surface)
            .header_background(theme.background_secondary)
            .border(theme.border)
            .header(header)
            .content(
                VStack::new()
                    .spacing(StackSpacing::Sm)
                    .child(row_modal)
                    .child(row_ir)
                    .child(reset_btn),
            )
            .into_any_element()
    }

    /// Render slope recommendation based on L and R channel measurements.
    /// Shows computed slope and recommended range.
    #[allow(
        dead_code,
        reason = "UI hooks and feature-gated state are retained across application configurations"
    )]
    pub(super) fn render_slope_recommendation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let room_eq = &state.app.measurement_state.room_eq_state;

        let Some((slope, rec_min, rec_max)) = room_eq.compute_lr_slope() else {
            return div().into_any_element();
        };

        let slope_text = format!("Current slope: {slope:.2} dB/oct");
        let rec_text = format!("Slope recommendation: [{rec_min:.2}, {rec_max:.2}] dB/oct");

        VStack::new()
            .spacing(StackSpacing::Xs)
            .child(
                Text::new(slope_text.clone())
                    .size(TextSize::Sm)
                    .color(theme.text_primary),
            )
            .child(
                Text::new(rec_text.clone())
                    .size(TextSize::Sm)
                    .color(theme.text_secondary),
            )
            .into_any_element()
    }

    /// Render validation summary based on current config
    pub(super) fn render_room_eq_validation_summary(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let theme = state.app.ui_state.theme.clone();
        let validation = state.app.measurement_state.room_eq_state.validate();

        if validation.is_valid && validation.warnings.is_empty() {
            return div().into_any_element();
        }

        let mut content = VStack::new().spacing(StackSpacing::Xs);

        for error in &validation.errors {
            content = content.child(
                HStack::new()
                    .spacing(StackSpacing::Xs)
                    .align(gpui_ui_kit::stack::StackAlign::Start)
                    .width(gpui_ui_kit::stack::StackSize::Full)
                    .child(Text::new("!").color(theme.error).weight(TextWeight::Bold))
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(error.clone())
                                .size(TextSize::Xs)
                                .color(theme.error),
                        ),
                    ),
            );
        }

        for warning in &validation.warnings {
            content = content.child(
                HStack::new()
                    .spacing(StackSpacing::Xs)
                    .align(gpui_ui_kit::stack::StackAlign::Start)
                    .width(gpui_ui_kit::stack::StackSize::Full)
                    .child(Text::new("?").color(theme.warning).weight(TextWeight::Bold))
                    .child(
                        div().flex_1().min_w_0().child(
                            Text::new(warning.clone())
                                .size(TextSize::Xs)
                                .color(theme.warning),
                        ),
                    ),
            );
        }

        Card::new()
            .background(theme.surface)
            .header_background(theme.background_secondary)
            .border(if validation.is_valid {
                theme.warning
            } else {
                theme.error
            })
            .header(
                Text::new(translations.roomeq_configuration_check)
                    .color(theme.text_primary)
                    .weight(TextWeight::Semibold),
            )
            .content(content)
            .into_any_element()
    }

    /// Render the list of channel configurations
    #[expect(
        clippy::cast_precision_loss,
        reason = "UI controls and graph coordinates use approximate floating-point parameter values"
    )]
    pub(super) fn render_channel_config_list(
        &self,
        read_only: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let d = Ds::from_cx(cx);
        let state = self.state.read(cx);
        let theme = state.app.ui_state.theme.clone();
        let text = RoomEqReportTranslations::for_language(state.app.ui_state.language);
        let workflow_text =
            crate::app::i18n::RoomEqWorkflowTranslations::for_language(state.app.ui_state.language);
        let speaker_configs = state
            .app
            .measurement_state
            .room_eq_state
            .speaker_configs
            .clone();
        // Read the optimizer's active sample rate so the linear-phase
        // crossover latency readout matches the project — falls back to
        // 48 kHz only when the config is unset.
        let sample_rate_hz = state
            .app
            .measurement_state
            .room_eq_state
            .optimizer_config
            .sample_rate
            .max(1) as f64;

        if speaker_configs.is_empty() {
            return VStack::new()
                .spacing(StackSpacing::Sm)
                .child(Text::caption(workflow_text.no_channels_configured))
                .into_any_element();
        }

        let view = cx.entity().clone();

        // Collect rows before returning to avoid closure lifetime issues
        let rows: Vec<_> = speaker_configs
            .iter()
            .enumerate()
            .map(|(idx, config)| {
                if read_only {
                    let summary = VStack::new()
                        .spacing(StackSpacing::Xs)
                        .child(Text::label(config.channel_name.clone()))
                        .child(Text::body(config.driver_names.join(", ")))
                        .when(
                            config.config_type == crate::app::types::SpeakerConfigType::MultiDriver,
                            |summary| {
                                summary
                                    .child(Text::body(config.crossover_type.as_str()))
                                    .when(!config.crossover_freq_hints.is_empty(), |summary| {
                                        summary.child(Text::body(format!(
                                            "{} Hz",
                                            config
                                                .crossover_freq_hints
                                                .iter()
                                                .map(std::string::ToString::to_string)
                                                .collect::<Vec<_>>()
                                                .join(", ")
                                        )))
                                    })
                                    .when(
                                        matches!(
                                            config.crossover_type,
                                            crate::app::types::CrossoverType::LinearPhase
                                        ),
                                        |summary| {
                                            summary.child(Text::body(format!(
                                                "{} taps · {:.1} ms",
                                                config.linear_phase_fir_taps,
                                                config.linear_phase_fir_taps.saturating_sub(1)
                                                    as f64
                                                    / 2.0
                                                    / sample_rate_hz
                                                    * 1000.0
                                            )))
                                        },
                                    )
                            },
                        )
                        .into_any_element();
                    return dev_track!(
                        div().w_full().min_w_0().child(summary),
                        format!("roomeq.channel-summary.{idx}")
                    )
                    .into_any_element();
                }
                let controls = render_channel_config_row(
                    idx,
                    config,
                    text,
                    workflow_text,
                    &theme,
                    &view,
                    d,
                    sample_rate_hz,
                )
                .into_any_element();
                dev_track!(
                    div().w_full().min_w_0().child(controls),
                    format!("roomeq.channel-controls.{idx}")
                )
                .into_any_element()
            })
            .collect();

        VStack::new()
            .spacing(StackSpacing::Sm)
            .children(rows)
            .into_any_element()
    }

    /// Simple wizard — guided preset selector adapted to the speaker
    /// configuration detected from the loaded measurements.
    ///
    /// Shows a concise set of dropdowns (target distance, loss, processing
    /// mode, and optionally crossover + bass management for surround/sub
    /// setups). Each choice maps to specific `RoomEqOptimizerConfig`
    /// fields via `apply_simple_preset` at optimization time.
    /// Simple wizard — all options inside a single Card with descriptions
    /// below each dropdown, matching the agreed ASCII diagram layout.
    #[expect(
        clippy::too_many_lines,
        reason = "Keep the declarative layout and its interaction handlers together"
    )]
    pub(super) fn render_simple_configure(&self, cx: &mut Context<Self>) -> impl IntoElement {
        use sotf_audio_player::room_eq_types::{
            RoomEqEasyLayout, SimpleCrossoverChoice, SimpleLossChoice, SimpleProcessingChoice,
            SpeakerTier,
        };

        let state = self.state.read(cx);
        let translations = state.app.ui_state.translations.clone();
        let easy_translations =
            crate::i18n::RoomEqEasyTranslations::for_language(state.app.ui_state.language);
        let theme = state.app.ui_state.theme.clone();
        let room_eq = &state.app.measurement_state.room_eq_state;
        let preset = room_eq.simple_preset.clone();
        let easy_layout = room_eq.easy_layout;
        let channel_count = room_eq.channel_measurements.len();
        let has_multi_position = room_eq.has_multi_position_data;

        // Detect speaker tier: >4 channels = surround, has sub naming hints
        let has_sub = easy_layout.uses_bass_management();
        let is_surround = easy_layout == RoomEqEasyLayout::Surround51;

        // Build the dropdown rows. Each row is a label + current value +
        // cycle-on-click. We use a simple Button that cycles through the
        // options — no separate Dropdown widget needed for 2-4 options.
        let config_label = easy_translations.configuration_title(easy_layout, channel_count);

        let view = cx.entity().clone();
        let mut form = VStack::new().spacing(StackSpacing::Lg).child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(simple_dropdown_row(
                    cx,
                    &theme,
                    easy_translations.layout,
                    easy_layout.label(),
                    {
                        let view = view.clone();
                        move |cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    let room_eq = &mut state.app.measurement_state.room_eq_state;
                                    let next = room_eq.easy_layout.next();
                                    room_eq.easy_layout = next;
                                    next.configure_preset_defaults(&mut room_eq.simple_preset);
                                    room_eq.error_message = None;
                                });
                                cx.notify();
                            });
                        }
                    },
                ))
                .child(Text::caption(easy_translations.description(easy_layout)))
                .child(Text::caption(format!(
                    "{}: {}",
                    easy_translations.measured_roles,
                    easy_layout.expected_roles().join(", ")
                ))),
        );

        // --- Target distance + descriptions + customize ---
        form = form.child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(simple_dropdown_row(
                    cx,
                    &theme,
                    "Target distance",
                    preset.target.label(),
                    {
                        let view = view.clone();
                        move |cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    let p = &mut state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .simple_preset;
                                    p.target = match p.target {
                                        SpeakerTier::NearField => SpeakerTier::MidField,
                                        SpeakerTier::MidField => SpeakerTier::FarField,
                                        SpeakerTier::FarField => SpeakerTier::NearField,
                                    };
                                });
                                cx.notify();
                            });
                        }
                    },
                ))
                .child(
                    VStack::new()
                        .spacing(StackSpacing::Xs)
                        .child(Text::caption(translations.roomeq_near_field_desc))
                        .child(Text::caption(translations.roomeq_mid_field_desc))
                        .child(Text::caption(translations.roomeq_far_field_desc)),
                )
                .child(
                    HStack::new().child(
                        Button::new("open_target_modal", translations.roomeq_customize_target)
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Xs)
                            .theme(theme.to_button_theme())
                            .on_click_event(cx.listener(|view, _, _, cx| {
                                view.state.update(cx, |state, _| {
                                    state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .dropdowns
                                        .custom_target_modal_open = true;
                                });
                                cx.notify();
                            })),
                    ),
                ),
        );

        // --- Loss function + descriptions ---
        form = form.child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(simple_dropdown_row(
                    cx,
                    &theme,
                    translations.autoeq_form.parameters.loss_function,
                    preset.loss.label(),
                    {
                        let view = view.clone();
                        move |cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    let p = &mut state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .simple_preset;
                                    p.loss = match p.loss {
                                        SimpleLossChoice::Flat => SimpleLossChoice::Epa,
                                        SimpleLossChoice::Epa => SimpleLossChoice::Flat,
                                    };
                                });
                                cx.notify();
                            });
                        }
                    },
                ))
                .child(
                    VStack::new()
                        .spacing(StackSpacing::Xs)
                        .child(Text::caption(
                            translations.autoeq_form.sections.flat_loss_description,
                        ))
                        .child(Text::caption(
                            translations.autoeq_form.sections.epa_loss_description,
                        )),
                ),
        );

        // --- Processing + descriptions ---
        form = form.child(
            VStack::new()
                .spacing(StackSpacing::Xs)
                .child(simple_dropdown_row(
                    cx,
                    &theme,
                    translations.autoeq_form.sections.processing,
                    preset.processing.label(),
                    {
                        let view = view.clone();
                        move |cx| {
                            view.update(cx, |this, cx| {
                                this.state.update(cx, |state, _| {
                                    let p = &mut state
                                        .app
                                        .measurement_state
                                        .room_eq_state
                                        .simple_preset;
                                    p.processing = match p.processing {
                                        SimpleProcessingChoice::Iir => {
                                            SimpleProcessingChoice::MixedPhase
                                        }
                                        SimpleProcessingChoice::MixedPhase => {
                                            SimpleProcessingChoice::Iir
                                        }
                                    };
                                });
                                cx.notify();
                            });
                        }
                    },
                ))
                .child(
                    VStack::new()
                        .spacing(StackSpacing::Xs)
                        .child(Text::caption(translations.roomeq_iir_desc))
                        .child(Text::caption(translations.roomeq_mixed_phase_desc)),
                ),
        );

        // --- Crossover (2.1+ only) ---
        if has_sub {
            form = form.child(simple_dropdown_row(
                cx,
                &theme,
                "Crossover",
                preset.crossover.label(),
                {
                    let view = view.clone();
                    move |cx| {
                        view.update(cx, |this, cx| {
                            this.state.update(cx, |state, _| {
                                let p =
                                    &mut state.app.measurement_state.room_eq_state.simple_preset;
                                p.crossover = match p.crossover {
                                    SimpleCrossoverChoice::Lr24 => SimpleCrossoverChoice::Lr48,
                                    SimpleCrossoverChoice::Lr48 => SimpleCrossoverChoice::Lr24,
                                };
                            });
                            cx.notify();
                        });
                    }
                },
            ));
        }

        // --- Bass management (5.0+ or >2 subs) ---
        if is_surround {
            let bass_label = if preset.bass_management.is_empty() {
                "Standard"
            } else {
                &preset.bass_management
            };
            form = form.child(simple_dropdown_row(
                cx,
                &theme,
                "Bass management",
                bass_label,
                {
                    let view = view.clone();
                    move |cx| {
                        view.update(cx, |this, cx| {
                            this.state.update(cx, |state, _| {
                                let p =
                                    &mut state.app.measurement_state.room_eq_state.simple_preset;
                                let options = ["Standard", "Cardioid", "DBA"];
                                let idx = options
                                    .iter()
                                    .position(|&o| o == p.bass_management)
                                    .unwrap_or(0);
                                p.bass_management = options[(idx + 1) % options.len()].to_string();
                            });
                            cx.notify();
                        });
                    }
                },
            ));
        }

        // Wrap all options in a single Card
        let mut result = VStack::new().spacing(StackSpacing::Md).child(
            Card::new()
                .background(theme.surface)
                .border(theme.border)
                .header(
                    Text::new(config_label)
                        .color(theme.accent)
                        .weight(TextWeight::Bold),
                )
                .content(form),
        );

        // --- Multi-position strategy (separate card) ---
        if has_multi_position {
            let strategy_label = if preset.multi_position_strategy.is_empty() {
                "Average"
            } else {
                &preset.multi_position_strategy
            };
            result = result.child(
                Card::new()
                    .background(theme.surface)
                    .border(theme.border)
                    .header(
                        Text::new(translations.roomeq_multi_position)
                            .color(theme.accent)
                            .weight(TextWeight::Bold),
                    )
                    .content(simple_dropdown_row(
                        cx,
                        &theme,
                        "Strategy",
                        strategy_label,
                        {
                            let view = view.clone();
                            move |cx| {
                                view.update(cx, |this, cx| {
                                    this.state.update(cx, |state, _| {
                                        let p = &mut state
                                            .app
                                            .measurement_state
                                            .room_eq_state
                                            .simple_preset;
                                        let options = [
                                            "Average",
                                            "Minimize Variance",
                                            "MinMax",
                                            "Weighted Sum",
                                        ];
                                        let idx = options
                                            .iter()
                                            .position(|&o| o == p.multi_position_strategy)
                                            .unwrap_or(0);
                                        p.multi_position_strategy =
                                            options[(idx + 1) % options.len()].to_string();
                                    });
                                    cx.notify();
                                });
                            }
                        },
                    )),
            );
        }

        result
    }
}

/// A labelled row with a clickable value that cycles through options.
/// Used by the Simple Wizard to present each preset choice as a
/// compact label + "button-like" current-value display.
fn simple_dropdown_row(
    cx: &mut Context<PlayerView>,
    theme: &crate::app::theme::Theme,
    label: &str,
    current_value: &str,
    on_click: impl Fn(&mut gpui::App) + Send + 'static,
) -> impl IntoElement {
    let d = Ds::from_cx(cx);
    let label_color = theme.text_secondary;
    let value_color = theme.text_primary;
    let accent = theme.accent;
    let hover_bg = theme.surface_hover;
    let label = label.to_string();
    let current_value = current_value.to_string();

    HStack::new()
        .spacing(StackSpacing::Md)
        .align(gpui_ui_kit::StackAlign::Center)
        .child(
            gpui::div()
                .w(px(160.0)) // intentional: fixed label column width
                .child(Text::new(label).size(TextSize::Xs).color(label_color)),
        )
        .child(
            gpui::div()
                .id(SharedString::from(format!("simple-cfg-{current_value}")))
                .px(d.pad_x)
                .py(px(6.0)) // intentional: between pad_y_half (4) and pad_y (8), matches selector pill
                .rounded(d.r_md)
                .border_1()
                .border_color(accent)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, move |_event, _window, cx| {
                    on_click(cx);
                })
                .child(Text::label(current_value).color(value_color)),
        )
}

/// Render a `[-] value [+]` stepper for an EPA temporal-masking weight.
///
/// `read` extracts the current value from the live `EpaTemporalMaskingConfig`
/// (used to snap+step), `write` stores the new value back, and `step` is the
/// shared snap-and-clamp helper. The +/- buttons clamp at the ends of the
/// preset table so users don't wrap around.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Element builders accept owned snapshots and clone handles into deferred callbacks"
)]
fn render_weight_stepper(
    id_prefix: &'static str,
    current: f64,
    state_entity: gpui::Entity<crate::app::AppState>,
    step: impl Fn(f64, i32) -> f64 + Clone + 'static,
    read: impl Fn(&sotf_audio_player::room_eq_types::EpaTemporalMaskingConfig) -> f64 + Clone + 'static,
    write: impl Fn(&mut sotf_audio_player::room_eq_types::EpaTemporalMaskingConfig, f64)
    + Clone
    + 'static,
    theme: crate::theme::Theme,
) -> impl IntoElement {
    let make_button = |label: &'static str, suffix: &'static str, delta: i32| {
        let state_entity = state_entity.clone();
        let step = step.clone();
        let read = read.clone();
        let write = write.clone();
        let theme = theme.clone();
        gpui::div()
            .id(SharedString::from(format!("{id_prefix}-{suffix}")))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                state_entity.update(cx, |state, cx| {
                    let c = &mut state
                        .app
                        .measurement_state
                        .room_eq_state
                        .optimizer_config
                        .epa_temporal_masking;
                    let next = step(read(c), delta);
                    write(c, next);
                    cx.notify();
                });
            })
            .child(
                Button::new(
                    SharedString::from(format!("{id_prefix}-{suffix}-btn")),
                    label,
                )
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Xs)
                .theme(theme.to_button_theme())
                .build(),
            )
    };

    HStack::new()
        .spacing(StackSpacing::Xs)
        .child(make_button("-", "dec", -1))
        .child(
            Text::new(format!("Weight {current:.2}"))
                .size(TextSize::Xs)
                .color(theme.text_secondary),
        )
        .child(make_button("+", "inc", 1))
}
