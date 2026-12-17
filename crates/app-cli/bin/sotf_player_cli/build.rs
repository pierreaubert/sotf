use super::create::create_aae_plugin_config;
use super::create::create_ab_compare_plugin_config;
use super::create::create_band_merge_plugin_config;
use super::create::create_band_split_plugin_config;
use super::create::create_binaural_decoder_plugin_config;
use super::create::create_channel_mute_solo_plugin_config;
use super::create::create_compressor_plugin_config;
use super::create::create_convolution_plugin_config;
use super::create::create_crossfeed_plugin_config;
use super::create::create_denoiser_plugin_config;
use super::create::create_downmix_plugin_config;
use super::create::create_eq_plugin_config;
use super::create::create_expander_plugin_config;
use super::create::create_fletcher_munson_plugin_config;
use super::create::create_gain_plugin_config;
use super::create::create_gate_plugin_config;
use super::create::create_limiter_plugin_config;
use super::create::create_loudness_analyzer_plugin_config;
use super::create::create_loudness_compensation_plugin_config;
use super::create::create_matrix_plugin_config;
use super::create::create_matrix_standalone_plugin_config;
use super::create::create_mono_to_stereo_plugin_config;
use super::create::create_multiband_compressor_plugin_config;
use super::create::create_multiband_expander_plugin_config;
use super::create::create_pnd_plugin_config;
use super::create::create_spectrum_analyzer_plugin_config;
use super::create::create_upmixer_plugin_config;
use super::create::create_xtc_plugin_config;
use super::create::upmixer_multichannel_params;
use super::error_output::redact_secrets;
use super::misc::get_speaker_config_channels;
use super::parse::parse_channel_mapping;
use super::parse::parse_crossfeed_mode;
use super::parse::parse_crossfeed_preset;
use super::parse::parse_filters;
use super::types::PluginArgs;
use math_audio_iir_fir::Biquad;
use sotf_audio::LoudnessCompensation;
use sotf_audio::plugins::{
    EQFilter, PluginChain, PluginSettings, PluginType, UpmixerAmbientAnalysisSettings,
    UpmixerBypassSettings, UpmixerDecorrelationSettings, UpmixerDialogueSettings,
    UpmixerGainSettings, UpmixerHeightSettings, UpmixerLfeSettings, UpmixerOutputSettings,
    UpmixerSubharmonicSettings,
};
use sotf_audio::{AudioEngineManager, PluginConfig, StreamingState};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

#[allow(
    clippy::too_many_arguments,
    reason = "CLI options are passed explicitly at the command boundary"
)]
#[expect(
    clippy::too_many_lines,
    reason = "The CLI assembles its complete ordered plugin configuration in one dispatch"
)]
pub(super) fn play_stream(
    file: &Path,
    device: Option<&str>,
    filter_specs: &[String],
    duration: u64,
    start_time: f64,
    hwaudio_play: Option<&str>,
    lufs: bool,
    loudness: Option<&LoudnessCompensation>,
    loudness_auto_gain: bool,
    loudness_auto_gain_max_db: f32,
    loudness_auto_gain_smoothing_ms: f32,
    rack: &[String],
    plugins: &PluginArgs,
) -> Result<(), String> {
    log::info!("Starting streaming playback...");
    log::info!("  File: {}", redact_secrets(&file.to_string_lossy()));
    log::info!("  Device: {:?}", device.unwrap_or("default"));
    if start_time > 0.0 {
        log::info!("  Start time: {start_time:.2}s");
    }

    log::info!("  Filter specs: {}", filter_specs.len());
    log::info!("");

    // Validate convolution IR file if convolution is enabled
    if plugins.convolution.enabled && plugins.convolution.ir_file.is_none() {
        return Err(
            "Convolution plugin requires --convolution-ir-file to be specified".to_string(),
        );
    }

    // Create streaming manager with signal watching enabled
    let mut streaming_manager = AudioEngineManager::with_signal_watching(true);

    // Detect if the input is a URL or a local file path
    let file_str = file.to_string_lossy();
    let source = if file_str.starts_with("http://") || file_str.starts_with("https://") {
        sotf_audio::decoder::AudioSource::Url {
            url: file_str.to_string(),
            format_hint: None,
            seekable: false,
        }
    } else {
        sotf_audio::decoder::AudioSource::File(file.to_path_buf())
    };

    // Load the audio source (file or URL)
    let audio_info = streaming_manager
        .load_source(source)
        .map_err(|e| format!("Failed to load audio: {e}"))?;

    let msg = format!(
        "Loaded audio file:\n  Format: {}\n  Sample rate: {}Hz\n  Channels: {}\n  Bits per sample: {}",
        audio_info.format,
        audio_info.spec.sample_rate,
        audio_info.spec.channels,
        audio_info.spec.bits_per_sample
    );
    log::info!("{msg}");
    println!("{msg}");

    if let Some(duration_secs) = audio_info.duration_seconds {
        let dur_msg = format!("  Duration: {duration_secs:.2}s");
        log::info!("{dur_msg}");
        println!("{dur_msg}");
    }
    println!();

    // Parse EQ filters against the negotiated device/file sample rate so the
    // constructed biquad coefficients match the rate actually rendered at.
    // (Previously filters were baked at a hard-coded 48 kHz in `main`,
    // before the file was even loaded.)
    let negotiated_rate = f64::from(sotf_audio::select_output_sample_rate(
        audio_info.spec.sample_rate,
        device,
    ));
    let filters: Vec<Biquad> = parse_filters(filter_specs, negotiated_rate)
        .map_err(|e| format!("Error parsing filters: {e}"))?;

    if !filters.is_empty() {
        log::info!("\nEQ Filters (@ {negotiated_rate:.0} Hz):");
        for (idx, filter) in filters.iter().enumerate() {
            log::info!(
                "  [{}] {} Hz, Q={:.2}, Gain={:.1} dB",
                idx + 1,
                filter.freq,
                filter.q,
                filter.db_gain
            );
        }
    }

    // Build plugin chain
    let loudness_auto_gain_params = (
        loudness_auto_gain,
        loudness_auto_gain_max_db,
        loudness_auto_gain_smoothing_ms,
    );
    let (plugin_configs, output_channels, loudness_plugin_index) = if rack.is_empty() {
        build_traditional_mode_plugins(
            &audio_info,
            &filters,
            loudness,
            loudness_auto_gain_params,
            lufs,
            hwaudio_play,
            plugins,
        )?
    } else {
        build_rack_mode_plugins(
            rack,
            &audio_info,
            &filters,
            loudness,
            loudness_auto_gain_params,
            lufs,
            hwaudio_play,
            plugins,
            device,
        )?
    };

    // Start playback
    streaming_manager
        .start_playback(
            device.map(str::to_owned),
            plugin_configs.clone(),
            output_channels,
        )
        .map_err(|e| format!("Failed to start streaming playback: {e}"))?;

    // Set loudness plugin index if monitoring is enabled
    if let Some(index) = loudness_plugin_index {
        streaming_manager.set_loudness_plugin_index(index);
    }

    // Seek to start time if specified
    if start_time > 0.0 {
        log::info!("Seeking to {start_time:.2}s...");
        streaming_manager
            .seek(start_time)
            .map_err(|e| format!("Failed to seek: {e}"))?;
    }

    log::info!("Streaming playback started successfully!");
    log::info!("Press Ctrl+C to stop\n");

    // Monitor playback
    let start_time_instant = std::time::Instant::now();
    let mut last_state = StreamingState::Idle;
    let mut last_shortterm: Option<f64> = None;

    loop {
        if let Some(sotf_audio::StreamingEvent::OutputSampleRateChanged(new_rate)) =
            streaming_manager.try_recv_event()
        {
            let resume_pos = streaming_manager.get_position();
            log::info!(
                "Output DAC sample rate changed to {new_rate}Hz; reconfiguring playback at {resume_pos:.2}s..."
            );
            streaming_manager
                .start_playback_with_graph_at_sample_rate(
                    device.map(str::to_owned),
                    plugin_configs.clone(),
                    output_channels,
                    Some(resume_pos),
                    None,
                    Some(new_rate),
                )
                .map_err(|e| format!("Failed to reconfigure playback for {new_rate}Hz: {e}"))?;
            if let Some(index) = loudness_plugin_index {
                streaming_manager.set_loudness_plugin_index(index);
            }
        }

        let current_state = streaming_manager.get_state();

        if current_state != last_state {
            match current_state {
                StreamingState::Loading => log::info!("State: Loading..."),
                StreamingState::Ready => log::info!("State: Ready"),
                StreamingState::Playing => log::info!("State: Playing"),
                StreamingState::Paused => log::info!("State: Paused"),
                StreamingState::Seeking => log::info!("State: Seeking..."),
                StreamingState::Error => {
                    log::error!("State: Error!");
                    break;
                }
                StreamingState::Idle => {
                    if last_state == StreamingState::Playing {
                        log::info!("\nPlayback finished");
                    }
                    break;
                }
            }
            last_state = current_state;
        }

        // Print loudness measurements if monitoring is enabled
        if loudness_plugin_index.is_some()
            && current_state == StreamingState::Playing
            && let Some(loudness) = streaming_manager.get_loudness()
        {
            let st = loudness.shortterm_lufs;
            let changed = match last_shortterm {
                None => true,
                Some(prev) => (st - prev).abs() >= 0.1,
            };
            if changed {
                let momentary_str = if loudness.momentary_lufs.is_infinite() {
                    "-∞".to_string()
                } else {
                    format!("{:5.1}", loudness.momentary_lufs)
                };
                let shortterm_str = if st.is_infinite() {
                    "-∞".to_string()
                } else {
                    format!("{st:5.1}")
                };
                let rg = if st.is_infinite() { 0.0 } else { -18.0 - st };
                log::debug!(
                    "LUFS: M={} S={}  RG={:+4.1} dB  Peak={:.3}",
                    momentary_str,
                    shortterm_str,
                    rg,
                    loudness.peak
                );
                last_shortterm = Some(st);
            }
        }

        // Check duration
        if duration > 0 && start_time_instant.elapsed().as_secs() >= duration {
            log::info!("\n\nDuration reached, stopping...");
            break;
        }

        sleep(Duration::from_millis(100));
    }

    log::info!("Streaming playback stopped successfully");
    Ok(())
}

/// Build plugin chain using rack mode (`PluginChain` with specified plugin order)
#[allow(
    clippy::too_many_arguments,
    reason = "CLI options are passed explicitly at the command boundary"
)]
#[expect(
    clippy::too_many_lines,
    reason = "The CLI assembles its complete ordered plugin configuration in one dispatch"
)]
pub(super) fn build_rack_mode_plugins(
    rack: &[String],
    audio_info: &sotf_audio::AudioFileInfo,
    filters: &[Biquad],
    loudness: Option<&LoudnessCompensation>,
    loudness_auto_gain_params: (bool, f32, f32),
    lufs: bool,
    hwaudio_play: Option<&str>,
    plugins: &PluginArgs,
    device: Option<&str>,
) -> Result<(Vec<PluginConfig>, usize, Option<usize>), String> {
    log::info!("Using rack mode with plugins: {rack:?}");

    let sample_rate = f64::from(sotf_audio::select_output_sample_rate(
        audio_info.spec.sample_rate,
        device,
    ));

    let mut chain = PluginChain::new();
    let mut has_lufs = false;

    for plugin_name in rack {
        match plugin_name.to_lowercase().as_str() {
            "upmixer" => {
                let input_channels =
                    chain.output_channels_for_input(audio_info.spec.channels as usize);
                let multichannel = upmixer_multichannel_params(&plugins.upmixer, input_channels)?;

                let idx = chain.add_plugin(&PluginType::Upmixer)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Upmixer {
                        speaker_config: plugins.upmixer.config.clone(),
                        gains: UpmixerGainSettings {
                            gain_front_direct: f64::from(plugins.upmixer.gain_front_direct),
                            gain_front_ambient: f64::from(plugins.upmixer.gain_front_ambient),
                            gain_rear_ambient: f64::from(plugins.upmixer.gain_rear_ambient),
                            height_gain: f64::from(plugins.upmixer.height_gain),
                            stereo_width: f64::from(plugins.upmixer.stereo_width),
                            center_spread: f64::from(plugins.upmixer.center_spread),
                            surround_direct_bleed: f64::from(plugins.upmixer.surround_direct_bleed),
                            rear_late_reflection: f64::from(plugins.upmixer.rear_late_reflection),
                            ambient_boost: f64::from(plugins.upmixer.ambient_boost),
                            rear_ambient_boost: f64::from(plugins.upmixer.rear_ambient_boost),
                        },
                        lfe: UpmixerLfeSettings {
                            lfe_cutoff_hz: f64::from(plugins.upmixer.lfe_cutoff_hz),
                            lfe_gain: f64::from(plugins.upmixer.lfe_gain),
                            bandpass_hz: f64::from(plugins.upmixer.bandpass_hz),
                        },
                        subharmonic: UpmixerSubharmonicSettings {
                            enable_subharmonic_synth: plugins.upmixer.subharmonic,
                            subharmonic_gain: f64::from(plugins.upmixer.subharmonic_gain),
                            subharmonic_freq_hz: f64::from(plugins.upmixer.subharmonic_freq_hz),
                            subharmonic_attack_ms: f64::from(plugins.upmixer.subharmonic_attack_ms),
                            subharmonic_release_ms: f64::from(
                                plugins.upmixer.subharmonic_release_ms,
                            ),
                        },
                        decorrelation: UpmixerDecorrelationSettings {
                            decorrelation_mode: plugins.upmixer.decorrelation_mode,
                            decorrelation_lfo_rate_hz: f64::from(
                                plugins.upmixer.decorrelation_lfo_rate_hz,
                            ),
                            velvet_noise_duration_ms: f64::from(
                                plugins.upmixer.velvet_noise_duration_ms,
                            ),
                            velvet_noise_density: f64::from(plugins.upmixer.velvet_noise_density),
                        },
                        height: UpmixerHeightSettings {
                            enable_hr_direct: plugins.upmixer.hr_direct,
                            hr_sharpen: f64::from(plugins.upmixer.hr_sharpen),
                            height_hf_cap_hz: f64::from(plugins.upmixer.height_hf_cap_hz),
                            height_transient_reduction: f64::from(
                                plugins.upmixer.height_transient_reduction,
                            ),
                            height_direct_leak: f64::from(plugins.upmixer.height_direct_leak),
                        },
                        ambient_analysis: UpmixerAmbientAnalysisSettings {
                            safety_cap_db: f64::from(plugins.upmixer.safety_cap_db),
                            low_latency: plugins.upmixer.low_latency,
                            frequency_resolution: 0,
                        },
                        dialogue: UpmixerDialogueSettings {
                            dialogue_weight: f64::from(plugins.upmixer.dialogue_weight),
                            voice_freq_min_hz: f64::from(plugins.upmixer.voice_freq_min_hz),
                            voice_freq_max_hz: f64::from(plugins.upmixer.voice_freq_max_hz),
                            dialogue_centroid_weight: f64::from(
                                plugins.upmixer.dialogue_centroid_weight,
                            ),
                            dialogue_variance_weight: f64::from(
                                plugins.upmixer.dialogue_variance_weight,
                            ),
                            dialogue_coherence_weight: f64::from(
                                plugins.upmixer.dialogue_coherence_weight,
                            ),
                        },
                        bypass: UpmixerBypassSettings {
                            bypass_decorrelation: plugins.upmixer.bypass_decorrelation,
                            bypass_transient_detection: plugins.upmixer.bypass_transient_detection,
                            bypass_all_processing: plugins.upmixer.bypass_all_processing,
                        },
                        output: UpmixerOutputSettings {
                            enable_ml_detection: plugins.upmixer.enable_ml_detection,
                            multi_source_extraction: false,
                            multi_source_threshold: 0.3,
                            binaural_preview: false,
                            auto_gain_enabled: false,
                            auto_gain_max_db: 12.0,
                            auto_gain_smoothing_ms: 100.0,
                        },
                        multichannel,
                    };
                }
                log::info!("Rack: Added Upmixer plugin ({})", plugins.upmixer.config);
            }
            "aae" => {
                if audio_info.spec.channels != 2 {
                    return Err(format!(
                        "AAE requires stereo input, got {} channels",
                        audio_info.spec.channels
                    ));
                }

                let idx = chain.add_plugin(&PluginType::AAE)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::AAE {
                        speaker_config: plugins.aae.config.clone(),
                        room_size: f64::from(plugins.aae.room_size),
                        rt60: f64::from(plugins.aae.rt60),
                        bass_ratio: 1.2,
                        treble_ratio: 0.5,
                        pre_delay_ms: f64::from(plugins.aae.pre_delay_ms),
                        room_preset: plugins.aae.room_preset.clone(),
                        dry_level: f64::from(plugins.aae.dry_level),
                        er_level: f64::from(plugins.aae.er_level),
                        late_level: f64::from(plugins.aae.late_level),
                        lfe_level: 0.2,
                        mod_depth: f64::from(plugins.aae.mod_depth),
                        er_mod_depth: 0.3,
                        input_diffusion: 0.7,
                        envelopment: 0.7,
                        height_amount: 0.5,
                        content_aware: true,
                        dialogue_attenuation_db: 6.0,
                        safety_limit_db: 6.0,
                        auto_gain_enabled: plugins.aae.auto_gain_enabled,
                        auto_gain_max_db: f64::from(plugins.aae.auto_gain_max_db),
                        auto_gain_smoothing_ms: f64::from(plugins.aae.auto_gain_smoothing_ms),
                        bypass: false,
                        solo_early: false,
                        solo_late: false,
                    };
                }
                log::info!("Rack: Added AAE reverb plugin ({})", plugins.aae.config);
            }
            "binaural" => {
                let sofa_path = plugins
                    .binaural
                    .sofa_file
                    .clone()
                    .ok_or("Binaural decoder requires --sofa-file to be specified")?;
                let input_channels = chain.output_channels();

                let idx = chain.add_plugin(&PluginType::BinauralDecoder)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::BinauralDecoder {
                        sofa_file: sofa_path.to_string_lossy().to_string(),
                        input_channels,
                        externalization: f64::from(plugins.binaural.externalization),
                        near_field_strength: f64::from(plugins.binaural.near_field),
                        crossfade_mode: 0,
                        late_reverb_enabled: false,
                        late_reverb_mix: 0.3,
                        late_reverb_rt60: 1.0,
                        late_reverb_damping: 0.3,
                        crossfade_ms: 50.0,
                        head_yaw_deg: 0.0,
                        head_pitch_deg: 0.0,
                        head_roll_deg: 0.0,
                        hrtf_database_dir: String::new(),
                        head_width_cm: 14.0,
                        ear_height_cm: 0.0,
                    };
                }
                log::info!("Rack: Added BinauralDecoder plugin");
            }
            "loudness" | "loudness-compensation" => {
                let (auto_gain_enabled, auto_gain_max_db, auto_gain_smoothing_ms) =
                    loudness_auto_gain_params;
                if let Some(lc) = loudness {
                    let idx = chain.add_plugin(&PluginType::LoudnessCompensation)?;
                    if let Some(plugin) = chain.get_plugin_mut(idx) {
                        plugin.settings = PluginSettings::LoudnessCompensation {
                            low_freq: 100.0,
                            low_gain: lc.low_boost,
                            high_freq: 10000.0,
                            high_gain: lc.high_boost,
                            mid_enabled: true,
                            mid_freq: 3000.0,
                            mid_gain: 3.0,
                            mid_q: 0.707,
                            auto_gain_enabled,
                            auto_gain_max_db: f64::from(auto_gain_max_db),
                            auto_gain_smoothing_ms: f64::from(auto_gain_smoothing_ms),
                            mode: 0,
                            playback_level_db: 70.0,
                            reference_level_db: 83.0,
                            playback_volume_db: 0.0,
                            auto_gain_position: 0,
                            headroom_normalized: false,
                            auto_calibrated: false,
                        };
                    }
                } else {
                    // No --loudness-compensation values supplied: use inert
                    // 0 dB boosts so the plugin is a no-op. The previous +6 dB
                    // defaults were musically destructive and surprising.
                    let idx = chain.add_plugin(&PluginType::LoudnessCompensation)?;
                    if let Some(plugin) = chain.get_plugin_mut(idx) {
                        plugin.settings = PluginSettings::LoudnessCompensation {
                            low_freq: 100.0,
                            low_gain: 0.0,
                            high_freq: 10000.0,
                            high_gain: 0.0,
                            mid_enabled: false,
                            mid_freq: 3000.0,
                            mid_gain: 0.0,
                            mid_q: 0.707,
                            auto_gain_enabled,
                            auto_gain_max_db: f64::from(auto_gain_max_db),
                            auto_gain_smoothing_ms: f64::from(auto_gain_smoothing_ms),
                            mode: 0,
                            playback_level_db: 70.0,
                            reference_level_db: 83.0,
                            playback_volume_db: 0.0,
                            auto_gain_position: 0,
                            headroom_normalized: false,
                            auto_calibrated: false,
                        };
                    }
                    let msg = "Note: `loudness` rack item used without --loudness-compensation; \
                         applying 0 dB shelves (no-op).";
                    log::warn!("{msg}");
                    eprintln!("{msg}");
                }
                log::info!("Rack: Added LoudnessCompensation plugin");
            }
            "eq" => {
                let channels = chain.output_channels();
                let idx = chain.add_plugin(&PluginType::EQ)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    let eq_filters: Vec<EQFilter> = filters
                        .iter()
                        .map(|f| EQFilter::new(f.filter_type, f.freq, f.q, f.db_gain))
                        .collect();
                    plugin.settings = PluginSettings::EQ {
                        channels,
                        filters: eq_filters,
                        channel_filters: None,
                        stereo_pairs: None,
                        per_channel_mode: false,
                        max_filters: 20,
                        tdf2: false,
                        topology: 0.0,
                        auto_gain_enabled: false,
                        oversampling: 1.0,
                    };
                }
                log::info!("Rack: Added EQ plugin with {} filters", filters.len());
            }
            "gain" => {
                let channels = chain.output_channels();
                let idx = chain.add_plugin(&PluginType::Gain)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Gain {
                        channels,
                        gain_db: f64::from(plugins.gain.gain_db),
                        smoothing_ms: f64::from(plugins.gain.smoothing_ms),
                    };
                }
                log::info!("Rack: Added Gain plugin ({:.1} dB)", plugins.gain.gain_db);
            }
            // In rack mode, the rack list IS the source of truth: a literal
            // `compressor` entry asks for the single-band compressor, while
            // `mb-compressor` asks for the multiband variant. The traditional
            // `--compressor` enable flag is unrelated here.
            "compressor" | "single-compressor" => {
                let idx = chain.add_plugin(&PluginType::Compressor)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Compressor {
                        threshold_db: f64::from(plugins.compressor.threshold_db),
                        ratio: f64::from(plugins.compressor.ratio),
                        attack_ms: f64::from(plugins.compressor.attack_ms),
                        release_ms: f64::from(plugins.compressor.release_ms),
                        knee_db: f64::from(plugins.compressor.knee_db),
                        makeup_gain_db: f64::from(plugins.compressor.makeup_gain_db),
                        mix: f64::from(plugins.compressor.mix),
                        auto_makeup: plugins.compressor.auto_makeup,
                        link_channels: !plugins.compressor.unlink_channels,
                        sidechain_hpf_hz: f64::from(plugins.compressor.sidechain_hpf_hz),
                        sidechain_hpf_order: "2nd".to_string(),
                        detection_mode: "peak".to_string(),
                        lookahead_ms: 0.0,
                        program_dependent_release: false,
                        measured_auto_makeup: false,
                        sidechain_external: false,
                        // 120 dB disables the reduction limit (canonical default).
                        range_db: 120.0,
                        hold_ms: 0.0,
                        sidechain_hpf_enabled: false,
                    };
                }
                log::info!("Rack: Added Compressor plugin");
            }
            "mb-compressor" | "multiband-compressor" => {
                let idx = chain.add_plugin(&PluginType::MultibandCompressor)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::MultibandCompressor {
                        num_bands: plugins.multiband_compressor.num_bands,
                        crossover_preset: plugins.multiband_compressor.crossover_preset,
                        crossover_freq_1: f64::from(plugins.multiband_compressor.crossover_freq_1),
                        crossover_freq_2: f64::from(plugins.multiband_compressor.crossover_freq_2),
                        crossover_freq_3: f64::from(plugins.multiband_compressor.crossover_freq_3),
                        crossover_freq_4: f64::from(plugins.multiband_compressor.crossover_freq_4),
                        threshold_db: f64::from(plugins.multiband_compressor.threshold_db),
                        ratio: f64::from(plugins.multiband_compressor.ratio),
                        attack_ms: f64::from(plugins.multiband_compressor.attack_ms),
                        release_ms: f64::from(plugins.multiband_compressor.release_ms),
                        knee_db: f64::from(plugins.multiband_compressor.knee_db),
                        mix: f64::from(plugins.multiband_compressor.mix),
                        link_channels: !plugins.multiband_compressor.unlink_channels,
                        per_band_lookahead_ms: 0.0,
                        ms_mode: false,
                        bands: vec![],
                        sidechain_tilt_db: 0.0,
                        link_amount: 1.0,
                        // 120 dB disables the reduction limit (canonical default).
                        range_db: 120.0,
                        hold_ms: 0.0,
                        sidechain_hpf_hz: 80.0,
                        sidechain_hpf_order: "2nd".to_string(),
                        detection_mode: "Peak".to_string(),
                        sidechain_hpf_enabled: false,
                    };
                }
                log::info!("Rack: Added MultibandCompressor plugin");
            }
            "gate" => {
                let idx = chain.add_plugin(&PluginType::Gate)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Gate {
                        speech_protection: None,
                        threshold_db: f64::from(plugins.gate.threshold_db),
                        ratio: f64::from(plugins.gate.ratio),
                        attack_ms: f64::from(plugins.gate.attack_ms),
                        hold_ms: f64::from(plugins.gate.hold_ms),
                        release_ms: f64::from(plugins.gate.release_ms),
                        mix: f64::from(plugins.gate.mix),
                        link_channels: !plugins.gate.unlink_channels,
                        sidechain_hpf_hz: f64::from(plugins.gate.sidechain_hpf_hz),
                        sidechain_hpf_order: "2nd".to_string(),
                        detection_mode: "Peak".to_string(),
                        sidechain_external: false,
                        range_db: 80.0,
                        hysteresis_db: 0.0,
                        knee_db: 0.0,
                        lookahead_ms: 0.0,
                        // Default::default() is the historical downward gate.
                        mode: sotf_plugins::plugin_gate::GateMode::default(),
                        max_boost_db: 12.0,
                    };
                }
                log::info!("Rack: Added Gate plugin");
            }
            "limiter" => {
                let idx = chain.add_plugin(&PluginType::Limiter)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Limiter {
                        threshold_db: f64::from(plugins.limiter.threshold_db),
                        release_ms: f64::from(plugins.limiter.release_ms),
                        lookahead_ms: f64::from(plugins.limiter.lookahead_ms),
                        soft: plugins.limiter.soft,
                        true_peak: false,
                        isp_mode: false,
                        dual_release: false,
                        mix: f64::from(plugins.limiter.mix),
                        link_amount: 1.0,
                        feed_forward: false,
                        // Choice index: 0 = 1x (off).
                        oversampling: 0,
                    };
                }
                log::info!("Rack: Added Limiter plugin");
            }
            "expander" => {
                let idx = chain.add_plugin(&PluginType::Expander)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Expander {
                        threshold_db: f64::from(plugins.expander.threshold_db),
                        ratio: f64::from(plugins.expander.ratio),
                        attack_ms: f64::from(plugins.expander.attack_ms),
                        release_ms: f64::from(plugins.expander.release_ms),
                        range_db: f64::from(plugins.expander.range_db),
                        knee_db: f64::from(plugins.expander.knee_db),
                        hysteresis_db: f64::from(plugins.expander.hysteresis_db),
                        hold_ms: f64::from(plugins.expander.hold_ms),
                        mix: f64::from(plugins.expander.mix),
                        link_channels: !plugins.expander.unlink_channels,
                        sidechain_hpf_hz: f64::from(plugins.expander.sidechain_hpf_hz),
                        auto_makeup: false,
                        lookahead_ms: 0.0,
                        detection_mode: "peak".to_string(),
                        measured_auto_makeup: false,
                    };
                }
                log::info!("Rack: Added Expander plugin");
            }
            "mb-expander" => {
                let idx = chain.add_plugin(&PluginType::MultibandExpander)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::MultibandExpander {
                        num_bands: plugins.multiband_expander.num_bands,
                        crossover_preset: plugins.multiband_expander.crossover_preset,
                        crossover_freq_1: f64::from(plugins.multiband_expander.crossover_freq_1),
                        crossover_freq_2: f64::from(plugins.multiband_expander.crossover_freq_2),
                        crossover_freq_3: f64::from(plugins.multiband_expander.crossover_freq_3),
                        crossover_freq_4: f64::from(plugins.multiband_expander.crossover_freq_4),
                        threshold_db: f64::from(plugins.multiband_expander.threshold_db),
                        ratio: f64::from(plugins.multiband_expander.ratio),
                        attack_ms: f64::from(plugins.multiband_expander.attack_ms),
                        release_ms: f64::from(plugins.multiband_expander.release_ms),
                        range_db: f64::from(plugins.multiband_expander.range_db),
                        knee_db: f64::from(plugins.multiband_expander.knee_db),
                        hysteresis_db: f64::from(plugins.multiband_expander.hysteresis_db),
                        hold_ms: f64::from(plugins.multiband_expander.hold_ms),
                        mix: f64::from(plugins.multiband_expander.mix),
                        link_channels: !plugins.multiband_expander.unlink_channels,
                        detection_mode: "peak".to_string(),
                        lookahead_ms: 0.0,
                        bands: vec![],
                    };
                }
                log::info!("Rack: Added MultibandExpander plugin");
            }
            "xtc" => {
                let idx = chain.add_plugin(&PluginType::XTC)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::XTC {
                        distance_m: f64::from(plugins.xtc.distance_m),
                        speaker_angle_deg: f64::from(plugins.xtc.speaker_angle_deg),
                        head_radius_m: f64::from(plugins.xtc.head_radius_m),
                        beta_base: f64::from(plugins.xtc.beta_base),
                        beta_low_freq_boost: f64::from(plugins.xtc.beta_low_freq_boost),
                        beta_high_freq_boost: f64::from(plugins.xtc.beta_high_freq_boost),
                        head_shadow_cutoff_hz: f64::from(plugins.xtc.head_shadow_cutoff_hz),
                        head_shadow_slope_db_per_octave: f64::from(plugins.xtc.head_shadow_slope),
                        max_gain_db: f64::from(plugins.xtc.max_gain_db),
                        head_offset_x: f64::from(plugins.xtc.head_offset_x),
                        head_offset_z: f64::from(plugins.xtc.head_offset_z),
                        head_yaw_deg: f64::from(plugins.xtc.head_yaw_deg),
                        head_tracking_smooth_s: f64::from(plugins.xtc.head_tracking_smooth_s),
                        spectral_normalization: plugins.xtc.spectral_normalization,
                        room_reflections_enabled: plugins.xtc.room_reflections,
                        room_ir_file: plugins
                            .xtc
                            .room_ir_file
                            .as_ref()
                            .map(|p| p.to_string_lossy().to_string()),
                        room_width_m: f64::from(plugins.xtc.room_width_m),
                        room_depth_m: f64::from(plugins.xtc.room_depth_m),
                        wall_absorption: f64::from(plugins.xtc.wall_absorption),
                        reflection_beta_boost: f64::from(plugins.xtc.reflection_beta_boost),
                        bypass_xtc_filters: plugins.xtc.bypass_filters,
                        bypass_spectral_normalization: plugins.xtc.bypass_spectral_normalization,
                        bypass_neumann_refinement: plugins.xtc.bypass_neumann_refinement,
                        auto_gain_enabled: plugins.xtc.auto_gain,
                        auto_gain_max_db: f64::from(plugins.xtc.auto_gain_max_db),
                        auto_gain_smoothing_ms: f64::from(plugins.xtc.auto_gain_smoothing_ms),
                        pinna_model_enabled: plugins.xtc.pinna_model,
                        head_model: 0.0,
                    };
                }
                log::info!("Rack: Added XTC plugin");
            }
            "denoiser" => {
                let idx = chain.add_plugin(&PluginType::Denoiser)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Denoiser {
                        reduction_db: f64::from(plugins.denoiser.reduction_db),
                        floor_db: f64::from(plugins.denoiser.floor_db),
                        smoothing: f64::from(plugins.denoiser.smoothing),
                        attack_ms: f64::from(plugins.denoiser.attack_ms),
                        release_ms: f64::from(plugins.denoiser.release_ms),
                        low_latency: plugins.denoiser.low_latency,
                        polyphonic_detection: plugins.denoiser.polyphonic_detection,
                        mcra_alpha_s: f64::from(plugins.denoiser.mcra_alpha_s),
                        mcra_alpha_p: f64::from(plugins.denoiser.mcra_alpha_p),
                        mcra_l: plugins.denoiser.mcra_l,
                        mcra_delta: f64::from(plugins.denoiser.mcra_delta),
                        transparency: f64::from(plugins.denoiser.transparency),
                        dd_enabled: plugins.denoiser.dd_enabled,
                        dd_alpha: f64::from(plugins.denoiser.dd_alpha),
                        psychoacoustic_masking: plugins.denoiser.psychoacoustic_masking,
                        spectral_smoothing_enabled: plugins.denoiser.spectral_smoothing_enabled,
                        temporal_smoothing_enabled: plugins.denoiser.temporal_smoothing_enabled,
                        spectral_sub_enabled: plugins.denoiser.spectral_sub_enabled,
                        spectral_sub_alpha: f64::from(plugins.denoiser.spectral_sub_alpha),
                        spectral_sub_beta: f64::from(plugins.denoiser.spectral_sub_beta),
                        learn_noise: plugins.denoiser.learn_noise,
                        use_captured_profile: plugins.denoiser.use_captured_profile,
                        clear_profile: plugins.denoiser.clear_profile,
                        formant_preservation: false,
                        formant_strength: 0.5,
                        multi_resolution: false,
                        harmonic_percussive: false,
                        spatial_denoise: false,
                        spatial_strength: 0.5,
                        curve_low: 1.0,
                        curve_mid: 1.0,
                        curve_high: 1.0,
                        audition_residual: false,
                    };
                }
                log::info!("Rack: Added Denoiser plugin");
            }
            "pnd" => {
                let idx = chain.add_plugin(&PluginType::Pnd)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Pnd {
                        neural_pitch: None,
                        correction_strength: f64::from(plugins.pnd.correction_strength),
                        analysis_window_ms: f64::from(plugins.pnd.analysis_window_ms),
                        drift_smoothing: f64::from(plugins.pnd.drift_smoothing),
                        multi_channel_analysis: true,
                        confidence_threshold: 0.5,
                        reference_frequency_hz: 0.0,
                        phase_vocoder: false,
                        formant_preservation: false,
                        formant_strength: 1.0,
                    };
                }
                log::info!("Rack: Added PND plugin");
            }
            "fletcher-munson" | "fm" => {
                // FletcherMunson merged into LoudnessCompensation Auto mode
                let idx = chain.add_plugin(&PluginType::LoudnessCompensation)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::LoudnessCompensation {
                        low_freq: 100.0,
                        low_gain: 6.0,
                        high_freq: 10000.0,
                        high_gain: 6.0,
                        mid_enabled: true,
                        mid_freq: 3000.0,
                        mid_gain: 3.0,
                        mid_q: 0.707,
                        auto_gain_enabled: false,
                        auto_gain_max_db: 12.0,
                        auto_gain_smoothing_ms: 100.0,
                        mode: 2, // Auto
                        playback_level_db: 70.0,
                        reference_level_db: 83.0
                            + f64::from(plugins.fletcher_munson.reference_level_db),
                        playback_volume_db: 0.0,
                        auto_gain_position: 0,
                        headroom_normalized: false,
                        auto_calibrated: false,
                    };
                }
                log::info!("Rack: Added LoudnessCompensation (Auto/FM compat) plugin");
            }
            "convolution" | "ir" => {
                let ir_path = plugins
                    .convolution
                    .ir_file
                    .as_ref()
                    .ok_or("Convolution requires --convolution-ir-file to be specified")?;
                if !ir_path.exists() {
                    return Err(format!(
                        "Convolution IR file not found: {}",
                        ir_path.display()
                    ));
                }
                let idx = chain.add_plugin(&PluginType::Convolution)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Convolution {
                        ir_file: ir_path.to_string_lossy().to_string(),
                        mix: f64::from(plugins.convolution.mix),
                        gain_db: f64::from(plugins.convolution.gain_db),
                        use_nupc: true,
                        zero_latency_head: false,
                        head_taps: 128,
                        true_stereo: false,
                    };
                }
                log::info!("Rack: Added Convolution plugin");
            }
            "spectrum" | "spectrum-analyzer" => {
                let idx = chain.add_plugin(&PluginType::SpectrumAnalyzer)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::SpectrumAnalyzer {
                        num_bins: plugins.spectrum_analyzer.num_bins,
                        min_freq: plugins.spectrum_analyzer.min_freq,
                        max_freq: plugins.spectrum_analyzer.max_freq,
                        smoothing: plugins.spectrum_analyzer.smoothing,
                        tilt_correction: sotf_plugins::SpectralTiltCorrection::None,
                        tilt_reference: sotf_plugins::TiltReferenceFreq::Standard,
                    };
                }
                log::info!("Rack: Added SpectrumAnalyzer plugin");
            }
            "channel-mute-solo" | "mute-solo" => {
                chain.add_plugin(&PluginType::ChannelMuteSolo)?;
                log::info!("Rack: Added ChannelMuteSolo plugin");
            }
            "ab-compare" | "ab" => {
                let idx = chain.add_plugin(&PluginType::ABCompare)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::ABCompare {
                        mix: 0.0,
                        mix_mode: 0,
                        selected_path: 0,
                        bypass: plugins.ab_compare.bypass,
                        auto_gain_enabled: plugins.ab_compare.auto_gain,
                        loudness_type: 0,
                        max_auto_gain_db: 12.0,
                        gain_smoothing_ms: 100.0,
                        mix_transition_ms: 50.0,
                        path_a_config: String::new(),
                        path_b_config: String::new(),
                        path_a_file: String::new(),
                        path_b_file: String::new(),
                        phase_invert_a: false,
                        phase_invert_b: false,
                        difference_mode: false,
                        band_mask_low_hz: 20.0,
                        band_mask_high_hz: 20_000.0,
                    };
                }
                log::info!("Rack: Added ABCompare plugin");
            }
            "band-split" => {
                let channels = chain.output_channels();
                let idx = chain.add_plugin(&PluginType::BandSplit)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::BandSplit {
                        channels,
                        frequency: plugins.band_split.frequency,
                        crossover_type: plugins.band_split.crossover_type.clone(),
                        // The CLI exposes the historical 2-band split only;
                        // multiband fields stay at their canonical defaults.
                        frequencies: None,
                        recombination_mode: sotf_plugins::BandSplitRecombinationMode::default(),
                        num_bands: 2,
                        frequency_2: 1_200.0,
                        frequency_3: 4_800.0,
                    };
                }
                log::info!("Rack: Added BandSplit plugin");
            }
            "band-merge" => {
                let channels = chain.output_channels();
                let idx = chain.add_plugin(&PluginType::BandMerge)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::BandMerge {
                        channels,
                        bands: plugins.band_merge.bands,
                    };
                }
                log::info!("Rack: Added BandMerge plugin");
            }
            "downmix" => {
                let input_channels = chain.output_channels();
                // Thread the layout the chain already knows (for example
                // from an upstream upmixer) unless the user declared one,
                // and only while its width still matches the chain.
                let input_layout = match &plugins.downmix.input_layout {
                    Some(name) => {
                        let width = sotf_plugins::speaker_config::get_speaker_config(name)
                            .ok_or_else(|| format!("Unknown downmix input layout {name}"))?
                            .total_channels;
                        if width != input_channels {
                            return Err(format!(
                                "Downmix input layout {name} has {width} channels, but the chain provides {input_channels}"
                            ));
                        }
                        Some(name.clone())
                    }
                    None => chain
                        .output_speaker_config()
                        .map(str::to_string)
                        .filter(|name| {
                            sotf_plugins::speaker_config::get_speaker_config(name)
                                .is_some_and(|c| c.total_channels == input_channels)
                        }),
                };
                let idx = chain.add_plugin(&PluginType::Downmix)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Downmix {
                        input_channels,
                        input_layout,
                        center_gain_db: f64::from(plugins.downmix.center_gain_db),
                        surround_gain_db: f64::from(plugins.downmix.surround_gain_db),
                        height_gain_db: f64::from(plugins.downmix.height_gain_db),
                        lfe_gain_db: f64::from(plugins.downmix.lfe_gain_db),
                        phase_coherence: plugins.downmix.phase_coherence,
                        phase_blend_low_hz: f64::from(plugins.downmix.phase_blend_low_hz),
                        phase_blend_high_hz: f64::from(plugins.downmix.phase_blend_high_hz),
                        itu_mode: false,
                        matrix_ltrt: false,
                    };
                }
                log::info!("Rack: Added Downmix plugin");
            }
            "mono-to-stereo" => {
                let idx = chain.add_plugin(&PluginType::MonoToStereo)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::MonoToStereo {
                        stereo_width: f64::from(plugins.mono_to_stereo.stereo_width),
                        haas_delay_ms: f64::from(plugins.mono_to_stereo.haas_delay_ms),
                        decor_low_hz: f64::from(plugins.mono_to_stereo.decor_low_hz),
                        decor_high_hz: f64::from(plugins.mono_to_stereo.decor_high_hz),
                        freq_dependent: plugins.mono_to_stereo.enable_comp_eq,
                    };
                }
                log::info!("Rack: Added MonoToStereo plugin");
            }
            "crossfeed" => {
                let mode = parse_crossfeed_mode(&plugins.crossfeed.mode)?;
                let preset = parse_crossfeed_preset(&plugins.crossfeed.preset)?;
                let idx = chain.add_plugin(&PluginType::Crossfeed)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Crossfeed {
                        mode,
                        preset,
                        enabled: true,
                        mix: f64::from(plugins.crossfeed.mix),
                        bauer_fcut_hz: f64::from(plugins.crossfeed.bauer_fcut_hz),
                        bauer_feed_db: f64::from(plugins.crossfeed.bauer_feed_db),
                        meier_level: f64::from(plugins.crossfeed.meier_level),
                        mb_low_freq_hz: f64::from(plugins.crossfeed.mb_low_freq_hz),
                        mb_mid_high_freq_hz: f64::from(plugins.crossfeed.mb_mid_high_freq_hz),
                        mb_low_feed_db: f64::from(plugins.crossfeed.mb_low_feed_db),
                        mb_mid_feed_db: f64::from(plugins.crossfeed.mb_mid_feed_db),
                        mb_high_feed_db: f64::from(plugins.crossfeed.mb_high_feed_db),
                        itd_delay_ms: 0.0,
                        autogain_enabled: plugins.crossfeed.autogain,
                        autogain_target_lufs: f64::from(plugins.crossfeed.autogain_target_lufs),
                        autogain_max_gain_db: f64::from(plugins.crossfeed.autogain_max_gain_db),
                        autogain_smoothing_ms: f64::from(plugins.crossfeed.autogain_smoothing_ms),
                        head_yaw_deg: 0.0,
                    };
                }
                log::info!(
                    "Rack: Added Crossfeed plugin (mode={})",
                    plugins.crossfeed.mode
                );
            }
            "matrix" => {
                let input_channels = chain.output_channels();
                let out_ch = plugins.matrix.output_channels.unwrap_or(input_channels);
                let matrix = if let Some(ref coeffs_str) = plugins.matrix.coefficients {
                    let mut m = Vec::new();
                    for (row_idx, row_str) in coeffs_str.split(';').enumerate() {
                        let row_values: Vec<f32> = row_str
                            .split(',')
                            .map(|s| {
                                s.trim().parse::<f32>().map_err(|e| {
                                    format!(
                                        "Invalid matrix coefficient '{}' in row {}: {}",
                                        s.trim(),
                                        row_idx,
                                        e
                                    )
                                })
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        if row_values.len() != input_channels {
                            return Err(format!(
                                "Matrix row {} has {} values but expected {} (input channels)",
                                row_idx,
                                row_values.len(),
                                input_channels
                            ));
                        }
                        m.extend(row_values);
                    }
                    m
                } else {
                    let mut m = vec![0.0f32; out_ch * input_channels];
                    for i in 0..std::cmp::min(input_channels, out_ch) {
                        m[i * input_channels + i] = 1.0;
                    }
                    m
                };
                let idx = chain.add_plugin(&PluginType::Matrix)?;
                if let Some(plugin) = chain.get_plugin_mut(idx) {
                    plugin.settings = PluginSettings::Matrix {
                        input_channels,
                        output_channels: out_ch,
                        matrix,
                        channel_states: vec![],
                    };
                }
                log::info!("Rack: Added Matrix plugin ({input_channels}ch -> {out_ch}ch)");
            }
            "lufs" | "loudness-monitor" => {
                chain.add_plugin(&PluginType::LoudnessMonitor)?;
                has_lufs = true;
                log::info!("Rack: Added LoudnessMonitor plugin");
            }
            unknown => {
                return Err(format!(
                    "Unknown plugin '{unknown}'. Available: eq, upmixer, binaural, loudness, gain, \
                    single-compressor, compressor/mb-compressor, gate, limiter, expander, \
                    mb-expander, xtc, denoiser, pnd, fletcher-munson/fm, convolution/ir, \
                    spectrum/spectrum-analyzer, channel-mute-solo/mute-solo, ab-compare/ab, \
                    band-split, band-merge, downmix, mono-to-stereo, crossfeed, matrix, lufs"
                ));
            }
        }
    }

    let mut plugin_configs = chain.to_plugin_configs(sample_rate);
    let mut output_channels = chain.output_channels();

    // Honor `--hwaudio-play` in rack mode by appending a routing matrix as the
    // final node. Previously this flag was silently dropped whenever `--rack`
    // was used; now it behaves the same as in traditional mode (see
    // `build_traditional_mode_plugins` for the original implementation).
    if let Some(mapping_str) = hwaudio_play {
        let (input_channel_map, output_channel_map, matrix, max_hw_ch) =
            parse_channel_mapping(mapping_str)?;

        if input_channel_map.len() != output_channels {
            return Err(format!(
                "Channel mapping input mismatch: mapping expects {} channels but plugin chain outputs {}",
                input_channel_map.len(),
                output_channels
            ));
        }

        let logical_output_channels = output_channel_map.len();

        log::info!("\nRack: Channel mapping enabled:");
        log::info!("  Mapping: {mapping_str}");
        log::info!("  Logical input channels: {}", input_channel_map.len());
        log::info!("  Logical output channels: {logical_output_channels}");

        let matrix_plugin =
            create_matrix_plugin_config(&input_channel_map, &output_channel_map, &matrix);
        plugin_configs.push(matrix_plugin);

        output_channels = max_hw_ch;
    }

    // Honor `--lufs` in rack mode by appending a LoudnessMonitor as the very
    // last analyzer plugin (no-op if the user already added `lufs` to --rack).
    if lufs && !has_lufs {
        plugin_configs.push(create_loudness_analyzer_plugin_config());
        has_lufs = true;
        log::info!("Rack: Appended LoudnessMonitor plugin (--lufs)");
    }

    let actual_loudness_idx = if has_lufs {
        plugin_configs
            .iter()
            .position(|p| p.plugin_type == "loudness_monitor")
    } else {
        None
    };

    Ok((plugin_configs, output_channels, actual_loudness_idx))
}

/// Build plugin chain using traditional mode (manual `PluginConfig` building)
#[expect(
    clippy::too_many_lines,
    reason = "The CLI assembles its complete ordered plugin configuration in one dispatch"
)]
pub(super) fn build_traditional_mode_plugins(
    audio_info: &sotf_audio::AudioFileInfo,
    filters: &[Biquad],
    loudness: Option<&LoudnessCompensation>,
    loudness_auto_gain_params: (bool, f32, f32),
    lufs: bool,
    hwaudio_play: Option<&str>,
    plugins: &PluginArgs,
) -> Result<(Vec<PluginConfig>, usize, Option<usize>), String> {
    let mut plugin_configs = Vec::new();

    // 1. Mono to Stereo (early, before upmixer)
    let output_channels = if plugins.mono_to_stereo.enabled {
        let plugin = create_mono_to_stereo_plugin_config(&plugins.mono_to_stereo);
        plugin_configs.push(plugin);
        log::info!("Enabled mono-to-stereo plugin");
        2 // mono_to_stereo outputs stereo
    } else {
        audio_info.spec.channels as usize
    };

    // 2. Upmixer (if enabled)
    let output_channels = if plugins.upmixer.enabled {
        let output_channel_count = get_speaker_config_channels(&plugins.upmixer.config)?;

        log::info!(
            "Enabling upmixer for {} channels to {}",
            output_channels,
            plugins.upmixer.config
        );

        let upmixer_plugin = create_upmixer_plugin_config(&plugins.upmixer, output_channels)?;
        plugin_configs.push(upmixer_plugin);
        output_channel_count
    } else {
        output_channels
    };

    // 2b. AAE reverb (if enabled, alternative to upmixer — also stereo to surround)
    let output_channels = if plugins.aae.enabled {
        if output_channels != 2 {
            return Err(format!(
                "AAE requires stereo input, got {output_channels} channels"
            ));
        }

        let output_channel_count = get_speaker_config_channels(&plugins.aae.config)?;

        log::info!("Enabling AAE reverb (stereo-to-{})", plugins.aae.config);

        let aae_plugin = create_aae_plugin_config(&plugins.aae)?;
        plugin_configs.push(aae_plugin);
        output_channel_count
    } else {
        output_channels
    };

    // 3. Binaural decoder (if enabled, must come after upmixer/AAE)
    let output_channels = if plugins.binaural.enabled {
        let binaural_plugin =
            create_binaural_decoder_plugin_config(&plugins.binaural, output_channels)?;
        plugin_configs.push(binaural_plugin);
        log::info!("Enabled binaural decoder plugin: {output_channels}ch -> 2ch");
        2
    } else {
        output_channels
    };

    // 4. Loudness compensation
    if let Some(lc) = loudness {
        let lc_plugin = create_loudness_compensation_plugin_config(lc, loudness_auto_gain_params);
        plugin_configs.push(lc_plugin);
        log::debug!("Added loudness compensation plugin");
    }

    // 5. Fletcher-Munson
    if plugins.fletcher_munson.enabled {
        let fm_plugin = create_fletcher_munson_plugin_config(&plugins.fletcher_munson);
        plugin_configs.push(fm_plugin);
        log::info!("Enabled Fletcher-Munson loudness compensation");
    }

    // 6. EQ filters
    if !filters.is_empty() {
        let eq_plugin = create_eq_plugin_config(filters)?;
        plugin_configs.push(eq_plugin);
        log::debug!("Added EQ plugin with {} filters", filters.len());
    }

    // 7. Gain
    if plugins.gain.enabled {
        let gain_plugin = create_gain_plugin_config(&plugins.gain);
        plugin_configs.push(gain_plugin);
        log::info!("Enabled gain plugin ({:.1} dB)", plugins.gain.gain_db);
    }

    // 8. Compressor
    if plugins.compressor.enabled {
        let comp_plugin = create_compressor_plugin_config(&plugins.compressor);
        plugin_configs.push(comp_plugin);
        log::info!(
            "Enabled compressor plugin (threshold={:.1}dB, ratio={:.1})",
            plugins.compressor.threshold_db,
            plugins.compressor.ratio
        );
    }

    // 9. Gate
    if plugins.gate.enabled {
        let gate_plugin = create_gate_plugin_config(&plugins.gate);
        plugin_configs.push(gate_plugin);
        log::info!(
            "Enabled gate plugin (threshold={:.1}dB)",
            plugins.gate.threshold_db
        );
    }

    // 10. Expander
    if plugins.expander.enabled {
        let expander_plugin = create_expander_plugin_config(&plugins.expander);
        plugin_configs.push(expander_plugin);
        log::info!(
            "Enabled expander plugin (threshold={:.1}dB)",
            plugins.expander.threshold_db
        );
    }

    // 11. Limiter
    if plugins.limiter.enabled {
        let limiter_plugin = create_limiter_plugin_config(&plugins.limiter);
        plugin_configs.push(limiter_plugin);
        log::info!(
            "Enabled limiter plugin (threshold={:.1}dB)",
            plugins.limiter.threshold_db
        );
    }

    // 12. Multiband Compressor
    if plugins.multiband_compressor.enabled {
        let mb_comp_plugin =
            create_multiband_compressor_plugin_config(&plugins.multiband_compressor);
        plugin_configs.push(mb_comp_plugin);
        log::info!("Enabled multiband compressor plugin");
    }

    // 13. Multiband Expander
    if plugins.multiband_expander.enabled {
        let mb_exp_plugin = create_multiband_expander_plugin_config(&plugins.multiband_expander);
        plugin_configs.push(mb_exp_plugin);
        log::info!("Enabled multiband expander plugin");
    }

    // 14. Band Split
    if plugins.band_split.enabled {
        let bs_plugin = create_band_split_plugin_config(&plugins.band_split);
        plugin_configs.push(bs_plugin);
        log::info!("Enabled band-split plugin");
    }

    // 15. Band Merge
    if plugins.band_merge.enabled {
        let bm_plugin = create_band_merge_plugin_config(&plugins.band_merge);
        plugin_configs.push(bm_plugin);
        log::info!("Enabled band-merge plugin");
    }

    // 16. A/B Compare
    if plugins.ab_compare.enabled {
        let ab_plugin = create_ab_compare_plugin_config(&plugins.ab_compare);
        plugin_configs.push(ab_plugin);
        log::info!("Enabled A/B compare plugin");
    }

    // 17. XTC
    if plugins.xtc.enabled {
        let xtc_plugin = create_xtc_plugin_config(&plugins.xtc);
        plugin_configs.push(xtc_plugin);
        log::info!("Enabled XTC (crosstalk cancellation) plugin");
    }

    // 18. Denoiser
    if plugins.denoiser.enabled {
        let denoiser_plugin = create_denoiser_plugin_config(&plugins.denoiser);
        plugin_configs.push(denoiser_plugin);
        log::info!(
            "Enabled denoiser plugin (reduction={:.1}dB)",
            plugins.denoiser.reduction_db
        );
    }

    // 19. PND
    if plugins.pnd.enabled {
        let pnd_plugin = create_pnd_plugin_config(&plugins.pnd);
        plugin_configs.push(pnd_plugin);
        log::info!(
            "Enabled PND varispeed plugin (strength={:.2})",
            plugins.pnd.correction_strength
        );
    }

    // 20. Convolution
    if plugins.convolution.enabled {
        let conv_plugin = create_convolution_plugin_config(&plugins.convolution)?;
        plugin_configs.push(conv_plugin);
        log::info!("Enabled convolution plugin");
    }

    // 21. Crossfeed
    if plugins.crossfeed.enabled {
        let crossfeed_plugin = create_crossfeed_plugin_config(&plugins.crossfeed)?;
        plugin_configs.push(crossfeed_plugin);
        log::info!("Enabled crossfeed plugin (mode={})", plugins.crossfeed.mode);
    }

    // 22. Matrix (standalone, before downmix)
    let output_channels = if plugins.matrix.enabled {
        let matrix_plugin =
            create_matrix_standalone_plugin_config(&plugins.matrix, output_channels)?;
        let out_ch = plugins.matrix.output_channels.unwrap_or(output_channels);
        plugin_configs.push(matrix_plugin);
        log::info!("Enabled matrix plugin ({output_channels}ch -> {out_ch}ch)");
        out_ch
    } else {
        output_channels
    };

    // 23. Downmix
    let output_channels = if plugins.downmix.enabled {
        // The matrix plugin can reorder channels at the same width, so the
        // upmixer output layout is only known downstream without it.
        let known_layout = (plugins.upmixer.enabled && !plugins.matrix.enabled)
            .then_some(plugins.upmixer.config.as_str());
        let downmix_plugin =
            create_downmix_plugin_config(&plugins.downmix, output_channels, known_layout)?;
        plugin_configs.push(downmix_plugin);
        log::info!("Enabled downmix plugin ({output_channels}ch -> 2ch)");
        2
    } else {
        output_channels
    };

    // 22. Channel mapping to hardware (last processing plugin)
    let output_channels = if let Some(mapping_str) = hwaudio_play {
        let (input_channel_map, output_channel_map, matrix, max_hw_ch) =
            parse_channel_mapping(mapping_str)?;

        if input_channel_map.len() != output_channels {
            return Err(format!(
                "Channel mapping input mismatch: mapping expects {} channels but plugin chain outputs {}",
                input_channel_map.len(),
                output_channels
            ));
        }

        let logical_output_channels = output_channel_map.len();

        log::info!("\nChannel mapping enabled:");
        log::info!("  Mapping: {mapping_str}");
        log::info!("  Logical input channels: {}", input_channel_map.len());
        log::info!("  Logical output channels: {logical_output_channels}");

        let matrix_plugin =
            create_matrix_plugin_config(&input_channel_map, &output_channel_map, &matrix);
        plugin_configs.push(matrix_plugin);

        max_hw_ch
    } else {
        output_channels
    };

    // 23. Channel Mute/Solo (analyzer, late)
    if plugins.channel_mute_solo.enabled {
        let cms_plugin = create_channel_mute_solo_plugin_config();
        plugin_configs.push(cms_plugin);
        log::info!("Enabled channel mute/solo plugin");
    }

    // 24. Spectrum Analyzer (analyzer, last)
    if plugins.spectrum_analyzer.enabled {
        let sa_plugin = create_spectrum_analyzer_plugin_config(&plugins.spectrum_analyzer);
        plugin_configs.push(sa_plugin);
        log::info!("Enabled spectrum analyzer plugin");
    }

    // 25. Loudness monitor (analyzer, last)
    let loudness_plugin_index = lufs.then(|| {
        let analyzer_plugin = create_loudness_analyzer_plugin_config();
        let plugin_index = plugin_configs.len();
        plugin_configs.push(analyzer_plugin);
        log::info!("Real-time LUFS monitoring enabled (plugin index: {plugin_index})");
        plugin_index
    });

    Ok((plugin_configs, output_channels, loudness_plugin_index))
}
