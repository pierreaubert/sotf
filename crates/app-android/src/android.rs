use std::borrow::Cow;
use std::sync::OnceLock;

use gpui::{AppContext, AssetSource, SharedString, WindowOptions};
use rust_embed::RustEmbed;
use sotf_audio_player::Player;
use sotf_audio_player_gpui::app::player_handle::PlayerHandle;
use sotf_audio_player_gpui::app::state::ui::LayoutState;
use sotf_audio_player_gpui::app::{App, AppState};
use sotf_audio_player_gpui::ui::PlayerView;

static PLAYER: OnceLock<PlayerHandle> = OnceLock::new();

#[derive(RustEmbed)]
#[folder = "../app-gpui/assets"]
#[include = "icons/*.svg"]
#[include = "fonts/*.ttf"]
#[include = "brands/*.jpg"]
#[include = "brands/*.jpeg"]
#[include = "brands/*.png"]
#[include = "brands/*.webp"]
#[include = "tutorial/*.webp"]
#[include = "sotf.jpg"]
#[include = "sotf.png"]
#[include = "presets/*.json"]
struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        Self::get(path)
            .map(|file| Some(file.data))
            .ok_or_else(|| anyhow::anyhow!("Could not find asset at path \"{path}\""))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(sotf_audio_player_gpui::asset_cache::cached_asset_list(
            path,
            Self::iter(),
        ))
    }
}

#[unsafe(no_mangle)]
pub fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("SOTF"),
    );
    gpui_android::android::jni::install_panic_hook();

    if let Some(path) = app.internal_data_path() {
        static CONFIG_DIR: std::sync::Once = std::sync::Once::new();
        CONFIG_DIR.call_once(|| sotf_audio_player::config::set_config_dir_override(path));
    } else {
        log::error!("Android internal data directory is unavailable");
        return;
    }

    // Install before restoring or starting playback, including gapless preloads.
    sotf_audio_player::install_service_stream_resolver();

    gpui_android::android::jni::init_platform(&app);
    let Some(platform) = gpui_android::android::jni::shared_platform() else {
        log::error!("Android GPUI platform initialization failed");
        return;
    };

    gpui::Application::with_platform(platform.into_rc())
        .with_assets(Assets)
        .run(|cx| {
            cx.set_global(gpui_design::DesignSystemState::new());
            let fonts = [
                "fonts/B612-Regular.ttf",
                "fonts/B612-Italic.ttf",
                "fonts/B612-Bold.ttf",
                "fonts/B612-BoldItalic.ttf",
            ]
            .into_iter()
            .filter_map(|path| Assets::get(path).map(|file| file.data))
            .collect();
            if let Err(error) = cx.text_system().add_fonts(fonts) {
                log::warn!("Failed to load embedded fonts: {error}");
            }

            let window = cx.open_window(WindowOptions::default(), |window, cx| {
                let mut app = App::new();
                let layout_state = app.load_config().unwrap_or_else(|error| {
                    log::warn!("Could not load saved configuration: {error}");
                    LayoutState::default()
                });
                if app.audio_device_state.current_output_device_name.is_none() {
                    app.audio_device_state.follow_system_default = true;
                }
                let player = PLAYER
                    .get_or_init(|| {
                        let player = Player::new();
                        if let Err(error) = player.set_volume(app.playback.volume) {
                            log::warn!("Could not set initial volume: {error}");
                        }
                        PlayerHandle::new(player)
                    })
                    .clone();
                crate::session::restore(&mut app);
                app.load_audio_devices();
                let layout = cx.new(|_| layout_state);
                sotf_audio_player_gpui::android_playback::bind(&player);
                let state = cx.new(|_| AppState {
                    app,
                    layout,
                    player,
                });
                let state_for_shutdown = state.clone();
                cx.on_app_quit(move |cx| {
                    state_for_shutdown.update(cx, |state, _| {
                        crate::session::retain(&mut state.app, &state.player);
                    });
                    async {}
                })
                .detach();
                cx.new(|cx| {
                    cx.observe_window_activation(window, |view: &mut PlayerView, window, cx| {
                        if !window.is_window_active() {
                            view.state.update(cx, |state, cx| {
                                let layout = state.layout.read(cx);
                                if let Err(error) = state.app.save_config(layout) {
                                    log::warn!("Failed to save state on background: {error}");
                                }
                            });
                        }
                    })
                    .detach();
                    PlayerView::new(state, cx)
                })
            });
            match window {
                Ok(_) => cx.activate(true),
                Err(error) => log::error!("Failed to open Android player window: {error}"),
            }
        });
}
