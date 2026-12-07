use super::super::types::SpeakerConfigType;
use super::callback_config::CallbackConfig;
use super::optimize::optimize_dba;
use super::optimize::optimize_multidriver;
use super::optimize::optimize_multisub;
use super::optimize::optimize_single_driver;
use super::speaker_optimization_config::SpeakerOptimizationConfig;
use super::speaker_optimization_config_ext::SpeakerOptimizationConfigExt;
use super::speaker_optimization_result::SpeakerOptimizationResult;
use super::speaker_optimization_result::generate_dummy_result;
use super::types::MeasurementInput;
use super::types::SpeakerConfigTypeExt;
use super::types::SpeakerOptimizationCallback;

/// Run speaker optimization with callback support
///
/// # Errors
/// Returns an error if measurement loading, configuration validation, or optimization fails.
pub fn run_speaker_optimization_with_callback(
    config: &SpeakerOptimizationConfig,
    callback: Option<SpeakerOptimizationCallback>,
) -> Result<SpeakerOptimizationResult, String> {
    match config.config_type {
        SpeakerConfigType::Single => {
            let input = config
                .main_measurement
                .as_ref()
                .ok_or("Single-driver config requires main_measurement")?;
            optimize_single_driver(input, config, callback)
        }
        SpeakerConfigType::MultiDriver => {
            if config.driver_measurements.is_empty() {
                return Err("Multi-driver config requires driver_measurements".to_string());
            }
            optimize_multidriver(&config.driver_measurements, config, callback)
        }
    }
}

/// Run extended speaker optimization (includes multi-sub and DBA)
///
/// # Errors
/// Returns an error if measurement loading, configuration validation, or optimization fails.
pub fn run_speaker_optimization_extended(
    config: &SpeakerOptimizationConfigExt,
    callback: Option<SpeakerOptimizationCallback>,
) -> Result<SpeakerOptimizationResult, String> {
    match config.config_type {
        SpeakerConfigTypeExt::Single => {
            let input = config
                .main_measurement
                .as_ref()
                .ok_or("Single-driver config requires main_measurement")?;
            let simple_config = SpeakerOptimizationConfig {
                config_type: SpeakerConfigType::Single,
                main_measurement: Some(input.clone()),
                driver_measurements: Vec::new(),
                crossover_type: None,
                crossover_freq_hints: Vec::new(),
                args: config.args.clone(),
                callback_config: config.callback_config.clone(),
                target: config.target.clone(),
            };
            optimize_single_driver(input, &simple_config, callback)
        }
        SpeakerConfigTypeExt::MultiDriver => {
            if config.driver_measurements.is_empty() {
                return Err("Multi-driver config requires driver_measurements".to_string());
            }
            let simple_config = SpeakerOptimizationConfig {
                config_type: SpeakerConfigType::MultiDriver,
                main_measurement: None,
                driver_measurements: config.driver_measurements.clone(),
                crossover_type: config.crossover_type,
                crossover_freq_hints: config.crossover_freq_hints.clone(),
                args: config.args.clone(),
                callback_config: config.callback_config.clone(),
                target: config.target.clone(),
            };
            optimize_multidriver(&config.driver_measurements, &simple_config, callback)
        }
        SpeakerConfigTypeExt::MultiSub => {
            optimize_multisub(&config.driver_measurements, config, callback)
        }
        SpeakerConfigTypeExt::Dba => optimize_dba(config, callback),
    }
}

/// Backward-compatible entry point
///
/// # Errors
/// Returns an error if measurement loading, configuration validation, or optimization fails.
pub fn run_speaker_optimization(
    speaker_model: &str,
    args: &autoeq_core::optim_types::OptimizationConfig,
) -> Result<SpeakerOptimizationResult, String> {
    // Check for dummy speaker (for testing)
    if speaker_model == "Dummy Speaker" {
        return Ok(generate_dummy_result());
    }

    let config = SpeakerOptimizationConfig {
        config_type: SpeakerConfigType::Single,
        main_measurement: Some(MeasurementInput::Spinorama {
            speaker: speaker_model.to_string(),
            version: "asr".to_string(),
            measurement: "CEA2034".to_string(),
            curve_name: args.curve_name.clone(),
        }),
        driver_measurements: Vec::new(),
        crossover_type: None,
        crossover_freq_hints: Vec::new(),
        args: args.clone(),
        callback_config: Some(CallbackConfig::default()),
        target: None,
    };

    run_speaker_optimization_with_callback(&config, None)
}
