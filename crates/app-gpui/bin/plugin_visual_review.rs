#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("plugin_visual_review requires macOS Metal rendering");
    std::process::exit(2);
}

#[cfg(target_os = "macos")]
#[allow(
    dead_code,
    reason = "the shared asset module also contains desktop preset installation"
)]
#[path = "../main/assets.rs"]
mod assets;

#[cfg(target_os = "macos")]
mod macos {
    use super::assets::Assets;
    use anyhow::{Context as _, Result, anyhow};
    use clap::{Parser, ValueEnum};
    use gpui::{AppContext as _, VisualTestAppContext, px, size};
    use gpui_ui_kit::accessibility::{AccessibilityExt as _, AccessibilityTree};
    use serde_json::json;
    use sotf_audio_player::{Album, Player, PluginSettings, PluginType, ReleaseChannel, Track};
    use sotf_audio_player_gpui::app::player_handle::PlayerHandle;
    use sotf_audio_player_gpui::app::state::plugin::PluginState;
    use sotf_audio_player_gpui::app::state::ui::LayoutState;
    use sotf_audio_player_gpui::app::{
        App, AppState, InputMode, PlatformStyle, Screen, SettingsTab,
    };
    use sotf_audio_player_gpui::components::plugins::editing::PluginEditingManager as _;
    use sotf_audio_player_gpui::ui::PlayerView;
    use sotf_plugins::{
        ExternalPluginSandboxMode, ExternalPluginState, PluginDescriptor, PluginFormat,
        PluginScanStatus,
    };
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::Arc;

    const VIEWPORTS: [(u32, u32); 5] = [
        (700, 900),
        (1050, 900),
        (1280, 600),
        (1600, 1000),
        (2560, 1440),
    ];

    const PHONE_VIEWPORTS: [(u32, u32); 2] = [(390, 844), (844, 390)];
    const TABLET_VIEWPORTS: [(u32, u32); 1] = [(820, 1180)];

    #[derive(Clone, Copy, Debug, Default, ValueEnum)]
    enum ReviewPlatform {
        #[default]
        Desktop,
        Tablet,
        Phone,
    }

    impl ReviewPlatform {
        fn as_str(self) -> &'static str {
            match self {
                Self::Desktop => "desktop",
                Self::Tablet => "tablet",
                Self::Phone => "phone",
            }
        }
    }

    #[derive(Clone, Copy, Debug, ValueEnum)]
    enum ReviewDesign {
        Macos,
        AppleHig,
        Material3,
        Fluent,
        Adwaita,
        Breeze,
        Carbon,
        Neutral,
    }

    impl ReviewDesign {
        fn to_language(self) -> gpui_design::DesignLanguage {
            match self {
                Self::Macos => gpui_design::DesignLanguage::Macos,
                Self::AppleHig => gpui_design::DesignLanguage::AppleHig,
                Self::Material3 => gpui_design::DesignLanguage::Material3,
                Self::Fluent => gpui_design::DesignLanguage::Fluent,
                Self::Adwaita => gpui_design::DesignLanguage::Adwaita,
                Self::Breeze => gpui_design::DesignLanguage::Breeze,
                Self::Carbon => gpui_design::DesignLanguage::Carbon,
                Self::Neutral => gpui_design::DesignLanguage::Neutral,
            }
        }
    }

    #[derive(Clone, Copy, Debug, Default, ValueEnum)]
    enum ReviewSurface {
        #[default]
        Rack,
        Settings,
        Comparison,
        ComparisonListen,
        ComparisonResults,
        Training,
        Home,
        Library,
        NowPlaying,
        Queue,
        Playlists,
        Streams,
        Studio,
        Preferences,
        Recording,
        RoomEq,
        HeadphoneEq,
        SpinoramaEq,
        Routing,
        Spectrum,
    }

    #[derive(Debug, Parser)]
    #[command(about = "Capture compact and wide screenshots for every app plugin")]
    struct Args {
        /// Directory for PNG captures, the isolated QA state, and manifest.json.
        #[arg(long)]
        output: PathBuf,

        /// Capture only this plugin display name (case-insensitive).
        #[arg(long)]
        plugin: Option<String>,

        /// Seed an upmixer surround-input and managed-bass scenario.
        #[arg(long, value_parser = ["5.0", "5.1", "7.0", "7.1"])]
        upmixer_input: Option<String>,

        /// Capture one viewport instead of the standard set, for example 1050x1600.
        #[arg(long)]
        viewport: Option<String>,

        /// Capture the rack detail or the external-plugin Settings surface.
        #[arg(long, value_enum, default_value_t)]
        surface: ReviewSurface,
        /// Target platform shell (desktop, tablet, or phone).
        #[arg(long, value_enum, default_value_t)]
        platform: ReviewPlatform,
        /// Design system language preset (defaults to apple-hig for phone/tablet, platform default for desktop).
        #[arg(long, value_enum)]
        design: Option<ReviewDesign>,
        /// Populate demo library albums, queue tracks, and playback state for realistic density captures.
        #[arg(long, default_value_t = false)]
        seeded: bool,
        /// User UI zoom, independent of window dimensions.
        #[arg(long, default_value_t = 1.0)]
        zoom: f32,
    }

    fn seed_demo_library_and_playback(state: &mut AppState) {
        let catalog = [
            ("Kind of Blue", "Miles Davis", 1959, "Jazz", 96_000, 24, true, 18),
            ("Random Access Memories", "Daft Punk", 2013, "Electronic", 88_200, 24, true, 14),
            ("Aja", "Steely Dan", 1977, "Rock", 96_000, 24, false, 11),
            ("Blue Train", "John Coltrane", 1958, "Jazz", 192_000, 24, true, 9),
            ("In Rainbows", "Radiohead", 2007, "Alternative", 44_100, 16, false, 7),
            ("Mezzanine", "Massive Attack", 1998, "Trip-Hop", 44_100, 16, false, 5),
        ];
        let albums: Vec<Album> = catalog
            .iter()
            .enumerate()
            .map(
                |(idx, (title, artist, year, genre, sample_rate, bit_depth, favorite, plays))| {
                    let tracks = (1..=6)
                        .map(|track_num| Track {
                            path: PathBuf::from(format!(
                                "/visual-review/{idx:02}-{track_num:02}.flac"
                            )),
                            title: Some(format!("{title} — Movement {track_num}")),
                            artist: Some((*artist).to_string()),
                            track_number: Some(track_num),
                            duration_secs: Some(210 + u64::from(track_num) * 19),
                            channels: Some(2),
                            sample_rate: Some(*sample_rate),
                            bit_depth: Some(*bit_depth),
                            replay_gain: Some(-6.4),
                            replay_peak: Some(0.92),
                            album_gain: Some(-6.8),
                            album_peak: Some(0.95),
                            waveform: Some(Box::new(std::array::from_fn(|i| {
                                48 + u8::try_from(
                                    (i * 37 + idx * 19 + track_num as usize * 11) % 160,
                                )
                                .unwrap_or(80)
                            }))),
                            genre: Some((*genre).to_string()),
                            composer: None,
                            disc_number: Some(1),
                            conductor: None,
                            performer: None,
                            isrc: None,
                            album_artist: Some((*artist).to_string()),
                            ensemble: None,
                            edition: None,
                            is_favorite: *favorite && track_num == 1,
                            play_count: *plays,
                            source: None,
                            uuid: None,
                        })
                        .collect();
                    Album {
                        id: i64::try_from(idx + 1).ok(),
                        title: (*title).to_string(),
                        year: Some(*year),
                        tracks,
                        album_art_path: None,
                        album_art_thumbnail: None,
                        play_count: *plays,
                        edition: None,
                        dynamic_range: Some(12.5),
                        is_favorite: *favorite,
                        uuid: None,
                    }
                },
            )
            .collect();

        state.app.library_state.library.albums.clone_from(&albums);
        state.app.library_state.invalidate_cache();
        state.app.library_state.ensure_cache_valid();
        state.app.library_state.ensure_selection_cache_valid();
        state.app.library_state.ensure_track_cache_valid();
        state.app.invalidate_library_stats();
        for album in albums.iter().take(2) {
            let _ = state.app.queue_state.add_album(album.clone());
        }
        state.app.playback.current_queue_index = Some(0);
        state.app.playback.is_playing = true;
        state.app.playback.position_secs = 42.0;
        state.app.playback.duration_secs = 229.0;
    }

    fn external_descriptor(path: &Path) -> PluginDescriptor {
        PluginDescriptor {
            id: "clap.visual-review".to_string(),
            name: "External Plugin".to_string(),
            vendor: "Visual Review Vendor".to_string(),
            version: "1.2.3".to_string(),
            format: PluginFormat::Clap,
            path: path.to_path_buf(),
            audio_inputs: 2,
            audio_outputs: 4,
            is_instrument: false,
            categories: vec!["Effect".to_string()],
            scan_status: PluginScanStatus::Loadable,
        }
    }

    fn seed_external_plugin_state(state: &mut AppState, fixture: &Path) -> Result<()> {
        let descriptor = external_descriptor(fixture);
        state
            .app
            .plugin_state
            .add_plugin_settings(PluginSettings::External {
                state: ExternalPluginState::new(
                    descriptor.clone(),
                    ExternalPluginSandboxMode::Isolated,
                    vec![0x53, 0x4f, 0x54, 0x46],
                ),
            })
            .map_err(|error| anyhow!(error))?;
        let engine_index = state
            .app
            .plugin_state
            .graph
            .get_engine_index_by_linear_position(state.app.plugin_state.selected_plugin_index)
            .ok_or_else(|| anyhow!("external visual-review node has no engine index"))?;
        let plugin_instance_id = state
            .app
            .plugin_state
            .graph
            .get_plugin(state.app.plugin_state.selected_plugin_index)
            .ok_or_else(|| anyhow!("external visual-review plugin is missing"))?
            .id;
        state
            .app
            .plugin_state
            .sync_external_plugin_engine_diagnostics(
                vec![sotf_audio::engine::PluginBuildDiagnostic::chain_plugin(
                    engine_index,
                    Some(plugin_instance_id),
                    "external",
                    "isolated worker could not restore the saved state",
                )],
                vec![sotf_audio::engine::IsolatedExternalPluginWorkerStatus {
                plugin_index: engine_index,
                node_id: 77,
                plugin_instance_id: Some(plugin_instance_id),
                event: Some(sotf_audio::engine::IsolatedExternalPluginWorkerEvent::NotRunning),
                error: Some("Worker exited while restoring plug-in state".to_string()),
                worker_start_count: 2,
                worker_exit_count: 2,
                worker_launch_failure_count: 1,
                worker_quarantined: false,
                worker_quarantine_reason: None,
                block_timeout_count: 3,
                block_worker_failure_count: 1,
                block_wrong_sequence_count: 0,
                sandbox_status: sotf_audio::engine::IsolatedExternalPluginSandboxStatus::Enforced,
                sandbox_backend:
                    sotf_audio::engine::IsolatedExternalPluginSandboxBackend::MacosProcessIsolation,
                sandbox_reason: Some(
                    "The worker remains isolated; audio falls back safely until restart."
                        .to_string(),
                ),
            }],
            );
        state.app.plugin_state.scanned_external_plugins = vec![descriptor];
        let ui = &mut state.app.plugin_state.external_plugin_ui;
        ui.scan_completed = true;
        ui.runtime_error = Some(
            "The previous protected import grant was revoked; activate again to restore access."
                .to_string(),
        );
        ui.runtime_summary = Some(
            sotf_audio_player_gpui::app::state::plugin::ExternalPluginRuntimeSummary::default(),
        );
        Ok(())
    }

    fn slug(value: &str) -> String {
        let mut output = String::with_capacity(value.len());
        let mut pending_separator = false;
        for character in value.chars() {
            if character.is_ascii_alphanumeric() {
                if pending_separator && !output.is_empty() {
                    output.push('-');
                }
                output.push(character.to_ascii_lowercase());
                pending_separator = false;
            } else {
                pending_separator = true;
            }
        }
        output
    }

    fn load_fonts(cx: &mut gpui::App) -> Result<()> {
        let font_data = [
            "fonts/B612-Regular.ttf",
            "fonts/B612-Italic.ttf",
            "fonts/B612-Bold.ttf",
            "fonts/B612-BoldItalic.ttf",
        ]
        .into_iter()
        .map(|path| {
            Assets::get(path)
                .map(|file| file.data)
                .ok_or_else(|| anyhow!("missing embedded font {path}"))
        })
        .collect::<Result<Vec<_>>>()?;
        cx.text_system()
            .add_fonts(font_data)
            .context("loading embedded B612 fonts")
    }

    fn make_app_state(cx: &mut gpui::App) -> gpui::Entity<AppState> {
        cx.new(|cx| {
            let mut app = App::new();
            app.tutorial.completed = true;
            app.ui_state.startup_db_check_done = true;
            app.ui_state.release_channel = ReleaseChannel::Alpha;
            app.ui_state.current_screen = Screen::Studio;
            app.ui_state.input_mode = InputMode::Normal;
            app.library_view.loading_initial_data = false;

            AppState {
                app,
                layout: cx.new(|_| LayoutState::default()),
                player: PlayerHandle::new(Player::new()),
            }
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "GPUI rendering and callback interfaces accept the complete UI context"
    )]
    fn seed_comparison_session(state: &mut AppState, results: bool) -> Result<()> {
        use sotf_audio_player::controllers::ab_test_session::{
            AbTestSession, ChainSnapshot, LevelMatchMeasurement, LevelMatchMetric,
            ListeningTestSetup, MediaSegment, TrialAnswer, TrialMode,
        };
        use sotf_plugins::plugin_ab_compare::PathConfig;

        let setup = ListeningTestSetup {
            path_a: ChainSnapshot::new("Reference", PathConfig::None)?,
            path_b: ChainSnapshot::new("Candidate", PathConfig::Rack { plugins: vec![] })?,
            media: MediaSegment {
                media_id: "visual-review-fixture".into(),
                media_path: Some("Review excerpt.flac".into()),
                start_ms: 0,
                duration_ms: 20_000,
            },
            sample_rate: 48_000,
            channels: 2,
            level_match: LevelMatchMeasurement {
                metric: LevelMatchMetric::ShortTermLufs,
                window_ms: 3_000,
                path_a_db: -18.0,
                path_b_db: -18.0,
                correction_b_db: 0.0,
                tolerance_db: 0.1,
                max_correction_db: 6.0,
            },
            switch_transition_ms: 20.0,
            participant_id: None,
            app_version: env!("CARGO_PKG_VERSION").into(),
        };
        let mut session = AbTestSession::new("visual-review", setup, 42)?;
        session.start_trial(TrialMode::Abx)?;
        session.commit_trial(TrialAnswer::A, Some(70), None)?;
        if !results {
            session.start_trial(TrialMode::Abx)?;
        }
        state
            .app
            .plugin_state
            .listening_test_state
            .ab_test
            .replace_session(session)?;
        state
            .app
            .plugin_state
            .plugin_ui_state
            .listening_workspace
            .results_open = results;
        Ok(())
    }

    #[derive(Clone, Copy)]
    struct ViewportCapture<'a> {
        output: &'a Path,
        width: u32,
        height: u32,
        plugin_types: &'a [PluginType],
        external_fixture: &'a Path,
        upmixer_input: Option<&'a str>,
        surface: ReviewSurface,
        platform: ReviewPlatform,
        design_label: &'a str,
        seeded: bool,
        zoom: f32,
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep the complete theme mapping or ordered application startup and capture workflow together"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "Viewport dimensions are represented by GPUI floating-point pixel coordinates"
    )]
    fn capture_viewport(
        cx: &mut VisualTestAppContext,
        capture: ViewportCapture<'_>,
        manifest: &mut Vec<serde_json::Value>,
    ) -> Result<()> {
        let ViewportCapture {
            output,
            width,
            height,
            plugin_types,
            external_fixture,
            upmixer_input,
            surface,
            platform,
            design_label,
            seeded,
            zoom,
        } = capture;
        for (ordinal, requested_type) in plugin_types.iter().cloned().enumerate() {
            if matches!(surface, ReviewSurface::Settings) && requested_type != PluginType::External
            {
                return Err(anyhow!(
                    "the settings review surface is only valid for External Plugin"
                ));
            }
            let app_state = cx.update(make_app_state);
            let requested_name = requested_type.name().to_string();
            let rendered_name = cx.update(|cx| {
                app_state.update(cx, |state, cx| -> Result<Option<String>> {
                    // `PlayerView` normally syncs these through a deferred
                    // geometry update. Pin them to the requested off-screen
                    // viewport so plugin breakpoints cannot observe the prior
                    // window's dimensions during a deterministic capture.
                    state.app.ui_state.window_width = width as f32;
                    state.app.ui_state.window_height = height as f32;
                    state.app.ui_state.font_scale = zoom;
                    if seeded {
                        seed_demo_library_and_playback(state);
                    }
                    state.app.plugin_state = PluginState::new();
                    if requested_type == PluginType::External {
                        seed_external_plugin_state(state, external_fixture)?;
                    } else {
                        state.app.add_plugin(&requested_type);
                    }
                    let selected = state.app.plugin_state.selected_plugin_index;
                    if let Some(input) = upmixer_input
                        && requested_type == PluginType::Upmixer
                    {
                        let plugin = state
                            .app
                            .plugin_state
                            .graph
                            .get_plugin_mut(selected)
                            .ok_or_else(|| anyhow!("upmixer visual-review node is missing"))?;
                        let PluginSettings::Upmixer {
                            speaker_config,
                            multichannel,
                            ..
                        } = &mut plugin.settings
                        else {
                            return Err(anyhow!("upmixer visual-review settings are missing"));
                        };
                        *speaker_config = "7.1.4".into();
                        let index = sotf_plugins::param_specs::upmixer::INPUT_FORMATS
                            .iter()
                            .position(|id| *id == input)
                            .ok_or_else(|| anyhow!("unsupported upmixer input {input}"))?;
                        multichannel.set_input_format_index(index).map_err(|error| anyhow!(error))?;
                        multichannel.combine_input_lfe = matches!(input, "5.1" | "7.1");
                        multichannel.bass_mode = sotf_plugins::plugin_upmixer::SurroundBassMode::Managed;
                        state.app.plugin_ui.upmixer_expanded_sections =
                            vec!["upmixer-surround-input".into()];
                        let input_node = state.app.plugin_state.graph.input_node_mut()
                            .ok_or_else(|| anyhow!("visual-review input node is missing"))?;
                        input_node.channels =
                            sotf_plugins::speaker_config::get_speaker_config(input)
                                .ok_or_else(|| anyhow!("unsupported upmixer input {input}"))?
                                .total_channels;
                        state.app.plugin_state.graph.update_channel_dependent_plugins();
                    }
                    state.app.plugin_state.editing_plugin_index = Some(selected);
                    state.app.plugin_state.plugin_param_selection = 0;
                    state.app.plugin_state.update_state.pending_plugin_update = None;
                    if matches!(surface, ReviewSurface::Settings) {
                        state.app.ui_state.active_settings_tab = SettingsTab::Misc;
                        state.app.ui_state.current_screen = Screen::SettingsDetail;
                    } else if matches!(surface, ReviewSurface::Comparison | ReviewSurface::ComparisonListen | ReviewSurface::ComparisonResults | ReviewSurface::Training) {
                        state.app.ui_state.current_screen = Screen::ListeningTest;
                        state.app.plugin_state.listening_test_state.surface = if matches!(surface, ReviewSurface::Training) {
                            sotf_audio_player_gpui::app::state::plugin::EarTrainingSurface::EqBands
                        } else {
                            sotf_audio_player_gpui::app::state::plugin::EarTrainingSurface::BlindComparison
                        };
                        state.app.tutorial.listening_guide_open = false;
                        if matches!(surface, ReviewSurface::ComparisonListen | ReviewSurface::ComparisonResults) {
                            seed_comparison_session(state, matches!(surface, ReviewSurface::ComparisonResults))?;
                        }
                    } else {
            state.app.ui_state.current_screen = match surface {
                ReviewSurface::Home => Screen::Home,
                ReviewSurface::Library => Screen::Library,
                ReviewSurface::NowPlaying => Screen::NowPlaying,
                ReviewSurface::Queue => Screen::Queue,
                ReviewSurface::Playlists => Screen::Playlists,
                ReviewSurface::Streams => Screen::Streams,
                ReviewSurface::Studio => Screen::StudioHub,
                ReviewSurface::Preferences => Screen::Settings,
                ReviewSurface::Recording => Screen::Recording,
                ReviewSurface::RoomEq => Screen::RoomEq,
                ReviewSurface::HeadphoneEq => Screen::HeadphoneEq,
                ReviewSurface::SpinoramaEq => Screen::Spinorama,
                ReviewSurface::Routing => Screen::PluginGraph,
                ReviewSurface::Spectrum => Screen::Spectrum,
                _ => Screen::Studio,
            };
                    }
                    state.app.tutorial.current_hint = None;
                    cx.notify();
                    Ok(state
                        .app
                        .plugin_state
                        .graph
                        .get_plugin(selected)
                        .map(|plugin| plugin.plugin_type().name().to_string()))
                })
            })?;
            let rendered_name = rendered_name.ok_or_else(|| {
                anyhow!("{requested_name} was not inserted into the visual-review rack")
            })?;

            // GPUI's normal frame path reuses unchanged paint ranges because
            // the on-screen Metal drawable retains its previous contents.
            // `render_to_image` starts from a cleared texture, so capture each
            // plugin in a new window whose first scene contains every region.
            let window = cx
                .open_offscreen_window(size(px(width as f32), px(height as f32)), {
                    let app_state = app_state.clone();
                    move |_, cx| cx.new(|cx| PlayerView::new_for_visual_qa(app_state, cx))
                })
                .with_context(|| format!("opening {requested_name} at {width}x{height}"))?;
            // Let the platform finish its initial frame so `refresh()` below
            // runs from DrawPhase::None and invalidates the entire view tree.
            cx.run_until_parked();
            // Measured content boxes publish their width after layout. Drain
            // that update before capture so the image represents settled UI.
            cx.update_window(window.into(), |_, window, cx| {
                window.refresh();
                let _ = window.draw(cx);
            })?;
            cx.run_until_parked();
            cx.update(|cx| cx.global_mut::<AccessibilityTree>().clear());
            let (image, accessibility) = cx.update_window(window.into(), |_, window, cx| {
                window.refresh();
                let _ = window.draw(cx);
                let image = window.render_to_image()?;
                let snapshot = cx
                    .accessibility_tree()
                    .ok_or_else(|| anyhow!("accessibility tree is not initialized"))?
                    .to_bridge_snapshot();
                let blocking = snapshot
                    .blocking_entries()
                    .map(gpui_ui_kit::AccessibilityBridgeNode::element_key)
                    .collect::<Vec<_>>();
                if !blocking.is_empty() {
                    return Err(anyhow!(
                        "{requested_name} at {width}x{height} has unnamed accessibility nodes: {blocking:?}"
                    ));
                }
                let focusable_nodes = snapshot
                    .nodes
                    .iter()
                    .filter(|node| node.is_focusable_for_native_adapter())
                    .map(|node| {
                        json!({
                            "element": node.element_key(),
                            "role": node.role_name,
                            "label": node.label,
                            "value": {
                                "now": node.value.now,
                                "min": node.value.min,
                                "max": node.value.max,
                                "text": node.value.text,
                            },
                            "actions": node
                                .native_adapter_actions()
                                .iter()
                                .map(|action| action.as_str())
                                .collect::<Vec<_>>(),
                        })
                    })
                    .collect::<Vec<_>>();
                if focusable_nodes.is_empty() {
                    return Err(anyhow!(
                        "{requested_name} at {width}x{height} exposes no focusable accessibility nodes"
                    ));
                }
                Ok((
                    image,
                    json!({
                        "node_count": snapshot.nodes.len(),
                        "focusable_node_count": focusable_nodes.len(),
                        "all_nodes_named": true,
                        "focusable_nodes": focusable_nodes,
                    }),
                ))
            })??;
            let surface_name = match surface {
                ReviewSurface::Rack => "rack",
                ReviewSurface::Settings => "settings",
                ReviewSurface::Comparison => "comparison",
                ReviewSurface::ComparisonListen => "comparison-listen",
                ReviewSurface::ComparisonResults => "comparison-results",
                ReviewSurface::Training => "training",
                ReviewSurface::Home => "home",
                ReviewSurface::Library => "library",
                ReviewSurface::NowPlaying => "now-playing",
                ReviewSurface::Queue => "queue",
                ReviewSurface::Playlists => "playlists",
                ReviewSurface::Streams => "streams",
                ReviewSurface::Studio => "studio",
                ReviewSurface::Preferences => "preferences",
                ReviewSurface::Recording => "recording",
                ReviewSurface::RoomEq => "roomeq",
                ReviewSurface::HeadphoneEq => "headphoneeq",
                ReviewSurface::SpinoramaEq => "spinoramaeq",
                ReviewSurface::Routing => "routing",
                ReviewSurface::Spectrum => "spectrum",
            };
            let filename = format!(
                "{:02}-{}-{}-{}x{}.png",
                ordinal + 1,
                slug(&requested_name),
                surface_name,
                width,
                height
            );
            let path = output.join(&filename);
            image
                .save(&path)
                .with_context(|| format!("saving {}", path.display()))?;
            manifest.push(json!({
                "ordinal": ordinal + 1,
                "requested_plugin": requested_name,
                "rendered_plugin": rendered_name,
                "surface": surface_name,
                "platform": platform.as_str(),
                "design": design_label,
                "seeded": seeded,
                "upmixer_input": upmixer_input,
                "viewport": { "width": width, "height": height },
                "file": filename,
                "accessibility": accessibility,
            }));

            let empty_root = cx.update_window(window.into(), |_, window, cx| {
                let empty_root = window.replace_root(cx, |_, _| gpui::Empty);
                let _ = window.draw(cx);
                empty_root
            })?;
            drop(empty_root);
            cx.update_window(window.into(), |_, window, _| window.remove_window())?;
            cx.run_until_parked();
            drop(app_state);
            cx.run_until_parked();
        }

        cx.advance_clock(std::time::Duration::from_millis(500));
        cx.run_until_parked();
        Ok(())
    }

    #[expect(
        clippy::too_many_lines,
        reason = "Keep CLI parsing, off-screen viewport capture loop, and manifest output together"
    )]
    pub fn run() -> Result<()> {
        let args = Args::parse();
        std::fs::create_dir_all(&args.output)
            .with_context(|| format!("creating {}", args.output.display()))?;
        let state_dir = args.output.join("qa-state");
        std::fs::create_dir_all(&state_dir)
            .with_context(|| format!("creating {}", state_dir.display()))?;
        sotf_audio_player::config::set_config_dir_override(state_dir);
        let external_fixture = args.output.join("external-visual-review.clap");
        std::fs::write(&external_fixture, b"SOTF external visual review fixture")
            .with_context(|| format!("writing {}", external_fixture.display()))?;

        let platform_style = match args.platform {
            ReviewPlatform::Phone => PlatformStyle::Phone,
            ReviewPlatform::Desktop | ReviewPlatform::Tablet => PlatformStyle::Desktop,
        };
        PlatformStyle::set_visual_qa_override(Some(platform_style));
        let design_language = args.design.map(ReviewDesign::to_language).or(
            match args.platform {
                ReviewPlatform::Phone | ReviewPlatform::Tablet => {
                    Some(gpui_design::DesignLanguage::AppleHig)
                }
                ReviewPlatform::Desktop => None,
            },
        );
        let design_state = match design_language {
            Some(language) => gpui_design::DesignSystemState::with_language(language),
            None => gpui_design::DesignSystemState::new(),
        };
        let design_label = design_state.system.language.as_str().to_string();

        let platform = Rc::new(gpui_macos::MacPlatform::new(false));
        let mut cx = VisualTestAppContext::with_asset_source(platform, Arc::new(Assets));
        let ref_counts = cx.update(|cx| cx.ref_counts_drop_handle());
        cx.update(|cx| {
            cx.set_global(design_state);
            cx.set_global(AccessibilityTree::new());
            load_fonts(cx)
        })?;

        let plugin_types = if let Some(requested) = args.plugin.as_deref() {
            let plugin_type = if requested.eq_ignore_ascii_case(PluginType::External.name())
                || requested.eq_ignore_ascii_case("external")
            {
                PluginType::External
            } else {
                PluginType::all()
                    .into_iter()
                    .find(|plugin_type| plugin_type.name().eq_ignore_ascii_case(requested))
                    .ok_or_else(|| anyhow!("unknown plugin display name '{requested}'"))?
            };
            vec![plugin_type]
        } else {
            if matches!(args.surface, ReviewSurface::Settings) {
                return Err(anyhow!(
                    "--surface settings requires --plugin 'External Plugin'"
                ));
            }
            let mut plugin_types = PluginType::all();
            plugin_types.push(PluginType::External);
            plugin_types
        };

        if args.upmixer_input.is_some() && plugin_types != [PluginType::Upmixer] {
            return Err(anyhow!("--upmixer-input requires --plugin Upmixer"));
        }

        let mut manifest = Vec::new();
        if !args.zoom.is_finite() || !(0.5..=2.0).contains(&args.zoom) {
            return Err(anyhow!("--zoom must be a finite scale between 0.5 and 2.0"));
        }
        let viewports = if let Some(viewport) = args.viewport.as_deref() {
            let (width, height) = viewport
                .split_once('x')
                .ok_or_else(|| anyhow!("--viewport must have the form WIDTHxHEIGHT"))?;
            let width: u32 = width.parse().context("invalid viewport width")?;
            let height: u32 = height.parse().context("invalid viewport height")?;
            if !(200..=4096).contains(&width) || !(200..=4096).contains(&height) {
                return Err(anyhow!("viewport dimensions must be between 200 and 4096"));
            }
            vec![(width, height)]
        } else {
            match args.platform {
                ReviewPlatform::Desktop => VIEWPORTS.to_vec(),
                ReviewPlatform::Tablet => TABLET_VIEWPORTS.to_vec(),
                ReviewPlatform::Phone => PHONE_VIEWPORTS.to_vec(),
            }
        };
        for (width, height) in viewports {
            capture_viewport(
                &mut cx,
                ViewportCapture {
                    output: &args.output,
                    width,
                    height,
                    plugin_types: &plugin_types,
                    external_fixture: &external_fixture,
                    upmixer_input: args.upmixer_input.as_deref(),
                    surface: args.surface,
                    platform: args.platform,
                    design_label: &design_label,
                    seeded: args.seeded,
                    zoom: args.zoom,
                },
                &mut manifest,
            )?;
        }
        PlatformStyle::set_visual_qa_override(None);

        let manifest_path = args.output.join("manifest.json");
        std::fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&json!({
                "schema_version": 1,
                "capture_count": manifest.len(),
                "captures": manifest,
            }))?,
        )
        .with_context(|| format!("writing {}", manifest_path.display()))?;
        cx.update(gpui::App::shutdown);
        cx.run_until_parked();
        drop(cx);
        drop(ref_counts);
        println!(
            "captured {} plugin views in {}",
            manifest.len(),
            args.output.display()
        );
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    macos::run()
}
