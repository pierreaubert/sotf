use clap::Parser;
use sotf_audio::LoudnessCompensation;
use sotf_audio::run_preflight_checks;
use std::fs::OpenOptions;

#[path = "sotf_player_cli/build.rs"]
mod build;
#[path = "sotf_player_cli/create.rs"]
mod create;
#[path = "sotf_player_cli/diagnostics.rs"]
mod diagnostics;
#[path = "error_output.rs"]
mod error_output;
#[path = "sotf_player_cli/library.rs"]
mod library;
#[path = "sotf_player_cli/misc.rs"]
mod misc;
#[path = "sotf_player_cli/parse.rs"]
mod parse;
#[cfg(test)]
#[path = "sotf_player_cli/tests.rs"]
mod tests;
#[path = "sotf_player_cli/types.rs"]
mod types;

use build::play_stream;
use diagnostics::run_diagnostics_command;
use error_output::redact_secrets;
use library::run_library_command;
use library::run_status_command;
use misc::list_devices;
use parse::parse_loudness_compensation;
use types::Cli;
use types::Commands;

#[expect(
    clippy::too_many_lines,
    reason = "The command dispatcher handles every top-level CLI command"
)]
fn main() {
    let cli = Cli::parse();
    error_output::set_show_urls(cli.show_urls);

    // Log to file when possible, but fall back to stderr if the current
    // directory is read-only (e.g. running from `/` or as a systemd unit).
    // Users can override the log path with the SOTF_CLI_LOG env var.
    let log_path =
        std::env::var("SOTF_CLI_LOG").unwrap_or_else(|_| "sotf_cli_player.log".to_string());
    let mut builder = env_logger::Builder::from_default_env();
    builder
        .filter_level(log::LevelFilter::Debug)
        .filter_module("symphonia_core", log::LevelFilter::Warn);
    match OpenOptions::new().create(true).append(true).open(&log_path) {
        Ok(log_file) => {
            builder.target(env_logger::Target::Pipe(Box::new(log_file)));
        }
        Err(e) => {
            eprintln!(
                "Warning: could not open log file {log_path:?}: {e}; falling back to stderr."
            );
            builder.target(env_logger::Target::Stderr);
        }
    }
    builder.init();

    log::info!("SOTF CLI Player starting...");

    // Run pre-flight checks before initializing the player
    if matches!(cli.command, Commands::Play { .. })
        && let Err(e) = run_preflight_checks()
    {
        let e = redact_secrets(&e.to_string());
        eprintln!("\nPre-flight check failed:\n");
        eprintln!("{e}\n");
        log::error!("Pre-flight check failed: {e}");
        std::process::exit(1);
    }

    match cli.command {
        Commands::TrustServer {
            url,
            fingerprint,
            replace,
            config_dir,
        } => {
            if let Some(dir) = config_dir {
                sotf_audio_player::config::set_config_dir_override(dir);
            }
            if let Err(error) =
                diagnostics::trust_server(&url, fingerprint.as_deref(), replace.as_deref())
            {
                eprintln!("Certificate trust failed: {error}");
                std::process::exit(1);
            }
        }
        Commands::Devices => {
            if let Err(e) = list_devices() {
                let e = redact_secrets(&e.clone());
                log::error!("Error: {e}");
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        Commands::ReplayGain { file } => match sotf_audio::replaygain::analyze_file(&file) {
            Ok(info) => {
                let msg = format!(
                    "ReplayGain analysis:\n  File: {}\n  Gain: {:+.2} dB\n  Peak: {:.6}",
                    file.display(),
                    info.gain,
                    info.peak
                );
                log::info!("{msg}");
                println!("{msg}");
            }
            Err(e) => {
                let e = redact_secrets(&e.to_string());
                log::error!("Error: {e}");
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        },
        Commands::Play {
            file,
            device,
            filters,
            hwaudio_play,
            duration,
            start_time,
            _buffer_chunks: buffer_chunks,
            lufs,
            loudness_compensation,
            loudness_auto_gain,
            loudness_auto_gain_max_db,
            loudness_auto_gain_smoothing_ms,
            rack,
            plugins,
        } => {
            if buffer_chunks.is_some() {
                let msg = "Warning: --buffer-chunks is deprecated and currently has no effect.";
                log::warn!("{msg}");
                eprintln!("{msg}");
            }

            // Filter specs are parsed inside `play_stream`, after the audio
            // source is loaded, so biquad coefficients use the negotiated
            // device/file sample rate instead of a hard-coded rate.
            // Parse loudness compensation
            let loudness: Option<LoudnessCompensation> = match loudness_compensation {
                Some(ref vals) => parse_loudness_compensation(vals).unwrap_or_else(|e| {
                    let e = redact_secrets(&e.clone());
                    log::error!("Error in --loudness-compensation: {e}");
                    eprintln!("Error in --loudness-compensation: {e}");
                    std::process::exit(1);
                }),
                None => None,
            };

            if let Err(e) = play_stream(
                &file,
                device.as_deref(),
                &filters,
                duration,
                start_time,
                hwaudio_play.as_deref(),
                lufs,
                loudness.as_ref(),
                loudness_auto_gain,
                loudness_auto_gain_max_db,
                loudness_auto_gain_smoothing_ms,
                &rack,
                &plugins,
            ) {
                let e = redact_secrets(&e.clone());
                log::error!("Error: {e}");
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        Commands::Status { db } => {
            if let Some(db_path) = db {
                if let Err(e) = run_status_command(&db_path) {
                    let e = redact_secrets(&e.clone());
                    log::error!("Error: {e}");
                    eprintln!("Error: {e}");
                    std::process::exit(1);
                }
            } else {
                // Without `--db` there is nothing to query: say so on stdout
                // (not just the log) and exit non-zero so scripts can detect
                // the missing argument instead of mistaking silence for health.
                let msg = "Status requires --db <PATH> (no running manager query yet implemented)";
                log::error!("{msg}");
                println!("{msg}");
                std::process::exit(2);
            }
        }
        Commands::Library { db, action } => {
            if let Err(e) = run_library_command(&db, &action) {
                let e = redact_secrets(&e.clone());
                log::error!("Error: {e}");
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        Commands::Diagnostics {
            output,
            why_no_audio,
        } => {
            if let Err(e) = run_diagnostics_command(output, why_no_audio) {
                let e = redact_secrets(&e.to_string());
                log::error!("Error: {e}");
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
    }
}
