use clap::{Parser, Subcommand};
use sotf_plugins::param_specs::{
    compressor::{
        DETECTION_MODES as COMP_DETECTION_MODES, GLOBAL_PARAMS as COMP_GLOBAL_PARAMS,
        PARAMS as COMP_PARAMS,
    },
    expander::{
        DETECTION_MODES as EXP_DETECTION_MODES, GLOBAL_PARAMS as EXP_GLOBAL_PARAMS,
        PARAMS as EXP_PARAMS,
    },
    find_by_key as pk,
    gain::PARAMS as GAIN_PARAMS,
    gate::PARAMS as GATE_PARAMS,
    limiter::PARAMS as LIMITER_PARAMS,
};
use std::path::PathBuf;

#[derive(Debug, Clone, clap::Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent CLI flags preserve the plugin parameter surface"
)]
pub(super) struct UpmixerArgs {
    /// Enable the upmixer for stereo or an explicitly declared surround input
    #[arg(id = "upmixer_enabled", long = "upmixer", default_value_t = false)]
    pub(super) enabled: bool,

    /// Upmixer speaker configuration (2.0, 5.0, 5.1, 7.0, 7.1, 5.1.2, 5.1.4, 5.1.6, 7.1.2, 7.1.4, 9.1.4, 9.1.6)
    #[arg(id = "upmixer_config", long = "upmixer-config", default_value = "5.1")]
    pub(super) config: String,

    /// Input channel layout and ordering for surround input
    #[arg(long = "upmixer-input-layout", value_parser = ["5.0", "5.1", "7.0", "7.1"])]
    pub(super) input_layout: Option<String>,

    /// Surround bass routing: off, derived feed, or managed crossover
    #[arg(long = "upmixer-bass-mode", value_parser = ["off", "derived", "managed"], default_value = "off")]
    pub(super) bass_mode: String,

    /// Surround bass crossover frequency in Hz
    #[arg(long = "upmixer-bass-cutoff", default_value_t = 80.0)]
    pub(super) bass_cutoff_hz: f32,

    /// Comma-separated bass sources: front-left, front-right, center, side-left, side-right, back-left, back-right
    #[arg(long = "upmixer-bass-sources", value_delimiter = ',')]
    pub(super) bass_sources: Option<Vec<String>>,

    /// Gain for the derived or redirected bass feed, in dB
    #[arg(
        long = "upmixer-bass-gain-db",
        default_value_t = 0.0,
        allow_hyphen_values = true
    )]
    pub(super) bass_gain_db: f32,

    /// Playback gain applied to the output LFE channel, in dB
    #[arg(
        long = "upmixer-lfe-playback-gain-db",
        default_value_t = 0.0,
        allow_hyphen_values = true
    )]
    pub(super) lfe_playback_gain_db: f32,

    /// Explicitly combine an existing LFE channel with redirected bass
    #[arg(long = "upmixer-combine-input-lfe", default_value_t = false)]
    pub(super) combine_input_lfe: bool,

    /// Mute generated heights while leaving bass routing active
    #[arg(long = "upmixer-bypass-heights", default_value_t = false)]
    pub(super) bypass_heights: bool,

    /// Bypass surround height and bass processing while keeping latency stable
    #[arg(long = "upmixer-bypass-surround", default_value_t = false)]
    pub(super) bypass_surround: bool,

    /// Upmixer FFT size (must be power of 2: 1024, 2048, 4096)
    #[arg(
        id = "upmixer_fft_size",
        long = "upmixer-fft-size",
        default_value = "2048"
    )]
    pub(super) fft_size: usize,

    /// Upmixer front direct gain (0.0-2.0)
    #[arg(long = "upmixer-gain-front-direct", default_value = "1.0")]
    pub(super) gain_front_direct: f32,

    /// Upmixer front ambient gain (0.0-2.0)
    #[arg(long = "upmixer-gain-front-ambient", default_value = "0.5")]
    pub(super) gain_front_ambient: f32,

    /// Upmixer rear ambient gain (0.0-2.0)
    #[arg(long = "upmixer-gain-rear-ambient", default_value = "1.0")]
    pub(super) gain_rear_ambient: f32,

    /// Upmixer LFE cutoff frequency (Hz, 40-200)
    #[arg(long = "upmixer-lfe-cutoff", default_value = "120.0")]
    pub(super) lfe_cutoff_hz: f32,

    /// Upmixer stereo width (0.0-1.0)
    #[arg(
        id = "upmixer_stereo_width",
        long = "upmixer-stereo-width",
        default_value = "0.5"
    )]
    pub(super) stereo_width: f32,

    /// Upmixer bandpass / upmix crossover frequency (Hz)
    #[arg(long = "upmixer-bandpass", default_value = "250.0")]
    pub(super) bandpass_hz: f32,

    /// Upmixer height gain (0.0-2.0)
    #[arg(long = "upmixer-height-gain", default_value = "1.0")]
    pub(super) height_gain: f32,

    /// Upmixer LFE gain (0.0-2.0)
    #[arg(long = "upmixer-lfe-gain", default_value = "1.0")]
    pub(super) lfe_gain: f32,

    /// Enable Upmixer Sub-Harmonic Synthesizer (adds low-end impact)
    #[arg(long = "upmixer-subharmonic", default_value_t = false)]
    pub(super) subharmonic: bool,

    /// Upmixer Sub-Harmonic Synthesizer gain (0.0-1.0)
    #[arg(long = "upmixer-subharmonic-gain", default_value = "0.5")]
    pub(super) subharmonic_gain: f32,

    /// Enable Upmixer high-resolution direct path
    #[arg(long = "upmixer-hr-direct", default_value_t = false)]
    pub(super) hr_direct: bool,

    /// Upmixer HR Sharpen depth (0.0-1.0)
    #[arg(long = "upmixer-hr-sharpen", default_value = "1.0")]
    pub(super) hr_sharpen: f32,

    /// Upmixer safety cap in dB (0.0-12.0, 3.0 = default safety)
    #[arg(long = "upmixer-safety-cap-db", default_value = "3.0")]
    pub(super) safety_cap_db: f32,

    /// Upmixer center spread (0.0-1.0)
    #[arg(long = "upmixer-center-spread", default_value = "0.0")]
    pub(super) center_spread: f32,

    /// Upmixer surround direct bleed (0.0-1.0)
    #[arg(long = "upmixer-surround-direct-bleed", default_value = "0.50")]
    pub(super) surround_direct_bleed: f32,

    /// Upmixer rear late reflection (0.0-1.0)
    #[arg(long = "upmixer-rear-late-reflection", default_value = "0.10")]
    pub(super) rear_late_reflection: f32,

    /// Upmixer sub-harmonic frequency in Hz
    #[arg(long = "upmixer-subharmonic-freq-hz", default_value = "40.0")]
    pub(super) subharmonic_freq_hz: f32,

    /// Upmixer sub-harmonic attack time in ms
    #[arg(long = "upmixer-subharmonic-attack-ms", default_value = "10.0")]
    pub(super) subharmonic_attack_ms: f32,

    /// Upmixer sub-harmonic release time in ms
    #[arg(long = "upmixer-subharmonic-release-ms", default_value = "50.0")]
    pub(super) subharmonic_release_ms: f32,

    /// Upmixer decorrelation mode (0=off, 1=velvet, 2=allpass)
    #[arg(long = "upmixer-decorrelation-mode", default_value = "0")]
    pub(super) decorrelation_mode: usize,

    /// Upmixer decorrelation LFO rate in Hz
    #[arg(long = "upmixer-decorrelation-lfo-rate-hz", default_value = "0.15")]
    pub(super) decorrelation_lfo_rate_hz: f32,

    /// Upmixer velvet noise duration in ms
    #[arg(long = "upmixer-velvet-noise-duration-ms", default_value = "30.0")]
    pub(super) velvet_noise_duration_ms: f32,

    /// Upmixer velvet noise density
    #[arg(long = "upmixer-velvet-noise-density", default_value = "2000.0")]
    pub(super) velvet_noise_density: f32,

    /// Upmixer height HF cap frequency in Hz
    #[arg(long = "upmixer-height-hf-cap-hz", default_value = "16000.0")]
    pub(super) height_hf_cap_hz: f32,

    /// Upmixer height transient reduction (0.0-1.0)
    #[arg(long = "upmixer-height-transient-reduction", default_value = "0.6")]
    pub(super) height_transient_reduction: f32,

    /// Upmixer height direct leak (0.0-1.0)
    #[arg(long = "upmixer-height-direct-leak", default_value = "0.15")]
    pub(super) height_direct_leak: f32,

    /// Upmixer ambient boost (0.0-3.0)
    #[arg(long = "upmixer-ambient-boost", default_value = "1.2")]
    pub(super) ambient_boost: f32,

    /// Upmixer rear ambient boost (0.0-3.0)
    #[arg(long = "upmixer-rear-ambient-boost", default_value = "1.5")]
    pub(super) rear_ambient_boost: f32,

    /// Upmixer dialogue weight (0.0-1.0)
    #[arg(long = "upmixer-dialogue-weight", default_value = "0.4")]
    pub(super) dialogue_weight: f32,

    /// Upmixer voice frequency minimum in Hz
    #[arg(long = "upmixer-voice-freq-min-hz", default_value = "500.0")]
    pub(super) voice_freq_min_hz: f32,

    /// Upmixer voice frequency maximum in Hz
    #[arg(long = "upmixer-voice-freq-max-hz", default_value = "3000.0")]
    pub(super) voice_freq_max_hz: f32,

    /// Upmixer dialogue centroid weight (0.0-1.0)
    #[arg(long = "upmixer-dialogue-centroid-weight", default_value = "0.3")]
    pub(super) dialogue_centroid_weight: f32,

    /// Upmixer dialogue variance weight (0.0-1.0)
    #[arg(long = "upmixer-dialogue-variance-weight", default_value = "0.2")]
    pub(super) dialogue_variance_weight: f32,

    /// Upmixer dialogue coherence weight (0.0-1.0)
    #[arg(long = "upmixer-dialogue-coherence-weight", default_value = "0.5")]
    pub(super) dialogue_coherence_weight: f32,

    /// Bypass upmixer decorrelation
    #[arg(long = "upmixer-bypass-decorrelation", default_value_t = false)]
    pub(super) bypass_decorrelation: bool,

    /// Bypass upmixer transient detection
    #[arg(long = "upmixer-bypass-transient-detection", default_value_t = false)]
    pub(super) bypass_transient_detection: bool,

    /// Bypass all upmixer processing
    #[arg(long = "upmixer-bypass-all-processing", default_value_t = false)]
    pub(super) bypass_all_processing: bool,

    /// Enable upmixer ML detection
    #[arg(long = "upmixer-enable-ml-detection", default_value_t = false)]
    pub(super) enable_ml_detection: bool,

    /// Enable upmixer low-latency mode (1024 FFT vs 2048)
    #[arg(
        id = "upmixer_low_latency",
        long = "upmixer-low-latency",
        default_value_t = false
    )]
    pub(super) low_latency: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct AaeArgs {
    /// Enable AAE (Active Acoustic Enhancement) reverb
    #[arg(id = "aae_enabled", long = "aae", default_value_t = false)]
    pub(super) enabled: bool,

    /// AAE speaker configuration (5.0, 5.1, 7.1, 5.1.2, 5.1.4, 7.1.2, 7.1.4, 9.1.4, 9.1.6)
    #[arg(id = "aae_config", long = "aae-config", default_value = "5.1")]
    pub(super) config: String,

    /// AAE room preset (small, medium, large, cathedral)
    #[arg(long = "aae-room", default_value = "medium")]
    pub(super) room_preset: String,

    /// AAE room size scale (0.2-3.0)
    #[arg(long = "aae-room-size", default_value = "1.0")]
    pub(super) room_size: f32,

    /// AAE reverberation time in seconds (0.3-6.0)
    #[arg(long = "aae-rt60", default_value = "1.8")]
    pub(super) rt60: f32,

    /// AAE dry signal level (0.0-1.0)
    #[arg(long = "aae-dry", default_value = "0.5")]
    pub(super) dry_level: f32,

    /// AAE early reflection level (0.0-1.0)
    #[arg(long = "aae-er", default_value = "0.3")]
    pub(super) er_level: f32,

    /// AAE late reverb level (0.0-1.0)
    #[arg(long = "aae-late", default_value = "0.2")]
    pub(super) late_level: f32,

    /// AAE pre-delay in milliseconds (0-100)
    #[arg(long = "aae-predelay", default_value = "20.0")]
    pub(super) pre_delay_ms: f32,

    /// AAE modulation depth for time-variant processing (0.0-1.0)
    #[arg(long = "aae-mod-depth", default_value = "0.5")]
    pub(super) mod_depth: f32,

    /// Enable AAE automatic output loudness matching
    #[arg(long = "aae-auto-gain", default_value_t = false)]
    pub(super) auto_gain_enabled: bool,

    /// AAE maximum auto-gain correction in dB
    #[arg(
        id = "aae_auto_gain_max_db",
        long = "aae-auto-gain-max-db",
        default_value = "12.0"
    )]
    pub(super) auto_gain_max_db: f32,

    /// AAE auto-gain transition time in milliseconds
    #[arg(
        id = "aae_auto_gain_smoothing_ms",
        long = "aae-auto-gain-smoothing-ms",
        default_value = "100.0"
    )]
    pub(super) auto_gain_smoothing_ms: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct BinauralArgs {
    /// Enable binaural decoder (converts multi-channel to binaural stereo using HRTFs)
    #[arg(id = "binaural_enabled", long = "binaural", default_value_t = false)]
    pub(super) enabled: bool,

    /// Path to SOFA file for binaural decoder (required when --binaural is enabled)
    #[arg(long = "sofa-file")]
    pub(super) sofa_file: Option<PathBuf>,

    /// Binaural decoder FFT size (must be power of 2: 2048, 4096, 8192)
    #[arg(
        id = "binaural_fft_size",
        long = "binaural-fft-size",
        default_value = "4096"
    )]
    pub(super) fft_size: usize,

    /// Binaural Decoder Externalization (0.0-1.0)
    #[arg(long = "binaural-externalization", default_value = "0.0")]
    pub(super) externalization: f32,

    /// Binaural Decoder Near-Field Strength (0.0-1.0)
    #[arg(long = "binaural-near-field", default_value = "0.0")]
    pub(super) near_field: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct GainArgs {
    /// Enable gain plugin (simple volume control)
    #[arg(id = "gain_enabled", long = "gain", default_value_t = false)]
    pub(super) enabled: bool,

    /// Gain in dB (-60 to +20)
    #[arg(
        id = "gain_db",
        long = "gain-db",
        default_value_t = pk(GAIN_PARAMS, "gain_db").default_f64() as f32
    )]
    pub(super) gain_db: f32,

    /// Gain smoothing time in ms
    #[arg(
        id = "gain_smoothing_ms",
        long = "gain-smoothing-ms",
        default_value_t = pk(GAIN_PARAMS, "smoothing_ms").default_f64() as f32
    )]
    pub(super) smoothing_ms: f32,
}

#[derive(Debug, Clone, clap::Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent CLI flags preserve the plugin parameter surface"
)]
pub(super) struct CompressorArgs {
    /// Enable single-band compressor plugin
    #[arg(
        id = "compressor_enabled",
        long = "compressor",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Compressor threshold in dB (-60 to 0)
    #[arg(
        id = "compressor_threshold_db",
        long = "compressor-threshold-db",
        default_value_t = pk(COMP_PARAMS, "threshold").default_f64() as f32
    )]
    pub(super) threshold_db: f32,

    /// Compressor ratio (1.0 to 20.0)
    #[arg(
        id = "compressor_ratio",
        long = "compressor-ratio",
        default_value_t = pk(COMP_PARAMS, "ratio").default_f64() as f32
    )]
    pub(super) ratio: f32,

    /// Compressor attack time in ms (0.1 to 100)
    #[arg(
        id = "compressor_attack_ms",
        long = "compressor-attack-ms",
        default_value_t = pk(COMP_PARAMS, "attack").default_f64() as f32
    )]
    pub(super) attack_ms: f32,

    /// Compressor release time in ms (10 to 1000)
    #[arg(
        id = "compressor_release_ms",
        long = "compressor-release-ms",
        default_value_t = pk(COMP_PARAMS, "release").default_f64() as f32
    )]
    pub(super) release_ms: f32,

    /// Compressor knee width in dB (0 to 20)
    #[arg(
        id = "compressor_knee_db",
        long = "compressor-knee-db",
        default_value_t = pk(COMP_PARAMS, "knee").default_f64() as f32
    )]
    pub(super) knee_db: f32,

    /// Compressor makeup gain in dB (-24 to 24)
    #[arg(
        long = "compressor-makeup-gain-db",
        default_value_t = pk(COMP_PARAMS, "makeup_gain").default_f64() as f32
    )]
    pub(super) makeup_gain_db: f32,

    /// Compressor wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "compressor_mix",
        long = "compressor-mix",
        default_value_t = pk(COMP_PARAMS, "mix").default_f64() as f32
    )]
    pub(super) mix: f32,

    /// Enable compressor auto-makeup gain
    #[arg(
        long = "compressor-auto-makeup",
        default_value_t = pk(COMP_PARAMS, "auto_makeup").default_bool()
    )]
    pub(super) auto_makeup: bool,

    /// Disable compressor channel linking (channels linked by default)
    #[arg(
        id = "compressor_unlink_channels",
        long = "compressor-unlink-channels",
        default_value_t = false
    )]
    pub(super) unlink_channels: bool,

    /// Compressor sidechain HPF frequency in Hz (0 to 200)
    #[arg(
        id = "compressor_sidechain_hpf_hz",
        long = "compressor-sidechain-hpf-hz",
        default_value_t = pk(COMP_PARAMS, "sidechain_hpf_hz").default_f64() as f32
    )]
    pub(super) sidechain_hpf_hz: f32,

    /// Compressor detection mode (peak or rms)
    #[arg(
        id = "compressor_detection_mode",
        long = "compressor-detection-mode",
        default_value_t = COMP_DETECTION_MODES[0].to_string()
    )]
    pub(super) detection_mode: String,

    /// Compressor lookahead time in ms (0 to 20)
    #[arg(
        id = "compressor_lookahead_ms",
        long = "compressor-lookahead-ms",
        default_value_t = pk(COMP_PARAMS, "lookahead_ms").default_f64() as f32
    )]
    pub(super) lookahead_ms: f32,

    /// Enable compressor program-dependent release
    #[arg(
        long = "compressor-program-dependent-release",
        default_value_t = pk(COMP_PARAMS, "program_dependent_release").default_bool()
    )]
    pub(super) program_dependent_release: bool,

    /// Enable compressor measured auto-makeup gain
    #[arg(
        id = "compressor_measured_auto_makeup",
        long = "compressor-measured-auto-makeup",
        default_value_t = pk(COMP_PARAMS, "measured_auto_makeup").default_bool()
    )]
    pub(super) measured_auto_makeup: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct GateArgs {
    /// Enable noise gate plugin
    #[arg(id = "gate_enabled", long = "gate", default_value_t = false)]
    pub(super) enabled: bool,

    /// Gate threshold in dB (-80 to 0)
    #[arg(
        id = "gate_threshold_db",
        long = "gate-threshold-db",
        default_value_t = pk(GATE_PARAMS, "threshold").default_f64() as f32
    )]
    pub(super) threshold_db: f32,

    /// Gate ratio (1.0 to 100.0)
    #[arg(
        id = "gate_ratio",
        long = "gate-ratio",
        default_value_t = pk(GATE_PARAMS, "ratio").default_f64() as f32
    )]
    pub(super) ratio: f32,

    /// Gate attack time in ms (0.1 to 50)
    #[arg(
        id = "gate_attack_ms",
        long = "gate-attack-ms",
        default_value_t = pk(GATE_PARAMS, "attack").default_f64() as f32
    )]
    pub(super) attack_ms: f32,

    /// Gate hold time in ms (0 to 1000)
    #[arg(
        id = "gate_hold_ms",
        long = "gate-hold-ms",
        default_value_t = pk(GATE_PARAMS, "hold").default_f64() as f32
    )]
    pub(super) hold_ms: f32,

    /// Gate release time in ms (10 to 2000)
    #[arg(
        id = "gate_release_ms",
        long = "gate-release-ms",
        default_value_t = pk(GATE_PARAMS, "release").default_f64() as f32
    )]
    pub(super) release_ms: f32,

    /// Gate wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "gate_mix",
        long = "gate-mix",
        default_value_t = pk(GATE_PARAMS, "mix").default_f64() as f32
    )]
    pub(super) mix: f32,

    /// Disable gate channel linking (channels linked by default)
    #[arg(
        id = "gate_unlink_channels",
        long = "gate-unlink-channels",
        default_value_t = false
    )]
    pub(super) unlink_channels: bool,

    /// Gate sidechain HPF frequency in Hz (0 to 200)
    #[arg(
        id = "gate_sidechain_hpf_hz",
        long = "gate-sidechain-hpf-hz",
        default_value_t = pk(GATE_PARAMS, "sidechain_hpf_hz").default_f64() as f32
    )]
    pub(super) sidechain_hpf_hz: f32,

    /// Gate range in dB (0 to 80)
    #[arg(
        long = "gate-range-db",
        default_value_t = pk(GATE_PARAMS, "range_db").default_f64() as f32
    )]
    pub(super) range_db: f32,

    /// Gate hysteresis in dB (0 to 12)
    #[arg(
        long = "gate-hysteresis-db",
        default_value_t = pk(GATE_PARAMS, "hysteresis_db").default_f64() as f32
    )]
    pub(super) hysteresis_db: f32,

    /// Gate knee width in dB (0 to 20)
    #[arg(
        long = "gate-knee-db",
        default_value_t = pk(GATE_PARAMS, "knee_db").default_f64() as f32
    )]
    pub(super) knee_db: f32,

    /// Gate lookahead time in ms (0 to 20)
    #[arg(
        id = "gate_lookahead_ms",
        long = "gate-lookahead-ms",
        default_value_t = pk(GATE_PARAMS, "lookahead_ms").default_f64() as f32
    )]
    pub(super) lookahead_ms: f32,
}

#[derive(Debug, Clone, clap::Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent CLI flags preserve the plugin parameter surface"
)]
pub(super) struct LimiterArgs {
    /// Enable peak limiter plugin
    #[arg(id = "limiter_enabled", long = "limiter", default_value_t = false)]
    pub(super) enabled: bool,

    /// Limiter threshold in dB (-20 to 0)
    #[arg(
        id = "limiter_threshold_db",
        long = "limiter-threshold-db",
        default_value_t = pk(LIMITER_PARAMS, "threshold").default_f64() as f32
    )]
    pub(super) threshold_db: f32,

    /// Limiter release time in ms (10 to 1000)
    #[arg(
        id = "limiter_release_ms",
        long = "limiter-release-ms",
        default_value_t = pk(LIMITER_PARAMS, "release").default_f64() as f32
    )]
    pub(super) release_ms: f32,

    /// Limiter lookahead time in ms (0 to 20)
    #[arg(
        id = "limiter_lookahead_ms",
        long = "limiter-lookahead-ms",
        default_value_t = pk(LIMITER_PARAMS, "lookahead").default_f64() as f32
    )]
    pub(super) lookahead_ms: f32,

    /// Enable soft-knee limiting
    #[arg(long = "limiter-soft", default_value_t = pk(LIMITER_PARAMS, "soft").default_bool())]
    pub(super) soft: bool,

    /// Limiter wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "limiter_mix",
        long = "limiter-mix",
        default_value_t = pk(LIMITER_PARAMS, "mix").default_f64() as f32
    )]
    pub(super) mix: f32,

    /// Enable limiter true-peak detection
    #[arg(
        long = "limiter-true-peak",
        default_value_t = pk(LIMITER_PARAMS, "true_peak").default_bool()
    )]
    pub(super) true_peak: bool,

    /// Enable limiter dual-release (adaptive fast/slow release)
    #[arg(
        long = "limiter-dual-release",
        default_value_t = pk(LIMITER_PARAMS, "dual_release").default_bool()
    )]
    pub(super) dual_release: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct ExpanderArgs {
    /// Enable expander plugin (dynamic range expansion with hysteresis)
    #[arg(id = "expander_enabled", long = "expander", default_value_t = false)]
    pub(super) enabled: bool,

    /// Expander threshold in dB (-80 to 0)
    #[arg(
        id = "expander_threshold_db",
        long = "expander-threshold-db",
        default_value_t = pk(EXP_PARAMS, "threshold").default_f64() as f32
    )]
    pub(super) threshold_db: f32,

    /// Expander ratio (1.0 to 20.0)
    #[arg(
        id = "expander_ratio",
        long = "expander-ratio",
        default_value_t = pk(EXP_PARAMS, "ratio").default_f64() as f32
    )]
    pub(super) ratio: f32,

    /// Expander attack time in ms (0.1 to 50)
    #[arg(
        id = "expander_attack_ms",
        long = "expander-attack-ms",
        default_value_t = pk(EXP_PARAMS, "attack").default_f64() as f32
    )]
    pub(super) attack_ms: f32,

    /// Expander release time in ms (10 to 2000)
    #[arg(
        id = "expander_release_ms",
        long = "expander-release-ms",
        default_value_t = pk(EXP_PARAMS, "release").default_f64() as f32
    )]
    pub(super) release_ms: f32,

    /// Expander range in dB (0 to 80)
    #[arg(
        id = "expander_range_db",
        long = "expander-range-db",
        default_value_t = pk(EXP_PARAMS, "range").default_f64() as f32
    )]
    pub(super) range_db: f32,

    /// Expander knee width in dB (0 to 20)
    #[arg(
        id = "expander_knee_db",
        long = "expander-knee-db",
        default_value_t = pk(EXP_PARAMS, "knee").default_f64() as f32
    )]
    pub(super) knee_db: f32,

    /// Expander hysteresis in dB (0 to 12)
    #[arg(
        id = "expander_hysteresis_db",
        long = "expander-hysteresis-db",
        default_value_t = pk(EXP_PARAMS, "hysteresis").default_f64() as f32
    )]
    pub(super) hysteresis_db: f32,

    /// Expander hold time in ms (0 to 500)
    #[arg(
        id = "expander_hold_ms",
        long = "expander-hold-ms",
        default_value_t = pk(EXP_PARAMS, "hold").default_f64() as f32
    )]
    pub(super) hold_ms: f32,

    /// Expander wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "expander_mix",
        long = "expander-mix",
        default_value_t = pk(EXP_PARAMS, "mix").default_f64() as f32
    )]
    pub(super) mix: f32,

    /// Disable expander channel linking (channels linked by default)
    #[arg(
        id = "expander_unlink_channels",
        long = "expander-unlink-channels",
        default_value_t = false
    )]
    pub(super) unlink_channels: bool,

    /// Expander sidechain HPF frequency in Hz (0 to 500)
    #[arg(
        id = "expander_sidechain_hpf_hz",
        long = "expander-sidechain-hpf-hz",
        default_value_t = pk(EXP_PARAMS, "sidechain_hpf_hz").default_f64() as f32
    )]
    pub(super) sidechain_hpf_hz: f32,

    /// Expander lookahead time in ms (0 to 20)
    #[arg(
        id = "expander_lookahead_ms",
        long = "expander-lookahead-ms",
        default_value_t = pk(EXP_PARAMS, "lookahead_ms").default_f64() as f32
    )]
    pub(super) lookahead_ms: f32,

    /// Expander detection mode (peak or rms)
    #[arg(
        id = "expander_detection_mode",
        long = "expander-detection-mode",
        default_value_t = EXP_DETECTION_MODES[0].to_string()
    )]
    pub(super) detection_mode: String,

    /// Enable expander measured auto-makeup gain
    #[arg(
        id = "expander_measured_auto_makeup",
        long = "expander-measured-auto-makeup",
        default_value_t = pk(EXP_PARAMS, "measured_auto_makeup").default_bool()
    )]
    pub(super) measured_auto_makeup: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct MultibandCompressorArgs {
    /// Enable multiband compressor plugin (3-band compression with crossovers)
    #[arg(
        id = "mb_compressor_enabled",
        long = "multiband-compressor",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Multiband compressor threshold in dB (-60 to 0)
    #[arg(
        id = "mb_compressor_threshold_db",
        long = "mb-compressor-threshold-db",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "threshold").default_f64() as f32
    )]
    pub(super) threshold_db: f32,

    /// Multiband compressor ratio (1.0 to 20.0)
    #[arg(
        id = "mb_compressor_ratio",
        long = "mb-compressor-ratio",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "ratio").default_f64() as f32
    )]
    pub(super) ratio: f32,

    /// Multiband compressor attack time in ms (0.1 to 100)
    #[arg(
        id = "mb_compressor_attack_ms",
        long = "mb-compressor-attack-ms",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "attack").default_f64() as f32
    )]
    pub(super) attack_ms: f32,

    /// Multiband compressor release time in ms (10 to 1000)
    #[arg(
        id = "mb_compressor_release_ms",
        long = "mb-compressor-release-ms",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "release").default_f64() as f32
    )]
    pub(super) release_ms: f32,

    /// Multiband compressor knee width in dB (0 to 20)
    #[arg(
        id = "mb_compressor_knee_db",
        long = "mb-compressor-knee-db",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "knee").default_f64() as f32
    )]
    pub(super) knee_db: f32,

    /// Multiband compressor wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "mb_compressor_mix",
        long = "mb-compressor-mix",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "mix").default_f64() as f32
    )]
    pub(super) mix: f32,

    /// Multiband compressor number of bands (2-5)
    #[arg(
        id = "mb_compressor_num_bands",
        long = "mb-compressor-num-bands",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "num_bands").default_usize()
    )]
    pub(super) num_bands: usize,

    /// Multiband compressor crossover preset (0=custom, 1=default)
    #[arg(
        id = "mb_compressor_crossover_preset",
        long = "mb-compressor-crossover-preset",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "crossover_preset").default_i32()
    )]
    pub(super) crossover_preset: i32,

    /// Multiband compressor crossover frequency 1 in Hz
    #[arg(
        id = "mb_compressor_crossover_freq_1",
        long = "mb-compressor-crossover-freq-1",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "crossover_freq_1").default_f64() as f32
    )]
    pub(super) crossover_freq_1: f32,

    /// Multiband compressor crossover frequency 2 in Hz
    #[arg(
        id = "mb_compressor_crossover_freq_2",
        long = "mb-compressor-crossover-freq-2",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "crossover_freq_2").default_f64() as f32
    )]
    pub(super) crossover_freq_2: f32,

    /// Multiband compressor crossover frequency 3 in Hz
    #[arg(
        id = "mb_compressor_crossover_freq_3",
        long = "mb-compressor-crossover-freq-3",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "crossover_freq_3").default_f64() as f32
    )]
    pub(super) crossover_freq_3: f32,

    /// Multiband compressor crossover frequency 4 in Hz
    #[arg(
        id = "mb_compressor_crossover_freq_4",
        long = "mb-compressor-crossover-freq-4",
        default_value_t = pk(COMP_GLOBAL_PARAMS, "crossover_freq_4").default_f64() as f32
    )]
    pub(super) crossover_freq_4: f32,

    /// Disable multiband compressor channel linking
    #[arg(
        id = "mb_compressor_unlink_channels",
        long = "mb-compressor-unlink-channels",
        default_value_t = false
    )]
    pub(super) unlink_channels: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct MultibandExpanderArgs {
    /// Enable multiband expander plugin (3-band expansion with crossovers)
    #[arg(
        id = "mb_expander_enabled",
        long = "multiband-expander",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Multiband expander threshold in dB (-80 to 0)
    #[arg(
        id = "mb_expander_threshold_db",
        long = "mb-expander-threshold-db",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "threshold").default_f64() as f32
    )]
    pub(super) threshold_db: f32,

    /// Multiband expander ratio (1.0 to 20.0)
    #[arg(
        id = "mb_expander_ratio",
        long = "mb-expander-ratio",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "ratio").default_f64() as f32
    )]
    pub(super) ratio: f32,

    /// Multiband expander attack time in ms (0.1 to 50)
    #[arg(
        id = "mb_expander_attack_ms",
        long = "mb-expander-attack-ms",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "attack").default_f64() as f32
    )]
    pub(super) attack_ms: f32,

    /// Multiband expander release time in ms (10 to 2000)
    #[arg(
        id = "mb_expander_release_ms",
        long = "mb-expander-release-ms",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "release").default_f64() as f32
    )]
    pub(super) release_ms: f32,

    /// Multiband expander range in dB (0 to 80)
    #[arg(
        id = "mb_expander_range_db",
        long = "mb-expander-range-db",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "range").default_f64() as f32
    )]
    pub(super) range_db: f32,

    /// Multiband expander knee width in dB (0 to 20)
    #[arg(
        id = "mb_expander_knee_db",
        long = "mb-expander-knee-db",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "knee").default_f64() as f32
    )]
    pub(super) knee_db: f32,

    /// Multiband expander hysteresis in dB (0 to 12)
    #[arg(
        id = "mb_expander_hysteresis_db",
        long = "mb-expander-hysteresis-db",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "hysteresis").default_f64() as f32
    )]
    pub(super) hysteresis_db: f32,

    /// Multiband expander hold time in ms (0 to 500)
    #[arg(
        id = "mb_expander_hold_ms",
        long = "mb-expander-hold-ms",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "hold").default_f64() as f32
    )]
    pub(super) hold_ms: f32,

    /// Multiband expander wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "mb_expander_mix",
        long = "mb-expander-mix",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "mix").default_f64() as f32
    )]
    pub(super) mix: f32,

    /// Multiband expander number of bands (2-5)
    #[arg(
        id = "mb_expander_num_bands",
        long = "mb-expander-num-bands",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "num_bands").default_usize()
    )]
    pub(super) num_bands: usize,

    /// Multiband expander crossover preset (0=custom, 1=default)
    #[arg(
        id = "mb_expander_crossover_preset",
        long = "mb-expander-crossover-preset",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "crossover_preset").default_i32()
    )]
    pub(super) crossover_preset: i32,

    /// Multiband expander crossover frequency 1 in Hz
    #[arg(
        id = "mb_expander_crossover_freq_1",
        long = "mb-expander-crossover-freq-1",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "crossover_freq_1").default_f64() as f32
    )]
    pub(super) crossover_freq_1: f32,

    /// Multiband expander crossover frequency 2 in Hz
    #[arg(
        id = "mb_expander_crossover_freq_2",
        long = "mb-expander-crossover-freq-2",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "crossover_freq_2").default_f64() as f32
    )]
    pub(super) crossover_freq_2: f32,

    /// Multiband expander crossover frequency 3 in Hz
    #[arg(
        id = "mb_expander_crossover_freq_3",
        long = "mb-expander-crossover-freq-3",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "crossover_freq_3").default_f64() as f32
    )]
    pub(super) crossover_freq_3: f32,

    /// Multiband expander crossover frequency 4 in Hz
    #[arg(
        id = "mb_expander_crossover_freq_4",
        long = "mb-expander-crossover-freq-4",
        default_value_t = pk(EXP_GLOBAL_PARAMS, "crossover_freq_4").default_f64() as f32
    )]
    pub(super) crossover_freq_4: f32,

    /// Disable multiband expander channel linking
    #[arg(
        id = "mb_expander_unlink_channels",
        long = "mb-expander-unlink-channels",
        default_value_t = false
    )]
    pub(super) unlink_channels: bool,
}

#[derive(Debug, Clone, clap::Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent CLI flags preserve the plugin parameter surface"
)]
pub(super) struct XtcArgs {
    /// Enable XTC (crosstalk cancellation) plugin for speaker playback
    #[arg(id = "xtc_enabled", long = "xtc", default_value_t = false)]
    pub(super) enabled: bool,

    /// XTC speaker distance in meters
    #[arg(long = "xtc-distance-m", default_value = "2.0")]
    pub(super) distance_m: f32,

    /// XTC speaker angle in degrees
    #[arg(long = "xtc-speaker-angle-deg", default_value = "30.0")]
    pub(super) speaker_angle_deg: f32,

    /// XTC head radius in meters
    #[arg(long = "xtc-head-radius-m", default_value = "0.0875")]
    pub(super) head_radius_m: f32,

    /// XTC regularization base parameter
    #[arg(long = "xtc-beta-base", default_value = "0.001")]
    pub(super) beta_base: f32,

    /// XTC head shadow cutoff frequency in Hz
    #[arg(long = "xtc-head-shadow-cutoff-hz", default_value = "4000.0")]
    pub(super) head_shadow_cutoff_hz: f32,

    /// XTC head shadow slope in dB/octave
    #[arg(long = "xtc-head-shadow-slope", default_value = "6.0")]
    pub(super) head_shadow_slope: f32,

    /// XTC beta low frequency boost
    #[arg(long = "xtc-beta-low-freq-boost", default_value = "10.0")]
    pub(super) beta_low_freq_boost: f32,

    /// XTC beta high frequency boost
    #[arg(long = "xtc-beta-high-freq-boost", default_value = "10.0")]
    pub(super) beta_high_freq_boost: f32,

    /// XTC maximum gain in dB
    #[arg(long = "xtc-max-gain-db", default_value = "12.0")]
    pub(super) max_gain_db: f32,

    /// XTC head offset X in meters
    #[arg(long = "xtc-head-offset-x", default_value = "0.0")]
    pub(super) head_offset_x: f32,

    /// XTC head offset Z in meters
    #[arg(long = "xtc-head-offset-z", default_value = "0.0")]
    pub(super) head_offset_z: f32,

    /// XTC head yaw in degrees
    #[arg(long = "xtc-head-yaw-deg", default_value = "0.0")]
    pub(super) head_yaw_deg: f32,

    /// XTC head tracking smoothing time in seconds
    #[arg(long = "xtc-head-tracking-smooth-s", default_value = "0.1")]
    pub(super) head_tracking_smooth_s: f32,

    /// Enable XTC spectral normalization
    #[arg(long = "xtc-spectral-normalization", default_value_t = true)]
    pub(super) spectral_normalization: bool,

    /// Enable XTC room reflections
    #[arg(long = "xtc-room-reflections", default_value_t = false)]
    pub(super) room_reflections: bool,

    /// XTC room impulse response file
    #[arg(long = "xtc-room-ir-file")]
    pub(super) room_ir_file: Option<PathBuf>,

    /// XTC room width in meters
    #[arg(long = "xtc-room-width-m", default_value = "4.0")]
    pub(super) room_width_m: f32,

    /// XTC room depth in meters
    #[arg(long = "xtc-room-depth-m", default_value = "5.0")]
    pub(super) room_depth_m: f32,

    /// XTC wall absorption coefficient (0.0-1.0)
    #[arg(long = "xtc-wall-absorption", default_value = "0.3")]
    pub(super) wall_absorption: f32,

    /// XTC reflection beta boost
    #[arg(long = "xtc-reflection-beta-boost", default_value = "3.0")]
    pub(super) reflection_beta_boost: f32,

    /// Bypass XTC filters
    #[arg(long = "xtc-bypass-filters", default_value_t = false)]
    pub(super) bypass_filters: bool,

    /// Bypass XTC spectral normalization
    #[arg(long = "xtc-bypass-spectral-normalization", default_value_t = false)]
    pub(super) bypass_spectral_normalization: bool,

    /// Bypass XTC Neumann refinement
    #[arg(long = "xtc-bypass-neumann-refinement", default_value_t = false)]
    pub(super) bypass_neumann_refinement: bool,

    /// Enable XTC auto gain
    #[arg(id = "xtc_auto_gain", long = "xtc-auto-gain", default_value_t = true)]
    pub(super) auto_gain: bool,

    /// XTC auto gain maximum in dB
    #[arg(
        id = "xtc_auto_gain_max_db",
        long = "xtc-auto-gain-max-db",
        default_value = "12.0"
    )]
    pub(super) auto_gain_max_db: f32,

    /// XTC auto gain smoothing time in ms
    #[arg(
        id = "xtc_auto_gain_smoothing_ms",
        long = "xtc-auto-gain-smoothing-ms",
        default_value = "100.0"
    )]
    pub(super) auto_gain_smoothing_ms: f32,

    /// Enable XTC pinna model
    #[arg(long = "xtc-pinna-model", default_value_t = false)]
    pub(super) pinna_model: bool,
}

#[derive(Debug, Clone, clap::Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent CLI flags preserve the plugin parameter surface"
)]
pub(super) struct DenoiserArgs {
    /// Enable denoiser plugin (Wiener filter with MCRA noise estimation)
    #[arg(id = "denoiser_enabled", long = "denoiser", default_value_t = false)]
    pub(super) enabled: bool,

    /// Denoiser noise reduction strength (0-40 dB)
    #[arg(long = "denoiser-reduction-db", default_value = "12.0")]
    pub(super) reduction_db: f32,

    /// Denoiser floor/minimum gain (-60 to -10 dB, prevents musical noise)
    #[arg(long = "denoiser-floor-db", default_value = "-30.0")]
    pub(super) floor_db: f32,

    /// Denoiser temporal smoothing (0.0-0.99)
    #[arg(
        id = "denoiser_smoothing",
        long = "denoiser-smoothing",
        default_value = "0.8"
    )]
    pub(super) smoothing: f32,

    /// Denoiser attack time (ms)
    #[arg(
        id = "denoiser_attack_ms",
        long = "denoiser-attack-ms",
        default_value = "5.0"
    )]
    pub(super) attack_ms: f32,

    /// Denoiser release time (ms)
    #[arg(
        id = "denoiser_release_ms",
        long = "denoiser-release-ms",
        default_value = "50.0"
    )]
    pub(super) release_ms: f32,

    /// Enable low-latency mode for denoiser (512 FFT vs 2048)
    #[arg(
        id = "denoiser_low_latency",
        long = "denoiser-low-latency",
        default_value_t = false
    )]
    pub(super) low_latency: bool,

    /// Enable denoiser polyphonic detection
    #[arg(long = "denoiser-polyphonic-detection", default_value_t = false)]
    pub(super) polyphonic_detection: bool,

    /// Denoiser MCRA `alpha_s` smoothing (0.0-1.0)
    #[arg(long = "denoiser-mcra-alpha-s", default_value = "0.9")]
    pub(super) mcra_alpha_s: f32,

    /// Denoiser MCRA `alpha_p` smoothing (0.0-1.0)
    #[arg(long = "denoiser-mcra-alpha-p", default_value = "0.7")]
    pub(super) mcra_alpha_p: f32,

    /// Denoiser MCRA L parameter (number of frames)
    #[arg(long = "denoiser-mcra-l", default_value = "50")]
    pub(super) mcra_l: usize,

    /// Denoiser MCRA delta parameter
    #[arg(long = "denoiser-mcra-delta", default_value = "5.0")]
    pub(super) mcra_delta: f32,

    /// Denoiser transparency (0.0-1.0, blends original signal)
    #[arg(long = "denoiser-transparency", default_value = "0.0")]
    pub(super) transparency: f32,

    /// Enable denoiser decision-directed estimator
    #[arg(long = "denoiser-dd-enabled", default_value_t = true)]
    pub(super) dd_enabled: bool,

    /// Denoiser decision-directed alpha (0.0-1.0)
    #[arg(long = "denoiser-dd-alpha", default_value = "0.98")]
    pub(super) dd_alpha: f32,

    /// Enable denoiser psychoacoustic masking
    #[arg(long = "denoiser-psychoacoustic-masking", default_value_t = true)]
    pub(super) psychoacoustic_masking: bool,

    /// Enable denoiser spectral (frequency-domain) gain smoothing
    #[arg(long = "denoiser-spectral-smoothing", default_value_t = true)]
    pub(super) spectral_smoothing_enabled: bool,

    /// Enable denoiser temporal (attack/release) gain smoothing
    #[arg(long = "denoiser-temporal-smoothing", default_value_t = true)]
    pub(super) temporal_smoothing_enabled: bool,

    /// Enable denoiser spectral subtraction
    #[arg(long = "denoiser-spectral-sub", default_value_t = false)]
    pub(super) spectral_sub_enabled: bool,

    /// Spectral subtraction oversubtraction factor (0.5-6.0)
    #[arg(long = "denoiser-spectral-sub-alpha", default_value = "2.0")]
    pub(super) spectral_sub_alpha: f32,

    /// Spectral subtraction floor (0.001-0.5)
    #[arg(long = "denoiser-spectral-sub-beta", default_value = "0.02")]
    pub(super) spectral_sub_beta: f32,

    /// Enable denoiser noise learning
    #[arg(long = "denoiser-learn-noise", default_value_t = false)]
    pub(super) learn_noise: bool,

    /// Use denoiser captured noise profile
    #[arg(long = "denoiser-use-captured-profile", default_value_t = false)]
    pub(super) use_captured_profile: bool,

    /// Clear denoiser captured noise profile
    #[arg(long = "denoiser-clear-profile", default_value_t = false)]
    pub(super) clear_profile: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct PndArgs {
    /// Enable PND (Polyphonic Note Detection) varispeed correction plugin
    #[arg(id = "pnd_enabled", long = "pnd", default_value_t = false)]
    pub(super) enabled: bool,

    /// PND correction strength (0.0-2.0, 1.0 = full correction)
    #[arg(long = "pnd-correction-strength", default_value = "1.0")]
    pub(super) correction_strength: f32,

    /// PND analysis window size in milliseconds (20-500)
    #[arg(long = "pnd-analysis-window-ms", default_value = "100.0")]
    pub(super) analysis_window_ms: f32,

    /// PND drift smoothing factor (0.001-1.0)
    #[arg(long = "pnd-drift-smoothing", default_value = "0.1")]
    pub(super) drift_smoothing: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct FletcherMunsonArgs {
    /// Enable Fletcher-Munson equal-loudness compensation
    #[arg(id = "fm_enabled", long = "fletcher-munson", default_value_t = false)]
    pub(super) enabled: bool,

    /// Fletcher-Munson reference level in dB (-40 to 0, default -14 ≈ 80 dB SPL)
    #[arg(long = "fm-reference-level-db", default_value = "-14.0")]
    pub(super) reference_level_db: f32,

    /// Fletcher-Munson smoothing time in ms (1-200)
    #[arg(long = "fm-smoothing-ms", default_value = "30.0")]
    pub(super) smoothing_ms: f32,

    /// Fletcher-Munson band 1 frequency in Hz
    #[arg(long = "fm-band1-freq", default_value = "60.0")]
    pub(super) band1_freq: f64,

    /// Fletcher-Munson band 1 Q factor
    #[arg(long = "fm-band1-q", default_value = "0.5")]
    pub(super) band1_q: f64,

    /// Fletcher-Munson band 1 max gain in dB
    #[arg(long = "fm-band1-max-gain", default_value = "15.0")]
    pub(super) band1_max_gain: f64,

    /// Fletcher-Munson band 1 slope
    #[arg(long = "fm-band1-slope", default_value = "0.6")]
    pub(super) band1_slope: f64,

    /// Fletcher-Munson band 2 frequency in Hz
    #[arg(long = "fm-band2-freq", default_value = "250.0")]
    pub(super) band2_freq: f64,

    /// Fletcher-Munson band 2 Q factor
    #[arg(long = "fm-band2-q", default_value = "0.707")]
    pub(super) band2_q: f64,

    /// Fletcher-Munson band 2 max gain in dB
    #[arg(long = "fm-band2-max-gain", default_value = "8.0")]
    pub(super) band2_max_gain: f64,

    /// Fletcher-Munson band 2 slope
    #[arg(long = "fm-band2-slope", default_value = "0.4")]
    pub(super) band2_slope: f64,

    /// Fletcher-Munson band 3 frequency in Hz
    #[arg(long = "fm-band3-freq", default_value = "3500.0")]
    pub(super) band3_freq: f64,

    /// Fletcher-Munson band 3 Q factor
    #[arg(long = "fm-band3-q", default_value = "1.0")]
    pub(super) band3_q: f64,

    /// Fletcher-Munson band 3 max gain in dB
    #[arg(long = "fm-band3-max-gain", default_value = "4.0")]
    pub(super) band3_max_gain: f64,

    /// Fletcher-Munson band 3 slope
    #[arg(long = "fm-band3-slope", default_value = "0.2")]
    pub(super) band3_slope: f64,

    /// Fletcher-Munson band 4 frequency in Hz
    #[arg(long = "fm-band4-freq", default_value = "12000.0")]
    pub(super) band4_freq: f64,

    /// Fletcher-Munson band 4 Q factor
    #[arg(long = "fm-band4-q", default_value = "0.707")]
    pub(super) band4_q: f64,

    /// Fletcher-Munson band 4 max gain in dB
    #[arg(long = "fm-band4-max-gain", default_value = "6.0")]
    pub(super) band4_max_gain: f64,

    /// Fletcher-Munson band 4 slope
    #[arg(long = "fm-band4-slope", default_value = "0.3")]
    pub(super) band4_slope: f64,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct ConvolutionArgs {
    /// Enable convolution plugin (FIR/impulse response processing)
    #[arg(
        id = "convolution_enabled",
        long = "convolution",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Path to impulse response file (required when --convolution is enabled)
    #[arg(long = "convolution-ir-file")]
    pub(super) ir_file: Option<PathBuf>,

    /// Convolution wet/dry mix (0.0 to 1.0)
    #[arg(
        id = "convolution_mix",
        long = "convolution-mix",
        default_value = "1.0"
    )]
    pub(super) mix: f32,

    /// Convolution gain in dB (-20 to 20)
    #[arg(
        id = "convolution_gain_db",
        long = "convolution-gain-db",
        default_value = "0.0"
    )]
    pub(super) gain_db: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct SpectrumAnalyzerArgs {
    /// Enable spectrum analyzer plugin
    #[arg(
        id = "spectrum_enabled",
        long = "spectrum-analyzer",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Spectrum analyzer number of frequency bins
    #[arg(long = "spectrum-num-bins", default_value = "30")]
    pub(super) num_bins: usize,

    /// Spectrum analyzer minimum frequency in Hz
    #[arg(long = "spectrum-min-freq", default_value = "20.0")]
    pub(super) min_freq: f32,

    /// Spectrum analyzer maximum frequency in Hz
    #[arg(long = "spectrum-max-freq", default_value = "20000.0")]
    pub(super) max_freq: f32,

    /// Spectrum analyzer smoothing factor (0.0-1.0)
    #[arg(
        id = "spectrum_smoothing",
        long = "spectrum-smoothing",
        default_value = "0.7"
    )]
    pub(super) smoothing: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct ChannelMuteSoloArgs {
    /// Enable channel mute/solo plugin
    #[arg(
        id = "mute_solo_enabled",
        long = "channel-mute-solo",
        default_value_t = false
    )]
    pub(super) enabled: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct ABCompareArgs {
    /// Enable A/B comparison plugin
    #[arg(
        id = "ab_compare_enabled",
        long = "ab-compare",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Enable A/B auto-gain loudness matching
    #[arg(id = "ab_auto_gain", long = "ab-auto-gain", default_value_t = true)]
    pub(super) auto_gain: bool,

    /// A/B bypass (output original input)
    #[arg(long = "ab-bypass", default_value_t = false)]
    pub(super) bypass: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct BandSplitArgs {
    /// Enable band-split plugin (splits audio into low/high bands)
    #[arg(
        id = "band_split_enabled",
        long = "band-split",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Band-split crossover frequency in Hz (20-20000)
    #[arg(long = "band-split-frequency", default_value = "300.0")]
    pub(super) frequency: f64,

    /// Band-split crossover type (LR24 or LR48)
    #[arg(long = "band-split-crossover-type", default_value = "LR24")]
    pub(super) crossover_type: String,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct BandMergeArgs {
    /// Enable band-merge plugin (merges frequency bands)
    #[arg(
        id = "band_merge_enabled",
        long = "band-merge",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Number of bands to merge (2-8)
    #[arg(long = "band-merge-bands", default_value = "2")]
    pub(super) bands: usize,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct DownmixArgs {
    /// Enable downmix plugin (phase-coherent surround to stereo)
    #[arg(id = "downmix_enabled", long = "downmix", default_value_t = false)]
    pub(super) enabled: bool,

    /// Input speaker layout for the downmix (required for ambiguous 8-, 10-,
    /// and 12-channel inputs when no upstream plugin declares the layout)
    #[arg(id = "downmix_input_layout", long = "downmix-input-layout")]
    pub(super) input_layout: Option<String>,

    /// Downmix center channel gain in dB (-12 to 0)
    #[arg(long = "downmix-center-gain-db", default_value = "-3.0")]
    pub(super) center_gain_db: f32,

    /// Downmix surround channels gain in dB (-12 to 0)
    #[arg(long = "downmix-surround-gain-db", default_value = "-3.0")]
    pub(super) surround_gain_db: f32,

    /// Downmix height channels gain in dB (-60 to 0)
    #[arg(long = "downmix-height-gain-db", default_value = "-6.0")]
    pub(super) height_gain_db: f32,

    /// Downmix LFE channel gain in dB (-60 to 0)
    #[arg(long = "downmix-lfe-gain-db", default_value = "-10.0")]
    pub(super) lfe_gain_db: f32,

    /// Enable phase-coherent downmixing
    #[arg(long = "downmix-phase-coherence", default_value_t = false)]
    pub(super) phase_coherence: bool,

    /// Downmix phase blend low frequency in Hz
    #[arg(long = "downmix-phase-blend-low-hz", default_value = "500.0")]
    pub(super) phase_blend_low_hz: f32,

    /// Downmix phase blend high frequency in Hz
    #[arg(long = "downmix-phase-blend-high-hz", default_value = "2000.0")]
    pub(super) phase_blend_high_hz: f32,

    /// Enable ITU-R BS.775 standard downmix mode
    #[arg(long = "downmix-itu-mode", default_value_t = false)]
    pub(super) itu_mode: bool,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct MonoToStereoArgs {
    /// Enable mono-to-stereo conversion plugin
    #[arg(
        id = "mono_to_stereo_enabled",
        long = "mono-to-stereo",
        default_value_t = false
    )]
    pub(super) enabled: bool,

    /// Stereo width (0.0 to 1.0)
    #[arg(
        id = "mono_to_stereo_width",
        long = "mono-to-stereo-width",
        default_value = "0.5"
    )]
    pub(super) stereo_width: f32,

    /// Haas effect delay in ms (0.0 to 5.0)
    #[arg(long = "mono-to-stereo-haas-delay-ms", default_value = "1.5")]
    pub(super) haas_delay_ms: f32,

    /// Enable complementary EQ decorrelation
    #[arg(long = "mono-to-stereo-comp-eq", default_value_t = false)]
    pub(super) enable_comp_eq: bool,

    /// Complementary EQ depth in dB (0.0 to 3.0)
    #[arg(long = "mono-to-stereo-comp-eq-depth-db", default_value = "1.0")]
    pub(super) comp_eq_depth_db: f32,

    /// Decorrelation low frequency in Hz (100-500)
    #[arg(long = "mono-to-stereo-decor-low-hz", default_value = "300.0")]
    pub(super) decor_low_hz: f32,

    /// Decorrelation high frequency in Hz (1000-5000)
    #[arg(long = "mono-to-stereo-decor-high-hz", default_value = "2000.0")]
    pub(super) decor_high_hz: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct CrossfeedArgs {
    /// Enable crossfeed plugin (headphone crossfeed for speaker-like listening)
    #[arg(id = "crossfeed_enabled", long = "crossfeed", default_value_t = false)]
    pub(super) enabled: bool,

    /// Crossfeed mode: bauer, meier, multiband (default: bauer)
    #[arg(long = "crossfeed-mode", default_value = "bauer")]
    pub(super) mode: String,

    /// Crossfeed preset: default, cmoy, meier, multiband (default: default)
    #[arg(long = "crossfeed-preset", default_value = "default")]
    pub(super) preset: String,

    /// Crossfeed wet/dry mix (0.0 to 1.0)
    #[arg(id = "crossfeed_mix", long = "crossfeed-mix", default_value = "1.0")]
    pub(super) mix: f32,

    /// Bauer mode: crossfeed cutoff frequency in Hz (400-1000)
    #[arg(long = "crossfeed-bauer-fcut-hz", default_value = "700.0")]
    pub(super) bauer_fcut_hz: f32,

    /// Bauer mode: crossfeed feed level in dB (0-15)
    #[arg(long = "crossfeed-bauer-feed-db", default_value = "4.5")]
    pub(super) bauer_feed_db: f32,

    /// Meier mode: crossfeed level (0-100)
    #[arg(long = "crossfeed-meier-level", default_value = "30.0")]
    pub(super) meier_level: f32,

    /// Multiband mode: low band crossover frequency in Hz (50-500)
    #[arg(long = "crossfeed-mb-low-freq-hz", default_value = "150.0")]
    pub(super) mb_low_freq_hz: f32,

    /// Multiband mode: mid-high crossover frequency in Hz (2000-15000)
    #[arg(long = "crossfeed-mb-mid-high-freq-hz", default_value = "5700.0")]
    pub(super) mb_mid_high_freq_hz: f32,

    /// Multiband mode: low band feed level in dB (-20 to 0)
    #[arg(long = "crossfeed-mb-low-feed-db", default_value = "0.0")]
    pub(super) mb_low_feed_db: f32,

    /// Multiband mode: mid band feed level in dB (0-15)
    #[arg(long = "crossfeed-mb-mid-feed-db", default_value = "6.0")]
    pub(super) mb_mid_feed_db: f32,

    /// Multiband mode: high band feed level in dB (0-15)
    #[arg(long = "crossfeed-mb-high-feed-db", default_value = "3.0")]
    pub(super) mb_high_feed_db: f32,

    /// Enable crossfeed auto-gain
    #[arg(long = "crossfeed-autogain", default_value_t = false)]
    pub(super) autogain: bool,

    /// Crossfeed auto-gain target LUFS
    #[arg(long = "crossfeed-autogain-target-lufs", default_value = "-18.0")]
    pub(super) autogain_target_lufs: f32,

    /// Crossfeed auto-gain maximum gain in dB
    #[arg(long = "crossfeed-autogain-max-gain-db", default_value = "12.0")]
    pub(super) autogain_max_gain_db: f32,

    /// Crossfeed auto-gain smoothing time in ms
    #[arg(long = "crossfeed-autogain-smoothing-ms", default_value = "100.0")]
    pub(super) autogain_smoothing_ms: f32,

    /// Crossfeed ITD (interaural time delay) in ms
    #[arg(long = "crossfeed-itd-delay-ms", default_value = "0.0")]
    pub(super) itd_delay_ms: f32,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct MatrixArgs {
    /// Enable matrix mixer plugin (channel routing matrix)
    #[arg(id = "matrix_enabled", long = "matrix", default_value_t = false)]
    pub(super) enabled: bool,

    /// Matrix output channel count (defaults to input channel count)
    #[arg(long = "matrix-output-channels")]
    pub(super) output_channels: Option<usize>,

    /// Matrix coefficients as semicolon-separated rows of comma-separated gains.
    /// Each row corresponds to an output channel, each value is the gain from
    /// the corresponding input channel. Uses linear gain (1.0 = unity).
    ///
    /// Example for stereo identity: "1.0,0.0;0.0,1.0"
    /// Example for mono downmix: "0.5,0.5"
    /// Example for L/R swap: "0.0,1.0;1.0,0.0"
    #[arg(long = "matrix-coefficients")]
    pub(super) coefficients: Option<String>,
}

#[derive(Debug, Clone, clap::Args)]
pub(super) struct PluginArgs {
    #[command(flatten)]
    pub(super) upmixer: UpmixerArgs,
    #[command(flatten)]
    pub(super) aae: AaeArgs,
    #[command(flatten)]
    pub(super) binaural: BinauralArgs,
    #[command(flatten)]
    pub(super) gain: GainArgs,
    #[command(flatten)]
    pub(super) compressor: CompressorArgs,
    #[command(flatten)]
    pub(super) gate: GateArgs,
    #[command(flatten)]
    pub(super) limiter: LimiterArgs,
    #[command(flatten)]
    pub(super) expander: ExpanderArgs,
    #[command(flatten)]
    pub(super) multiband_compressor: MultibandCompressorArgs,
    #[command(flatten)]
    pub(super) multiband_expander: MultibandExpanderArgs,
    #[command(flatten)]
    pub(super) xtc: XtcArgs,
    #[command(flatten)]
    pub(super) denoiser: DenoiserArgs,
    #[command(flatten)]
    pub(super) pnd: PndArgs,
    #[command(flatten)]
    pub(super) fletcher_munson: FletcherMunsonArgs,
    #[command(flatten)]
    pub(super) convolution: ConvolutionArgs,
    #[command(flatten)]
    pub(super) spectrum_analyzer: SpectrumAnalyzerArgs,
    #[command(flatten)]
    pub(super) channel_mute_solo: ChannelMuteSoloArgs,
    #[command(flatten)]
    pub(super) ab_compare: ABCompareArgs,
    #[command(flatten)]
    pub(super) band_split: BandSplitArgs,
    #[command(flatten)]
    pub(super) band_merge: BandMergeArgs,
    #[command(flatten)]
    pub(super) downmix: DownmixArgs,
    #[command(flatten)]
    pub(super) mono_to_stereo: MonoToStereoArgs,
    #[command(flatten)]
    pub(super) crossfeed: CrossfeedArgs,
    #[command(flatten)]
    pub(super) matrix: MatrixArgs,
}

#[derive(Parser)]
#[command(name = "sotf_player")]
#[command(about = "Audio player with EQ, upmixing, and LUFS monitoring", long_about = None)]
pub(super) struct Cli {
    /// Show full URLs (including any embedded secrets) in error output.
    /// Debug escape hatch for diagnosing stream failures; off by default so
    /// tokens and API keys stay redacted on stderr and in log files.
    #[arg(long, global = true, default_value_t = false)]
    pub(super) show_urls: bool,

    #[command(subcommand)]
    pub(super) command: Commands,
}

#[derive(Subcommand)]
pub(super) enum Commands {
    /// Inspect or explicitly approve a remote HTTPS certificate
    TrustServer {
        /// Remote HTTPS URL
        url: String,
        /// Use a specific SOTF configuration directory
        #[arg(long)]
        config_dir: Option<PathBuf>,
        /// Approve this SHA-256 fingerprint after verifying it with the server
        #[arg(long)]
        fingerprint: Option<String>,
        /// Replace this currently trusted fingerprint (requires --fingerprint)
        #[arg(long, requires = "fingerprint")]
        replace: Option<String>,
    },
    /// List available audio devices
    Devices,

    /// Analyze an audio file and print `ReplayGain` data (gain and peak)
    #[command(name = "replay-gain")]
    ReplayGain {
        /// Path to audio file (supports WAV, FLAC, MP3, AAC/M4A, Vorbis/OGG, AIFF)
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },

    /// Play an audio file using the streaming decoder (supports seeking and LUFS)
    Play {
        /// Path to audio file (supports WAV, FLAC, MP3, AAC/M4A, Vorbis/OGG, AIFF)
        #[arg(value_name = "FILE")]
        file: PathBuf,

        /// Output device name (optional, uses default)
        #[arg(short, long)]
        device: Option<String>,

        /// EQ filters: "freq:q:gain" (Peak) or "type:freq:q:gain"
        ///
        /// Filter types: PK/PEAK, LS/LOWSHELF, HS/HIGHSHELF, LP/LOWPASS, HP/HIGHPASS, NO/NOTCH, BP/BANDPASS
        ///
        /// Examples: "1000:1.5:3.0" (Peak +3dB), "LS:100:0.7:-2.0" (Lowshelf -2dB), "HP:80:0.707:0"
        #[arg(short, long = "filter", value_name = "FILTER")]
        filters: Vec<String>,

        /// Hardware output channel mapping: "input_channels->output_channels"
        ///
        /// Maps input channels to specific hardware output channels. Use "_" for gaps.
        ///
        /// Examples:
        ///   "1,2->9,10"                 - Route stereo to hardware channels 9,10
        ///   "1,2,3,4,5->1,2,3,_,5,6"    - Route 5ch with gap (skip channel 4 position)
        ///   "1,2,3,4,5,6->13,14,15,16,17,18"  - Route 5.1 to channels 13-18
        #[arg(long = "hwaudio-play")]
        hwaudio_play: Option<String>,

        /// Duration to play in seconds (0 = play until stopped)
        #[arg(short = 't', long, default_value = "0")]
        duration: u64,

        /// Start playback at specific time (seconds)
        #[arg(short = 's', long, default_value = "0")]
        start_time: f64,

        /// DEPRECATED: no-op. Buffer chunk size is fixed by the engine; this flag
        /// has been ignored for several releases and will be removed in a future
        /// version. Kept here only so existing scripts do not fail to parse.
        #[arg(long = "buffer-chunks", hide = true)]
        _buffer_chunks: Option<usize>,

        /// Enable real-time LUFS monitoring (prints momentary/short-term loudness)
        #[arg(long = "lufs", alias = "monitor-lufs", default_value_t = false)]
        lufs: bool,

        /// Loudness compensation: 2 or 3 floats: REF LOW \[HIGH\] (dB; REF -100..20, boosts 0..20)
        #[arg(long = "loudness-compensation", value_name = "REF,LOW[,HIGH]", value_parser = clap::value_parser!(f64), value_delimiter = ',')]
        loudness_compensation: Option<Vec<f64>>,

        /// Enable loudness compensation auto-gain
        #[arg(long = "loudness-auto-gain", default_value_t = false)]
        loudness_auto_gain: bool,

        /// Loudness compensation auto-gain maximum in dB
        #[arg(long = "loudness-auto-gain-max-db", default_value = "12.0")]
        loudness_auto_gain_max_db: f32,

        /// Loudness compensation auto-gain smoothing time in ms
        #[arg(long = "loudness-auto-gain-smoothing-ms", default_value = "100.0")]
        loudness_auto_gain_smoothing_ms: f32,

        /// Use rack mode with specified plugin order (matches GPUI app plugin behavior)
        ///
        /// Available plugins: eq, upmixer, binaural, loudness, expander, compressor,
        /// single-compressor, gate, limiter, mb-compressor, mb-expander, xtc, denoiser,
        /// pnd, fletcher-munson/fm, gain, convolution/ir, spectrum/spectrum-analyzer,
        /// channel-mute-solo/mute-solo, ab-compare/ab, band-split, band-merge,
        /// downmix, mono-to-stereo, crossfeed, matrix, lufs
        ///
        /// Example: --rack upmixer,eq,lufs
        #[arg(long = "rack", value_name = "PLUGIN", value_delimiter = ',')]
        rack: Vec<String>,

        #[command(flatten)]
        plugins: Box<PluginArgs>,
    },

    /// Get current playback status or library summary
    Status {
        /// Path to the library SQLite database
        #[arg(short, long)]
        db: Option<PathBuf>,
    },

    /// Manage the music library
    Library {
        /// Path to the library SQLite database
        #[arg(short, long)]
        db: PathBuf,

        #[command(subcommand)]
        action: LibraryAction,
    },

    /// Export a secret-safe diagnostics bundle or print a "why no audio" diagnosis
    Diagnostics {
        /// Output path for the JSON bundle
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Print a compact "why no audio" diagnosis instead of the full bundle
        #[arg(long)]
        why_no_audio: bool,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub(super) enum LibraryAction {
    /// List library summary statistics
    List,

    /// Search tracks by title/artist/album and print matching album IDs
    Search {
        /// Search query
        query: String,
    },
}
