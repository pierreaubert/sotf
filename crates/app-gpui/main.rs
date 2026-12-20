// Suppress the console window on Windows (GUI app, not a console app)
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use clap::Parser;
use std::io::Write;

use gpui::{
    AppContext, Bounds, Menu, MenuItem, Point, Size, SystemMenuType, TitlebarOptions,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, actions, px,
};
use sotf_audio_player::{Player, ReleaseChannel};
use sotf_audio_player_gpui::app::actions::{
    About, OpenConfig, QuitApp, SelectCommunityTheme, SelectDesign, SelectTheme,
    SwitchToHeadphoneEQ, SwitchToLibrary, SwitchToListeningTest, SwitchToPluginGraph,
    SwitchToRecording, SwitchToRoomEQ, SwitchToSpinorama, SwitchToStudio, ToggleHelp,
    ToggleScreenGuide,
};
use sotf_audio_player_gpui::app::player_handle::PlayerHandle;
use sotf_audio_player_gpui::app::state::ui::LayoutState;
use sotf_audio_player_gpui::app::theme::{CommunityThemeId, ThemeId};
use sotf_audio_player_gpui::app::{
    App, AppState, Screen,
    i18n::{Language, Translations},
};
use sotf_audio_player_gpui::config::{Config, ConfigLoadStatus};
use sotf_audio_player_gpui::keybindings::{KeymapPreset, get_keybindings_with_overrides};
use sotf_audio_player_gpui::ui;
use std::fs::OpenOptions;
use std::sync::Arc;

actions!(sotf_player, [Quit, NextScreen, PrevScreen]);

#[path = "main/assets.rs"]
mod assets;
#[path = "main/misc.rs"]
mod misc;
#[path = "main/types.rs"]
mod types;

use assets::Assets;
use assets::install_default_presets;
use types::Args;

/// Path for a diagnostic log file written before normal logging exists.
///
/// Windows/Linux: beside the executable. macOS: beside the executable is
/// inside the signed .app bundle (`Contents/MacOS/`), where writing breaks
/// the code seal — use `~/Library/Logs/SOTF/` instead.
fn diagnostic_log_path(file_name: &str) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    let path = std::env::var_os("HOME")
        .map(|home| std::path::PathBuf::from(home).join("Library/Logs/SOTF").join(file_name));
    #[cfg(not(target_os = "macos"))]
    let path = std::env::current_exe()
        .ok()
        .map(|exe| exe.with_file_name(file_name));
    if let Some(parent) = path.as_ref().and_then(|p| p.parent()) {
        let _ = std::fs::create_dir_all(parent);
    }
    path
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep the complete theme mapping or ordered application startup and capture workflow together"
)]
fn main() {
    // Install a panic hook that writes to a crash log file.
    // On Windows, #[windows_subsystem = "windows"] detaches the console so
    // panics are silently lost. This ensures we always have a crash report.
    std::panic::set_hook(Box::new(|info| {
        let crash_msg = format!(
            "SOTF CRASH at {}\n{}\nBacktrace:\n{:?}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            info,
            std::backtrace::Backtrace::force_capture(),
        );
        // Write to the diagnostic crash log (never inside the app bundle)
        if let Some(crash_path) = diagnostic_log_path("sotf_crash.log") {
            let _ = std::fs::write(&crash_path, &crash_msg);
        }
        // Also try the config dir
        if let Some(dir) = sotf_audio_player::config::get_app_config_dir() {
            let crash_path = dir.join("sotf_crash.log");
            let _ = std::fs::write(&crash_path, &crash_msg);
        }
        // Try stderr as last resort (works when run from a console)
        eprintln!("{crash_msg}");
    }));

    // Parse command line arguments (handles --version and --help)
    let args = Args::parse();

    // Capture the optional --size override so the GPUI `move` closure can use
    // it after `args` is partially consumed below. Option<(f32, f32)> is Copy.
    let cli_size_override: Option<(f32, f32)> = args.size;

    // Apply QA directory override before any config dir access.
    let qa_dir = args.qa;
    #[cfg(feature = "dev-api")]
    let qa_mode = qa_dir.is_some();
    #[cfg(feature = "dev-api")]
    let qa_onboarding = args.qa_onboarding;
    #[cfg(feature = "dev-api")]
    let background_qa =
        qa_mode && sotf_audio_player_gpui::app::dev_api::background_window_enabled();
    #[cfg(not(feature = "dev-api"))]
    let background_qa = false;
    if let Some(qa_dir) = qa_dir {
        sotf_audio_player::config::set_config_dir_override(qa_dir);
    }

    // Initialize logging to file
    if let Some(log_path) = sotf_audio_player::config::get_gpui_log_path() {
        // Initialize logging to file with restricted permissions (owner only)
        #[cfg(unix)]
        let log_result = {
            use std::os::unix::fs::OpenOptionsExt;
            OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600) // Owner read/write only
                .open(&log_path)
        };
        #[cfg(not(unix))]
        let log_result = OpenOptions::new().create(true).append(true).open(&log_path);

        if let Ok(log_file) = log_result {
            env_logger::Builder::from_default_env()
                .target(env_logger::Target::Pipe(Box::new(log_file)))
                .filter_level(log::LevelFilter::Debug)
                .filter_module("symphonia_core", log::LevelFilter::Warn)
                .filter_module("naga", log::LevelFilter::Warn)
                .init();
        } else {
            // Fallback to stderr if file cannot be opened
            env_logger::Builder::from_default_env()
                .filter_level(log::LevelFilter::Debug)
                .filter_module("symphonia_core", log::LevelFilter::Warn)
                .filter_module("naga", log::LevelFilter::Warn)
                .init();
        }
    } else {
        // Fallback to stderr if path cannot be determined
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .filter_module("symphonia_core", log::LevelFilter::Warn)
            .filter_module("naga", log::LevelFilter::Warn)
            .init();
    }

    // Install the engine's streaming-service resolver so the decoder thread
    // resolves `AudioSource::ServiceStream` itself at decode time (including
    // gapless preload). Must happen before server mode and before any playback.
    #[cfg(any(feature = "tidal", feature = "spotify"))]
    sotf_audio_player::install_service_stream_resolver();

    // Headless server mode — skip UI entirely
    if args.server {
        match sotf_audio_player::server::run_server_mode() {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("Server error: {e}");
                std::process::exit(1);
            }
        }
    }

    let t_startup = std::time::Instant::now();
    log::info!("SOTF GPUI Player starting...");

    // Install desktop integration on Linux (first-launch .desktop + icon)
    #[cfg(target_os = "linux")]
    {
        let icon_png = Assets::get("sotf.png");
        sotf_audio_player_gpui::desktop_integration::ensure_desktop_integration(
            icon_png.as_ref().map(|f| f.data.as_ref()),
        );
    }

    // Install default presets (only copies files that don't already exist)
    let t0 = std::time::Instant::now();
    install_default_presets();
    log::info!(
        "[startup] install_default_presets: {:.1}ms",
        t0.elapsed().as_secs_f64() * 1000.0
    );

    // Install signal handlers for clean shutdown on Ctrl-C (SIGINT) and SIGTERM
    #[expect(
        clippy::semicolon_outside_block,
        reason = "Keep the cfg guard on a complete statement block"
    )]
    #[cfg(unix)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};

        let shutdown_flag = Arc::new(AtomicBool::new(false));
        let flag_clone = Arc::clone(&shutdown_flag);

        // Startup hardening: signal-handler registration must not kill
        // startup if the platform refuses it. Log and run without handlers.
        if let Err(e) =
            signal_hook::flag::register(signal_hook::consts::SIGINT, Arc::clone(&shutdown_flag))
        {
            log::warn!("Failed to register SIGINT handler; continuing without it: {e}");
        }
        if let Err(e) = signal_hook::flag::register(signal_hook::consts::SIGTERM, flag_clone) {
            log::warn!("Failed to register SIGTERM handler; continuing without it: {e}");
        }

        std::thread::spawn(move || {
            while !shutdown_flag.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            log::info!("Signal received (SIGINT/SIGTERM), shutting down...");
            // Give a brief moment for any in-flight operations
            std::thread::sleep(std::time::Duration::from_millis(200));
            std::process::exit(0);
        });
    }

    // Write breadcrumbs to a startup log so we can diagnose silent crashes
    // (especially on Windows where #[windows_subsystem] eats all output).
    // On macOS the log must not land beside the executable: that directory is
    // inside the signed .app bundle, and writing there breaks the code seal
    // (codesign --verify fails with "a sealed resource is missing or
    // invalid"). Use ~/Library/Logs/SOTF/ instead.
    let breadcrumb = |msg: &str| {
        if let Some(path) = diagnostic_log_path("sotf_startup.log") {
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
                let _ = writeln!(
                    f,
                    "[{}] {}",
                    chrono::Local::now().format("%H:%M:%S%.3f"),
                    msg
                );
            }
        }
    };

    breadcrumb("=== SotF starting ===");
    breadcrumb("Creating platform...");

    #[cfg(target_os = "macos")]
    let platform = std::rc::Rc::new(gpui_macos::MacPlatform::new(false));
    #[cfg(target_os = "linux")]
    let platform = gpui_linux::current_platform(false);
    #[cfg(target_os = "windows")]
    let platform = std::rc::Rc::new(match gpui_windows::WindowsPlatform::new(false) {
        Ok(p) => {
            breadcrumb("Windows platform created OK");
            p
        }
        Err(e) => {
            breadcrumb(&format!("FATAL: Windows platform creation failed: {e}"));
            eprintln!("Failed to create Windows platform: {e}");
            std::process::exit(1);
        }
    });

    breadcrumb("Platform created, initializing GPUI Application...");

    log::info!(
        "[startup] pre-GPUI init: {:.1}ms",
        t_startup.elapsed().as_secs_f64() * 1000.0
    );

    gpui::Application::with_platform(platform)
        .with_assets(Assets)
        .run(move |cx| {
            breadcrumb("GPUI Application::run callback entered");
            // Register design system global (platform default initially)
            cx.set_global(gpui_design::DesignSystemState::new());
            #[cfg(feature = "dev-api")]
            cx.set_global(gpui_ui_kit::accessibility::AccessibilityTree::new());

            // Load custom fonts
            let fonts = vec![
                "fonts/B612-Regular.ttf",
                "fonts/B612-Italic.ttf",
                "fonts/B612-Bold.ttf",
                "fonts/B612-BoldItalic.ttf",
            ];

            let mut font_data = Vec::new();
            for path in fonts {
                if let Some(file) = Assets::get(path) {
                    font_data.push(file.data);
                } else {
                    log::warn!("Failed to load font: {path}");
                }
            }

            if !font_data.is_empty() {
                // Startup hardening: corrupt/missing embedded fonts must not
                // kill startup. Log and continue with system fonts.
                if let Err(e) = cx.text_system().add_fonts(font_data) {
                    log::error!("Failed to load embedded fonts; continuing with system fonts: {e}");
                }
            }

            // Load configuration to get language, keymap preset, and window geometry.
            #[cfg_attr(
                not(feature = "dev-api"),
                allow(
                    unused_variables,
                    reason = "Platform-specific callbacks do not consume every parameter"
                )
            )]
            let config_path_exists =
                sotf_audio_player::config::get_gpui_state_path().is_some_and(|path| path.exists());
            #[cfg_attr(
                not(feature = "dev-api"),
                allow(
                    unused_mut,
                    reason = "Other platform and feature configurations require mutation"
                )
            )]
            // Surface corrupt-config recovery instead of silently falling
            // back: a quarantined file has been backed up, a fresh start
            // has not ignored anything, and other failures are errors.
            let mut config = match Config::load_for_startup() {
                Ok(report) => {
                    match &report.status {
                        ConfigLoadStatus::Fresh => {
                            log::info!(
                                "No saved configuration found; starting with defaults"
                            );
                        }
                        ConfigLoadStatus::Loaded => {}
                        ConfigLoadStatus::Migrated { from_version } => {
                            log::info!(
                                "Migrated legacy configuration schema version {from_version} to current version in memory"
                            );
                        }
                        ConfigLoadStatus::Recovered {
                            backup_path,
                            error,
                        } => {
                            log::error!(
                                "Saved configuration was corrupt ({error}); original backed up to {} and starting with defaults",
                                backup_path.display()
                            );
                        }
                    }
                    Some(report.config)
                }
                Err(err) => {
                    log::error!(
                        "Failed to load configuration; starting with defaults in memory (saved file unchanged): {err}"
                    );
                    None
                }
            };
            #[cfg(feature = "dev-api")]
            if qa_mode
                && !config_path_exists
                && let Some(config) = config.as_mut()
            {
                config.release_channel = ReleaseChannel::Alpha;
            }
            let (language, keymap_preset, custom_keybindings, release_channel) =
                config.as_ref().map_or_else(
                    || {
                        (
                            Language::default(),
                            KeymapPreset::default(),
                            Vec::new(),
                            ReleaseChannel::default(),
                        )
                    },
                    |c| {
                        (
                            c.language,
                            c.keymap.preset,
                            c.keymap.custom_keybindings.clone(),
                            c.release_channel,
                        )
                    },
                );

            // Apply saved design language if present
            if let Some(dl) = config.as_ref().and_then(|c| c.design_language.as_ref()) {
                use gpui_design::{DesignSystem, DesignSystemState};
                let system = DesignSystem::from_language_id(dl)
                    .unwrap_or_else(DesignSystem::platform_default);
                cx.set_global(DesignSystemState::with_system(system));
            }

            let translations = Translations::for_language(language);

            // Register keyboard shortcuts
            cx.bind_keys(get_keybindings_with_overrides(
                keymap_preset,
                &custom_keybindings,
            ));

            // Build View menu items, filtering by release channel
            let mut view_menu_items = vec![
                MenuItem::action(translations.screen_library, SwitchToLibrary),
                MenuItem::action(translations.screen_studio, SwitchToStudio),
                MenuItem::action(translations.screen_studio_full, SwitchToPluginGraph),
                MenuItem::action(translations.screen_listening_test, SwitchToListeningTest),
                MenuItem::action(translations.screen_recording, SwitchToRecording),
            ];
            if release_channel.allows(Screen::RoomEq.maturity()) {
                view_menu_items.push(MenuItem::action(
                    translations.screen_room_eq,
                    SwitchToRoomEQ,
                ));
            }
            view_menu_items.push(MenuItem::action(
                translations.screen_headphone_eq,
                SwitchToHeadphoneEQ,
            ));
            view_menu_items.push(MenuItem::action(
                translations.screen_spinorama,
                SwitchToSpinorama,
            ));

            let mut app_menu_items = vec![
                MenuItem::action(translations.menu_about, About),
                MenuItem::separator(),
                MenuItem::action(translations.menu_open_config, OpenConfig),
                MenuItem::separator(),
            ];
            // Services submenu is macOS-only (no equivalent on Windows/Linux)
            #[expect(
                clippy::semicolon_outside_block,
                reason = "Keep the cfg guard on a complete statement block"
            )]
            #[cfg(target_os = "macos")]
            {
                app_menu_items.push(MenuItem::os_submenu("Services", SystemMenuType::Services));
                app_menu_items.push(MenuItem::separator());
            }
            app_menu_items.push(MenuItem::action(translations.menu_quit, QuitApp));

            cx.set_menus(vec![
                Menu {
                    name: format!("SotF-v{}", env!("CARGO_PKG_VERSION")).into(),
                    items: app_menu_items,
                    disabled: false,
                },
                Menu {
                    name: translations.menu_view.into(),
                    items: view_menu_items,
                    disabled: false,
                },
                Menu {
                    name: "Look&Feel".into(),
                    items: vec![
                        MenuItem::submenu(Menu {
                            name: "Design".into(),
                            items: std::iter::once(MenuItem::action(
                                "System",
                                SelectDesign { language: None },
                            ))
                            .chain(gpui_design::DesignLanguage::all().iter().map(|&language| {
                                MenuItem::action(
                                    if language == gpui_design::DesignLanguage::AppleHig {
                                        "iOS / iPadOS"
                                    } else {
                                        language.label()
                                    },
                                    SelectDesign {
                                        language: Some(language),
                                    },
                                )
                            }))
                            .collect(),
                            disabled: false,
                        }),
                        MenuItem::submenu(Menu {
                            name: "Theme".into(),
                            items: ThemeId::all()
                                .iter()
                                .map(|&theme_id| {
                                    MenuItem::action(theme_id.name(), SelectTheme { theme_id })
                                })
                                .chain(CommunityThemeId::all().iter().map(|&theme_id| {
                                    MenuItem::action(
                                        theme_id.name(),
                                        SelectCommunityTheme { theme_id },
                                    )
                                }))
                                .collect(),
                            disabled: false,
                        }),
                    ],
                    disabled: false,
                },
                Menu {
                    name: translations.menu_help.into(),
                    items: vec![
                        MenuItem::action("Screen Guide", ToggleScreenGuide),
                        MenuItem::action(translations.menu_keyboard_shortcuts, ToggleHelp),
                    ],
                    disabled: false,
                },
            ]);

            // Use window geometry from already loaded config, then apply
            // the --size CLI override (width/height only; origin still comes
            // from the saved preferences so the window appears where the
            // user last placed it).
            let mut window_geometry = config
                .as_ref()
                .map_or_default(|c| c.window_geometry.clone());
            if let Some((w, h)) = cli_size_override {
                log::info!(
                    "--size override: {w}x{h} (was {}x{})",
                    window_geometry.width,
                    window_geometry.height
                );
                window_geometry.width = w;
                window_geometry.height = h;
            }

            // Create window with app state
            let window = cx.open_window(
                WindowOptions {
                    app_id: Some("org.spinorama.sotf".into()),
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Point::new(px(window_geometry.x), px(window_geometry.y)),
                        size: Size {
                            width: px(window_geometry.width),
                            height: px(window_geometry.height),
                        },
                    })),
                    titlebar: Some(TitlebarOptions {
                        title: Some("SotF".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    window_background: WindowBackgroundAppearance::Opaque,
                    focus: !background_qa,
                    show: !background_qa,
                    kind: WindowKind::Normal,
                    is_movable: true,
                    app_owns_titlebar_drag: false,
                    inactive_frame_interval: Some(std::time::Duration::from_micros(33_333)),
                    display_id: None,
                    is_minimizable: true,
                    is_resizable: true,
                    tabbing_identifier: None,
                    window_decorations: None,
                    // The desktop shell keeps a persistent navigation sidebar.
                    // Below this size the main workflow controls become clipped;
                    // iOS uses the dedicated phone shell instead.
                    window_min_size: Some(Size {
                        width: px(700.0),
                        height: px(600.0),
                    }),
                    icon: None,
                },
                |_, cx| {
                    // Load configuration (directories, theme, etc.) before creating entities.
                    // Reuse the config already loaded in main() to avoid a second disk read.
                    let t0 = std::time::Instant::now();
                    let mut temp_app = App::new();
                    log::info!(
                        "[startup] App::new: {:.1}ms",
                        t0.elapsed().as_secs_f64() * 1000.0
                    );

                    let t0 = std::time::Instant::now();
                    let layout_state = if let Some(cfg) = config {
                        match temp_app.load_config_from(cfg) {
                            Ok(l) => l,
                            Err(e) => {
                                log::warn!("Could not load saved configuration: {e}");
                                LayoutState::default()
                            }
                        }
                    } else {
                        LayoutState::default()
                    };
                    log::info!(
                        "[startup] load_config: {:.1}ms",
                        t0.elapsed().as_secs_f64() * 1000.0
                    );
                    #[cfg(feature = "dev-api")]
                    if qa_mode && !qa_onboarding {
                        temp_app.tutorial.completed = true;
                        temp_app.ui_state.input_mode =
                            sotf_audio_player_gpui::app::InputMode::Normal;
                        temp_app.ui_state.startup_db_check_done = true;
                        temp_app.library_view.loading_initial_data = false;
                    }

                    let player = Player::new();
                    // Apply loaded volume to player
                    if let Err(e) = player.set_volume(temp_app.playback.volume) {
                        log::warn!("Failed to set initial volume: {e}");
                    }

                    let layout = cx.new(|_| layout_state);
                    // PlayerHandle owns the player actor and exposes only asynchronous
                    // commands plus immutable snapshots to the UI.
                    let player_handle = PlayerHandle::new(player);

                    // Create application state
                    // Note: Database loading is deferred to after UI renders via check_library_on_startup()
                    let app_state = cx.new(|_cx| {
                        let mut app = temp_app;
                        // Load output devices
                        let t0 = std::time::Instant::now();
                        app.load_audio_devices();
                        log::info!(
                            "[startup] load_audio_devices: {:.1}ms",
                            t0.elapsed().as_secs_f64() * 1000.0
                        );

                        AppState {
                            app,
                            layout,
                            player: player_handle,
                        }
                    });

                    // Note: Window close and quit handling is done in PlayerView::quit_app
                    // which saves window geometry before quitting

                    // Build the root view
                    cx.new(|cx| ui::PlayerView::new(app_state.clone(), cx))
                },
            );

            #[cfg(feature = "dev-api")]
            {
                if qa_mode {
                    if let Ok(handle) = window.as_ref() {
                        let port: u16 = std::env::var("SOTF_DEV_API_PORT")
                            .ok()
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(7777);
                        sotf_audio_player_gpui::app::dev_api::start(cx, port, (*handle).into());
                    } else if let Err(error) = window.as_ref() {
                        eprintln!("failed to open QA window; dev-api cannot start: {error:#}");
                        log::error!("failed to open QA window; dev-api cannot start: {error:#}");
                        cx.quit();
                    }
                } else {
                    log::warn!(
                        "dev-api feature is compiled but --qa was not provided; dev API disabled"
                    );
                }
            }

            let _ = window;
        });
}

#[cfg(test)]
mod tests {
    use super::diagnostic_log_path;

    #[test]
    fn diagnostic_log_uses_requested_file_name() {
        let path = diagnostic_log_path("sotf_probe.log").expect("log path");
        assert_eq!(
            path.file_name().and_then(|n| n.to_str()),
            Some("sotf_probe.log")
        );
    }

    /// Regression: on macOS the diagnostic logs used to be written beside the
    /// executable, i.e. inside the signed .app bundle, which invalidated the
    /// code seal on first launch. They must live under ~/Library/Logs.
    #[cfg(target_os = "macos")]
    #[test]
    fn diagnostic_log_stays_out_of_app_bundle() {
        let path = diagnostic_log_path("sotf_startup.log").expect("log path");
        let home = std::env::var_os("HOME").expect("HOME set in test env");
        let expected = std::path::PathBuf::from(home).join("Library/Logs/SOTF");
        assert!(
            path.starts_with(&expected),
            "expected {path:?} under {expected:?}"
        );
        if let Ok(exe) = std::env::current_exe() {
            assert_ne!(path.parent(), exe.parent());
        }
    }
}
