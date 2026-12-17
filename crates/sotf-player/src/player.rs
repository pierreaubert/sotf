use sotf_audio::decoder::AudioSource;
use sotf_audio::engine::{PluginConfig, StreamMetadata};
use sotf_audio::manager::{AudioEngineManager, StreamingEvent, StreamingState};
use std::path::PathBuf;
use std::sync::Arc;

mod types;

pub use types::*;

use types::SavedPlaybackConfig;

pub struct Player {
    manager: AudioEngineManager,
    /// Current graph retained across source starts, switches, and recovery.
    playback_graph: Option<sotf_audio::engine::PluginGraphConfig>,
    /// Config saved at each `load_and_play_at` for crash recovery.
    saved_config: Option<SavedPlaybackConfig>,
    /// How many times we've restarted for the current track (max 1).
    restart_count: u32,
    /// One-shot flag: engine was restarted, cleared after `get_playback_state` returns it.
    engine_restarted_flag: bool,
    /// One-shot flag: engine crashed fatally (second crash). Cleared after
    /// `get_playback_state` returns it, mirroring `engine_restarted_flag`.
    /// Also reset on `stop` / `load_and_play_at` / `load_and_play_source_at` /
    /// `switch_to_source_at` to keep the flag clean across track loads.
    engine_fatal_flag: bool,
}

impl Player {
    /// Select device-free output for this player's development workflows.
    ///
    /// File decoding, DSP, transport and output metering remain active. This
    /// setting is available only with development/test features and must be
    /// changed before starting playback.
    ///
    /// # Errors
    /// Returns an error if an engine is already active.
    #[cfg(any(feature = "dev-api", feature = "testing"))]
    pub fn set_test_output_enabled(
        &mut self,
        enabled: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.manager
            .set_test_output_enabled(enabled)
            .map_err(Into::into)
    }

    #[must_use]
    pub fn new() -> Self {
        Self {
            manager: AudioEngineManager::with_signal_watching(true),
            playback_graph: None,
            saved_config: None,
            restart_count: 0,
            engine_restarted_flag: false,
            engine_fatal_flag: false,
        }
    }

    /// Load and play.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn load_and_play(
        &mut self,
        path: PathBuf,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.load_and_play_at(path, plugins, output_channels, output_device, None)
    }

    /// Load and play at.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn load_and_play_at(
        &mut self,
        path: PathBuf,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
        position: Option<f64>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.load_and_play_source_at(
            AudioSource::File(path),
            plugins,
            output_channels,
            output_device,
            position,
        )
    }

    /// Load and play any audio source (file, URL, or service stream).
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn load_and_play_source(
        &mut self,
        source: AudioSource,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.load_and_play_source_at(source, plugins, output_channels, output_device, None)
    }

    /// Load and play any audio source at a specific position.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn load_and_play_source_at(
        &mut self,
        source: AudioSource,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
        position: Option<f64>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Save config for potential crash recovery
        self.saved_config = Some(SavedPlaybackConfig {
            source: Arc::new(source.clone()),
            plugins: Arc::from(plugins.clone().into_boxed_slice()),
            output_channels,
            output_device: output_device.as_deref().map(Arc::from),
            last_position_secs: position.unwrap_or(0.0),
        });
        self.restart_count = 0;
        self.engine_restarted_flag = false;
        self.engine_fatal_flag = false;

        // Stop current playback if any
        self.manager.stop()?;

        // Load the source (file, URL, or service stream)
        self.manager.load_source(source)?;

        // Start playback with plugins and specified output device
        self.manager.start_playback_with_graph_at(
            output_device,
            plugins,
            output_channels,
            position,
            self.playback_graph.clone(),
        )?;

        Ok(())
    }

    /// Switch the current engine to another compatible source without tearing
    /// down the output stream. This keeps manual queue jumps from taking the
    /// harsher stop/load/start path used when the engine format must change.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Preserve owned command inputs in the public playback API "
    )]
    pub fn switch_to_source_at(
        &mut self,
        source: AudioSource,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
        position: Option<f64>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(config) = &self.saved_config
            && (config.output_channels != output_channels
                || config.output_device.as_deref() != output_device.as_deref())
        {
            let mut mismatches = Vec::new();
            if config.output_channels != output_channels {
                mismatches.push(format!(
                    "output_channels: saved={} requested={}",
                    config.output_channels, output_channels
                ));
            }
            if config.output_device.as_deref() != output_device.as_deref() {
                mismatches.push(format!(
                    "output_device: saved={:?} requested={:?}",
                    config.output_device.as_deref(),
                    output_device
                ));
            }
            return Err(format!(
                "Smooth source switch requires the same output configuration ({})",
                mismatches.join(", ")
            )
            .into());
        }

        self.saved_config = Some(SavedPlaybackConfig {
            source: Arc::new(source.clone()),
            plugins: Arc::from(plugins.clone().into_boxed_slice()),
            output_channels,
            output_device: output_device.as_deref().map(Arc::from),
            last_position_secs: position.unwrap_or(0.0),
        });
        self.restart_count = 0;
        self.engine_restarted_flag = false;
        self.engine_fatal_flag = false;

        if let Some(graph) = &self.playback_graph {
            self.manager.update_plugin_graph(graph.clone())?;
        } else {
            self.manager.update_plugin_chain(&plugins)?;
        }
        self.manager.switch_source_at(source, position)?;

        Ok(())
    }

    /// Update plugins.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn update_plugins(
        &mut self,
        plugins: Vec<PluginConfig>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        log::info!("[Player] update_plugins: {} plugins", plugins.len());
        match self.manager.update_plugin_chain(&plugins) {
            Ok(()) => {
                // Update saved config so crash recovery uses latest plugins.
                self.playback_graph = None;
                if let Some(ref mut config) = self.saved_config {
                    config.plugins = Arc::from(plugins.into_boxed_slice());
                }
                log::info!("[Player] update_plugins: success");
                Ok(())
            }
            Err(e) if e == "No engine running" => {
                // Engine not running yet - plugins will be applied on next playback
                self.playback_graph = None;
                Ok(())
            }
            Err(e) => Err(e.into()),
        }
    }

    #[cfg(feature = "dev-api")]
    /// Update plugins strict.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn update_plugins_strict(
        &mut self,
        plugins: Vec<PluginConfig>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.update_plugin_chain(&plugins)?;
        self.playback_graph = None;
        if let Some(ref mut config) = self.saved_config {
            config.plugins = Arc::from(plugins.into_boxed_slice());
        }
        Ok(())
    }

    /// Update the plugin graph (DAG topology for multi-driver crossovers)
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn update_plugin_graph(
        &mut self,
        config: sotf_audio::engine::PluginGraphConfig,
    ) -> Result<(), Box<dyn std::error::Error>> {
        log::info!(
            "[Player] update_plugin_graph: {} nodes, {} edges",
            config.nodes.len(),
            config.edges.len()
        );
        match self.manager.update_plugin_graph(config.clone()) {
            Ok(()) => {
                self.playback_graph = Some(config);
                log::info!("[Player] update_plugin_graph: success");
                Ok(())
            }
            Err(e) if e == "No engine running" => {
                self.playback_graph = Some(config);
                Ok(())
            }
            Err(e) => Err(e.into()),
        }
    }

    #[cfg(feature = "dev-api")]
    /// Update plugin graph strict.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn update_plugin_graph_strict(
        &mut self,
        config: sotf_audio::engine::PluginGraphConfig,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.update_plugin_graph(config.clone())?;
        self.playback_graph = Some(config);
        Ok(())
    }

    /// Configure the topology for the next source start or switch.
    ///
    /// Passing `None` selects the flat chain supplied by the source command.
    /// This does not change the running engine before that source command.
    pub fn set_playback_graph(&mut self, graph: Option<sotf_audio::engine::PluginGraphConfig>) {
        self.playback_graph = graph;
    }

    /// Set a plugin parameter directly (zero-dropout update)
    ///
    /// This updates a single parameter without rebuilding the plugin chain.
    /// The value should be a string representation (JSON for complex types).
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn set_plugin_parameter(
        &self,
        plugin_index: usize,
        param_id: String,
        value: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        match self
            .manager
            .set_plugin_parameter(plugin_index, param_id, value)
        {
            Ok(()) => Ok(()),
            Err(e) if e == "No engine running" => {
                // Engine not running yet - parameter will be applied on next playback
                Ok(())
            }
            Err(e) => Err(e.into()),
        }
    }

    /// QA path that reports whether the processing thread acknowledged the
    /// parameter update. Unlike the normal edit path, an absent engine is an
    /// error so callers cannot mistake a deferred setting for an applied one.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn set_plugin_parameter_strict(
        &self,
        plugin_index: usize,
        param_id: String,
        value: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.manager
            .set_plugin_parameter(plugin_index, param_id, value)
            .map_err(Into::into)
    }

    /// Pause.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn pause(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.pause()?;
        Ok(())
    }

    /// Resume.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn resume(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.resume()?;
        Ok(())
    }

    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.stop()?;
        self.saved_config = None;
        self.restart_count = 0;
        self.engine_restarted_flag = false;
        self.engine_fatal_flag = false;
        Ok(())
    }

    /// Set volume.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn set_volume(&self, volume: f32) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.set_volume(volume)?;
        Ok(())
    }

    pub fn get_volume(&self) -> f32 {
        self.manager.get_volume()
    }

    /// Set mute.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn set_mute(&self, muted: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.set_mute(muted)?;
        Ok(())
    }

    pub fn is_muted(&self) -> bool {
        self.manager.is_muted()
    }

    /// Bypass processing while retaining the rack and its output channel layout.
    ///
    /// # Errors
    /// Returns an error if the engine cannot apply the command.
    pub fn set_bypass(&self, bypassed: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.set_bypass(bypassed)?;
        Ok(())
    }

    /// Queue the next file for gapless playback.
    /// When the current track finishes, the decoder seamlessly transitions
    /// to the queued file without any gap. Only one file can be queued at a time.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn queue_next(&self, path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        self.queue_next_source(AudioSource::File(path))
    }

    /// Queue any audio source for gapless playback.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn queue_next_source(&self, source: AudioSource) -> Result<(), Box<dyn std::error::Error>> {
        match self.manager.queue_next(source) {
            Ok(()) => Ok(()),
            Err(e) if e == "No engine running" => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    /// Cancel a previously queued next file for gapless playback.
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn cancel_next(&self) -> Result<(), Box<dyn std::error::Error>> {
        match self.manager.cancel_next() {
            Ok(()) => Ok(()),
            Err(e) if e == "No engine running" => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn get_underruns(&self) -> u64 {
        self.manager.get_underruns()
    }

    pub fn get_position(&self) -> f64 {
        self.manager.get_position()
    }

    pub fn get_engine_state(&self) -> sotf_audio::engine::AudioEngineState {
        self.manager.get_engine_state()
    }

    /// Return the plugin chain from the current playback config, if any.
    pub fn current_plugins(&self) -> Option<&[sotf_audio::engine::PluginConfig]> {
        self.saved_config
            .as_ref()
            .map(|config| config.plugins.as_ref())
    }

    /// Return a read-only model of the current signal path.
    ///
    /// This aggregates the saved playback config, decoder audio info, and live
    /// engine state. Clipping/headroom fields are `None` when the engine does
    /// not expose a peak meter for the current configuration.
    pub fn signal_path(&self) -> SignalPath {
        SignalPath::from_player_state(
            self.saved_config.as_ref(),
            self.manager.get_audio_info().as_ref(),
            &self.manager.get_engine_state(),
        )
    }

    /// Seek to a specific position in seconds
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn seek(&self, position_secs: f64) -> Result<(), Box<dyn std::error::Error>> {
        self.manager.seek(position_secs)?;
        Ok(())
    }

    pub fn is_playing(&self) -> bool {
        let state = self.manager.get_state();
        matches!(state, StreamingState::Playing)
    }

    /// Get cached plugin data by engine index without blocking the audio pipeline.
    pub fn get_cached_plugin_data(
        &self,
        index: usize,
    ) -> Option<Arc<dyn std::any::Any + Send + Sync>> {
        self.manager.get_cached_plugin_data(index)
    }

    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Preserve owned command inputs in the public playback API "
    )]
    pub fn set_output_device(
        &mut self,
        device_name: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Stop current playback before switching device
        self.manager.stop()?;

        // Clear the verified sample rate cache since the device changed
        sotf_audio::clear_verified_rate_cache();

        // Store the device name for next playback
        // Note: The device will be applied when playback starts next time
        log::info!("Output device set to: {device_name}");

        // The actual device switching happens in the AudioEngine when it starts
        // We need to restart playback with the new device setting
        Ok(())
    }

    /// Start HAL input playback (macOS only)
    ///
    /// This starts audio processing from the HAL virtual device instead of a file.
    /// The HAL device captures system-wide audio which is then processed through
    /// the plugin chain.
    ///
    /// # Arguments
    /// * `plugins` - Plugin chain to apply (should include `hal_input` as first plugin)
    /// * `output_channels` - Expected output channel count after all plugins
    /// * `output_device` - Output device name (None for default)
    #[cfg(all(target_os = "macos", feature = "hal"))]
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn start_hal_playback(
        &mut self,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Use default sample rate (48kHz)
        self.start_hal_playback_with_config(plugins, output_channels, output_device, 48000)
    }

    /// Start HAL input playback with custom sample rate (macOS only)
    ///
    /// This starts audio processing from the HAL virtual device instead of a file.
    /// The HAL device captures system-wide audio which is then processed through
    /// the plugin chain.
    ///
    /// # Arguments
    /// * `plugins` - Plugin chain to apply (should include `hal_input` as first plugin)
    /// * `output_channels` - Expected output channel count after all plugins
    /// * `output_device` - Output device name (None for default)
    /// * `sample_rate` - Sample rate in Hz (e.g., 44100, 48000, 96000)
    #[cfg(all(target_os = "macos", feature = "hal"))]
    ///
    /// # Errors
    /// Returns an error if the audio engine rejects the playback command or cannot configure playback.
    pub fn start_hal_playback_with_config(
        &mut self,
        plugins: Vec<PluginConfig>,
        output_channels: usize,
        output_device: Option<String>,
        sample_rate: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Stop current playback if any
        self.manager.stop()?;

        // Start HAL playback with custom sample rate
        self.manager.start_hal_playback_with_config(
            output_device,
            plugins,
            output_channels,
            sample_rate,
        )?;

        Ok(())
    }

    /// Get basic playback state in a single call.
    /// Plugin data should be queried separately via `get_cached_plugin_data`.
    ///
    /// This also drives crash detection and auto-restart: when a streaming error
    /// is detected and we have a saved config, the engine is restarted once.
    /// A second crash sets `engine_fatal` and gives up.
    pub fn get_playback_state(&mut self) -> PlaybackState {
        // Drain any pending streaming events and capture errors / end-of-stream
        let mut last_error: Option<String> = None;
        let mut track_ended = false;
        let mut gapless_transition: Option<AudioSource> = None;
        let mut stream_metadata_event: Option<Option<StreamMetadata>> = None;
        let mut hardware_sample_rate_change: Option<u32> = None;
        for event in self.manager.drain_events() {
            match event {
                StreamingEvent::Error(msg) => last_error = Some(msg),
                StreamingEvent::EndOfStream => track_ended = true,
                StreamingEvent::GaplessTransition(source) => {
                    // Update saved config for crash recovery
                    if let Some(ref mut config) = self.saved_config {
                        config.source = Arc::new(source.clone());
                        config.last_position_secs = 0.0;
                    }
                    gapless_transition = Some(source);
                }
                StreamingEvent::StreamMetadataChanged(metadata) => {
                    stream_metadata_event = Some(metadata);
                }
                StreamingEvent::OutputSampleRateChanged(new_rate) => {
                    hardware_sample_rate_change = Some(new_rate);
                }
                StreamingEvent::StateChanged(_) => {}
            }
        }

        // External DAC sample-rate change: reconfigure the pipeline at the
        // hardware's new nominal sample rate (so decoding resamples cleanly and
        // DSP filters re-initialize for the new rate). This is not a crash and
        // must not consume the crash auto-restart budget.
        if let Some(new_rate) = hardware_sample_rate_change
            && self.saved_config.is_some()
        {
            log::info!(
                "[Player] Output DAC sample rate changed to {new_rate}Hz; reconfiguring engine with resampling"
            );
            match self.reconfigure_for_sample_rate(new_rate) {
                Ok(()) => {
                    log::info!("[Player] Engine reconfigured to {new_rate}Hz successfully");
                    self.engine_restarted_flag = true;
                    last_error = None;
                }
                Err(e) => {
                    log::error!("[Player] Failed to reconfigure engine to {new_rate}Hz: {e}");
                    last_error = Some(format!(
                        "Failed to adapt to output sample rate {new_rate}Hz: {e}"
                    ));
                }
            }
        }

        // Crash detection & auto-restart
        if let Some(ref err) = last_error {
            if self.saved_config.is_some() {
                if self.restart_count == 0 {
                    log::error!("[Player] Engine crashed: {err}. Attempting auto-restart...");
                    self.restart_count = 1;
                    match self.attempt_restart() {
                        Ok(()) => {
                            log::info!("[Player] Engine restarted successfully");
                            self.engine_restarted_flag = true;
                            // Clear the error — the restart succeeded
                            last_error = None;
                        }
                        Err(e) => {
                            log::error!("[Player] Restart failed: {e}");
                            self.engine_fatal_flag = true;
                            last_error = Some(format!("Engine crashed and restart failed: {e}"));
                        }
                    }
                } else {
                    log::error!("[Player] Engine crashed again: {err}. Giving up.");
                    self.engine_fatal_flag = true;
                }
            }
        }

        let state = self.manager.get_state();
        let position_secs = self.manager.get_position();
        let is_playing = matches!(state, StreamingState::Playing);
        let sample_rate = self
            .manager
            .get_audio_info()
            .map(|info| info.spec.sample_rate);
        let engine_state = self.manager.get_engine_state();
        let stream_metadata = stream_metadata_event.unwrap_or(engine_state.stream_metadata);

        // Read and clear one-shot flags
        let engine_restarted = self.engine_restarted_flag;
        self.engine_restarted_flag = false;
        let engine_fatal = self.engine_fatal_flag;
        self.engine_fatal_flag = false;

        PlaybackState {
            position_secs,
            is_playing,
            streaming_state: state,
            sample_rate,
            last_error,
            engine_restarted,
            engine_fatal,
            track_ended,
            gapless_transition,
            stream_metadata,
        }
    }

    /// Reconfigure the running engine to match an externally changed output DAC
    /// sample rate, preserving playback position, paused state, and DSP chain.
    fn reconfigure_for_sample_rate(
        &mut self,
        new_sample_rate: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.restart_with_sample_rate(Some(new_sample_rate), true)
    }

    /// Attempt to restart the engine from saved config.
    fn attempt_restart(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.restart_with_sample_rate(None, false)
    }

    fn restart_with_sample_rate(
        &mut self,
        forced_output_sample_rate: Option<u32>,
        preserve_paused_state: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (source, plugins, output_channels, output_device, last_position_secs) = {
            let config = self
                .saved_config
                .as_ref()
                .ok_or("attempt_restart called without saved config")?;
            (
                (*config.source).clone(),
                config.plugins.iter().cloned().collect::<Vec<_>>(),
                config.output_channels,
                config.output_device.as_deref().map(str::to_owned),
                config.last_position_secs,
            )
        };

        let was_paused =
            preserve_paused_state && matches!(self.manager.get_state(), StreamingState::Paused);

        // Use the last known position so the user resumes near where they were
        let position = self.manager.get_position();
        let resume_pos = if position > 0.0 {
            position
        } else {
            last_position_secs
        };

        // Invalidate cached device rates so recovery/reconfiguration never
        // reuses a stale sample rate after a hardware rate change.
        sotf_audio::clear_verified_rate_cache();

        // Stop the old engine
        let _ = self.manager.stop();

        // Re-load and play at the target sample rate
        self.manager.load_source(source)?;
        self.manager.start_playback_with_graph_at_sample_rate(
            output_device,
            plugins,
            output_channels,
            Some(resume_pos),
            self.playback_graph.clone(),
            forced_output_sample_rate,
        )?;
        if was_paused {
            self.manager.pause()?;
        }

        // Update saved position for any future restart
        if let Some(ref mut cfg) = self.saved_config {
            cfg.last_position_secs = resume_pos;
        }

        Ok(())
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Player")
            .field("engine_fatal_flag", &self.engine_fatal_flag)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_state_defaults_are_sane() {
        let mut player = Player::new();
        let state = player.get_playback_state();

        assert_eq!(state.position_secs, 0.0);
        assert!(!state.is_playing);
        assert!(state.sample_rate.is_none());
        assert!(state.last_error.is_none());
        assert!(!state.engine_restarted);
        assert!(!state.engine_fatal);
        assert!(state.stream_metadata.is_none());
    }

    #[test]
    fn update_plugins_is_ok_when_no_engine_running() {
        let mut player = Player::new();
        let result = player.update_plugins(Vec::new());
        assert!(result.is_ok());
    }

    #[test]
    fn deferred_graph_is_retained_until_a_flat_chain_is_selected() {
        let mut player = Player::new();
        let mut graph = crate::PluginGraph::new();
        graph
            .add_plugin_node(
                &crate::PluginType::Gain,
                crate::plugin_graph::NodePosition::new(0.0, 0.0),
            )
            .unwrap();
        let config = graph.to_plugin_graph_config(48_000.0);
        let expected = serde_json::to_value(&config).unwrap();

        player.update_plugin_graph(config).unwrap();
        assert_eq!(
            serde_json::to_value(player.playback_graph.as_ref().unwrap()).unwrap(),
            expected
        );
        // A deferred chain selection must clear old routing even without an
        // engine; otherwise the next source could resurrect the old graph.
        player.update_plugins(Vec::new()).unwrap();
        assert!(player.playback_graph.is_none());
    }

    #[test]
    fn engine_fatal_flag_is_one_shot() {
        let mut player = Player::new();
        // Simulate a fatal flag being set by the crash path.
        player.engine_fatal_flag = true;

        // First poll returns true.
        let first = player.get_playback_state();
        assert!(
            first.engine_fatal,
            "engine_fatal should be reported on first poll after the flag is set"
        );

        // Subsequent polls return false — the flag is one-shot.
        let second = player.get_playback_state();
        assert!(
            !second.engine_fatal,
            "engine_fatal should be cleared after being read once"
        );
    }

    #[cfg(any(feature = "dev-api", feature = "testing"))]
    #[test]
    fn hardware_sample_rate_reconfigure_resamples_without_crashing_or_exhausting_restarts() {
        let tmp = tempfile::NamedTempFile::with_suffix(".wav").unwrap();
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        {
            let mut writer = hound::WavWriter::create(tmp.path(), spec).unwrap();
            for i in 0..88_200 {
                let t = i as f32 / 44_100.0;
                let sample = ((2.0 * std::f32::consts::PI * 440.0 * t).sin() * 12_000.0) as i16;
                writer.write_sample(sample).unwrap();
                writer.write_sample(sample).unwrap();
            }
            writer.finalize().unwrap();
        }

        let mut player = Player::new();
        player.set_test_output_enabled(true).unwrap();
        player
            .load_and_play(tmp.path().to_path_buf(), Vec::new(), 2, None)
            .unwrap();
        assert_eq!(player.get_engine_state().sample_rate, 44_100);

        // Repeatedly switch DAC sample rates (44.1 -> 96 -> 192 -> 44.1 kHz):
        // must never crash, never set engine_fatal, and never consume restart_count.
        for target_rate in [96_000u32, 192_000u32, 44_100u32] {
            player
                .reconfigure_for_sample_rate(target_rate)
                .expect("DAC sample rate reconfiguration must succeed");
            assert_eq!(player.get_engine_state().sample_rate, target_rate);
            assert_eq!(
                player.restart_count, 0,
                "DAC rate change must not consume crash restart budget"
            );
            let playback = player.get_playback_state();
            assert!(!playback.engine_fatal);
            assert!(playback.last_error.is_none());
            assert!(playback.is_playing);
        }

        // Changing DAC rate while paused must preserve paused state and not auto-resume.
        player.pause().unwrap();
        player
            .reconfigure_for_sample_rate(96_000)
            .expect("DAC rate reconfiguration while paused must succeed");
        assert_eq!(player.get_engine_state().sample_rate, 96_000);
        let paused_state = player.get_playback_state();
        assert_eq!(paused_state.streaming_state, StreamingState::Paused);
        assert!(!paused_state.is_playing);
        assert!(!paused_state.engine_fatal);

        player.stop().unwrap();
    }
}
