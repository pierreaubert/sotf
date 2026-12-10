//! Keybindings configuration module.
//!
//! Provides configurable keymaps with preset support for different editing styles:
//! - Default: Custom keybindings optimized for audio player
//! - Vim: Vim-style navigation (hjkl, etc.)
//! - Emacs: Emacs-style navigation (C-n, C-p, etc.)
//! - `VSCode`: VSCode-style shortcuts

mod catalog;
mod common;
mod emacs;
pub(crate) mod listening_test;
mod plugin_graph;
mod plugins;
mod vim;
mod volume;
mod vscode;

use crate::app::actions;
use gpui::{Action, DummyKeyboardMapper, KeyBinding, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use common::{common_bindings, plugin_rack_bindings};
use emacs::emacs_bindings;
use listening_test::listening_test_bindings;
use plugin_graph::plugin_graph_bindings;
use plugins::{eq_chart_bindings, plugin_control_bindings};
use vim::vim_bindings;
use volume::volume_control_bindings;
use vscode::vscode_bindings;

// Re-export core types from gpui-keybinding
pub use gpui_keybinding::KeymapPreset;

// App-specific keybinding category — wraps the generic one with audio-player-specific categories.
// We keep this local because the categories (Playback, Queue, Plugins, LevelMeters, ScreenSwitch)
// are specific to the audio player, not generic enough for the framework crate.
/// Keybinding category for help display
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeybindingCategory {
    Playback,
    Navigation,
    ScreenSwitch,
    Library,
    Queue,
    Plugins,
    ListeningTests,
    LevelMeters,
    System,
}

impl KeybindingCategory {
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            KeybindingCategory::Playback => "Playback",
            KeybindingCategory::Navigation => "Navigation",
            KeybindingCategory::ScreenSwitch => "Screen Switching",
            KeybindingCategory::Library => "Library",
            KeybindingCategory::Queue => "Queue",
            KeybindingCategory::Plugins => "Plugins",
            KeybindingCategory::ListeningTests => "Listening Tests",
            KeybindingCategory::LevelMeters => "Level Meters",
            KeybindingCategory::System => "System",
        }
    }

    #[must_use]
    pub fn all() -> &'static [KeybindingCategory] {
        &[
            KeybindingCategory::Playback,
            KeybindingCategory::Navigation,
            KeybindingCategory::ScreenSwitch,
            KeybindingCategory::Library,
            KeybindingCategory::Queue,
            KeybindingCategory::Plugins,
            KeybindingCategory::ListeningTests,
            KeybindingCategory::LevelMeters,
            KeybindingCategory::System,
        ]
    }
}

/// A documented keybinding for help display
#[derive(Debug, Clone)]
pub struct DocumentedKeybinding {
    pub key: String,
    pub raw_key_spec: String,
    pub description: &'static str,
    pub category: KeybindingCategory,
    pub action_name: Option<&'static str>,
}

/// One localized, executable command-palette row derived from a documented
/// runtime keybinding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteCommand {
    pub action_name: &'static str,
    pub key: String,
    pub description: String,
    pub category: String,
}

/// A persisted user override for one executable application action.
///
/// Action names come from GPUI's stable [`Action::name`] identifier. The raw
/// key specification uses the same syntax as [`KeyBinding::new`], for example
/// `"space"`, `"secondary-k"`, or `"ctrl-x p"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomKeybinding {
    pub action_name: String,
    pub key_spec: String,
}

impl CustomKeybinding {
    pub fn new(action_name: impl Into<String>, key_spec: impl Into<String>) -> Self {
        Self {
            action_name: action_name.into(),
            key_spec: key_spec.into(),
        }
    }
}

/// A conflict between a pending custom shortcut and an executable action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeybindingConflict {
    pub existing_action_name: String,
    pub key_spec: String,
}

/// Get all keybindings for a given preset
#[must_use]
pub fn get_keybindings(preset: KeymapPreset) -> Vec<KeyBinding> {
    let mut bindings = Vec::new();

    // Common bindings shared across all presets
    bindings.extend(common_bindings());

    // Preset-specific bindings
    match preset {
        KeymapPreset::Default => bindings.extend(default_bindings()),
        KeymapPreset::Vim => bindings.extend(vim_bindings()),
        KeymapPreset::Emacs => bindings.extend(emacs_bindings()),
        KeymapPreset::VSCode => bindings.extend(vscode_bindings()),
    }

    bindings.push(command_palette_binding(preset));

    // These overlap general navigation and volume keys. Register them after
    // preset bindings so the more specific PluginRack context wins in Studio.
    bindings.extend(plugin_rack_bindings());
    bindings.extend(plugin_graph_bindings());

    // Volume control context bindings (always active when volume control is focused)
    bindings.extend(volume_control_bindings());

    // Plugin control context bindings (active when a plugin parameter control is focused)
    bindings.extend(plugin_control_bindings());
    bindings.extend(eq_chart_bindings());
    bindings.extend(listening_test_bindings());

    // GPUI resolves action bindings before raw key handlers, with later
    // matches taking precedence. Keep the selector's keys after all presets.
    // Focused sliders own their value keys before player and rack navigation.
    for key in [
        "left", "right", "up", "down", "home", "end", "pageup", "pagedown",
    ] {
        for modifier in ["", "shift-", "ctrl-", "cmd-"] {
            bindings.push(KeyBinding::new(
                &format!("{modifier}{key}"),
                gpui::NoAction,
                Some("SliderControl"),
            ));
        }
    }
    bindings.extend(
        ["enter", "space", "escape", "up", "down"]
            .map(|key| KeyBinding::new(key, gpui::NoAction, Some("SpatialReferenceSelect"))),
    );
    bindings.extend(
        ["enter", "space", "escape", "up", "down"]
            .map(|key| KeyBinding::new(key, gpui::NoAction, Some("InterfaceModelSelect"))),
    );
    bindings.extend(
        ["enter", "space", "escape", "up", "down"]
            .map(|key| KeyBinding::new(key, gpui::NoAction, Some("UpmixerOutputSelect"))),
    );
    bindings.extend(
        ["enter", "space", "escape", "up", "down"]
            .map(|key| KeyBinding::new(key, gpui::NoAction, Some("EqHeaderSelect"))),
    );
    bindings.extend(
        ["enter", "space", "escape", "up", "down"]
            .map(|key| KeyBinding::new(key, gpui::NoAction, Some("PluginLayoutChoiceSelect"))),
    );

    bindings.extend(
        ["enter", "space", "escape"]
            .into_iter()
            .map(|key| KeyBinding::new(key, gpui::NoAction, Some("SidebarOutputMenu"))),
    );

    bindings
}

fn binding_key_spec(binding: &KeyBinding) -> String {
    binding
        .keystrokes()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn binding_with_key_spec(template: &KeyBinding, key_spec: &str) -> Result<KeyBinding, String> {
    KeyBinding::load(
        key_spec,
        template.action().boxed_clone(),
        template.predicate(),
        false,
        template.action_input(),
        &DummyKeyboardMapper,
    )
    .map_err(|error| error.to_string())
}

/// Build the exact runtime keymap after applying persisted custom shortcuts.
///
/// A custom shortcut replaces every preset binding for its action. When the
/// user explicitly chose Overwrite in Settings, the custom shortcut also
/// suppresses any other action using the same key sequence. Removing the
/// override therefore restores the preset and any shortcut it displaced.
pub fn get_keybindings_with_overrides(
    preset: KeymapPreset,
    overrides: &[CustomKeybinding],
) -> Vec<KeyBinding> {
    let base_bindings = get_keybindings(preset);
    let mut replacements = Vec::new();

    for custom in overrides {
        let Some(template) = base_bindings
            .iter()
            .find(|binding| binding.action().name() == custom.action_name)
        else {
            log::warn!(
                "Ignoring custom keybinding for unknown action: {}",
                custom.action_name
            );
            continue;
        };
        match binding_with_key_spec(template, &custom.key_spec) {
            Ok(binding) => replacements.push(binding),
            Err(error) => log::warn!(
                "Ignoring invalid custom keybinding '{}' for {}: {error}",
                custom.key_spec,
                custom.action_name
            ),
        }
    }

    let overridden_actions = replacements
        .iter()
        .map(|binding| binding.action().name())
        .collect::<HashSet<_>>();
    let replacement_keys = replacements
        .iter()
        .map(binding_key_spec)
        .collect::<HashSet<_>>();

    let mut bindings = base_bindings
        .into_iter()
        .filter(|binding| !overridden_actions.contains(binding.action().name()))
        .filter(|binding| !replacement_keys.contains(&binding_key_spec(binding)))
        .collect::<Vec<_>>();
    bindings.extend(replacements);
    bindings
}

/// Detect the executable action that would be displaced by a pending edit.
///
/// # Errors
/// Returns an error if a keybinding cannot be parsed or the action registry is inconsistent.
pub fn keybinding_conflict(
    preset: KeymapPreset,
    overrides: &[CustomKeybinding],
    action_name: &str,
    key_spec: &str,
) -> Result<Option<KeybindingConflict>, String> {
    let base_bindings = get_keybindings(preset);
    let template = base_bindings
        .iter()
        .find(|binding| binding.action().name() == action_name)
        .ok_or_else(|| format!("Unknown keybinding action: {action_name}"))?;
    let candidate = binding_with_key_spec(template, key_spec)?;
    let candidate_key = binding_key_spec(&candidate);

    let other_overrides = overrides
        .iter()
        .filter(|custom| custom.action_name != action_name)
        .cloned()
        .collect::<Vec<_>>();
    Ok(get_keybindings_with_overrides(preset, &other_overrides)
        .into_iter()
        .find(|binding| {
            binding.action().name() != action_name && binding_key_spec(binding) == candidate_key
        })
        .map(|binding| KeybindingConflict {
            existing_action_name: binding.action().name().to_string(),
            key_spec: candidate_key,
        }))
}

/// Upsert one custom shortcut. Overwriting a custom shortcut removes any
/// conflicting custom override; preset conflicts are suppressed at runtime.
pub fn set_custom_keybinding(
    overrides: &mut Vec<CustomKeybinding>,
    action_name: impl Into<String>,
    key_spec: impl Into<String>,
) {
    let action_name = action_name.into();
    let key_spec = key_spec.into();
    overrides.retain(|custom| custom.action_name != action_name && custom.key_spec != key_spec);
    overrides.push(CustomKeybinding::new(action_name, key_spec));
}

/// Get documented help/editor rows from the exact effective runtime keymap.
#[must_use]
pub fn get_documented_keybindings_with_overrides(
    preset: KeymapPreset,
    overrides: &[CustomKeybinding],
) -> Vec<DocumentedKeybinding> {
    let runtime_bindings = get_keybindings_with_overrides(preset, overrides);
    catalog::documented_keybindings_from_runtime(&runtime_bindings)
}

fn command_palette_binding(preset: KeymapPreset) -> KeyBinding {
    let key = match preset {
        KeymapPreset::Emacs => "ctrl-x p",
        KeymapPreset::Default | KeymapPreset::Vim | KeymapPreset::VSCode => "secondary-k",
    };
    KeyBinding::new(key, actions::ToggleCommandPalette, None)
}

/// Default preset - custom bindings optimized for the audio player
fn default_bindings() -> Vec<KeyBinding> {
    vec![
        // Track navigation - PlayerView context to allow typing in search
        KeyBinding::new("n", actions::NextTrack, Some("PlayerView")),
        KeyBinding::new(">", actions::NextTrack, Some("PlayerView")),
        KeyBinding::new("b", actions::PrevTrack, Some("PlayerView")),
        KeyBinding::new("<", actions::PrevTrack, Some("PlayerView")),
        // Volume - PlayerView context to allow typing +/- in search
        KeyBinding::new("+", actions::VolumeUp, Some("PlayerView")),
        KeyBinding::new("=", actions::VolumeUp, Some("PlayerView")),
        KeyBinding::new("-", actions::VolumeDown, Some("PlayerView")),
        KeyBinding::new("_", actions::VolumeDown, Some("PlayerView")),
        KeyBinding::new("ctrl-up", actions::VolumeUpSmall, None),
        KeyBinding::new("ctrl-down", actions::VolumeDownSmall, None),
        // Theme and language - PlayerView context to allow typing T in search
        KeyBinding::new("shift-t", actions::CycleTheme, Some("PlayerView")),
        KeyBinding::new("alt-l", actions::CycleLanguage, None),
        // Search and view toggles - "/" toggles search, so keep it working in PlayerView
        KeyBinding::new("/", actions::ToggleSearch, Some("PlayerView")),
        KeyBinding::new("t", actions::ToggleLibraryView, Some("PlayerView")),
        KeyBinding::new("?", actions::ToggleHelp, Some("PlayerView")),
        KeyBinding::new("shift-?", actions::ToggleHelpSupport, Some("PlayerView")),
        KeyBinding::new("f1", actions::ToggleScreenGuide, None),
        // Sort and filter cycling
        KeyBinding::new("s", actions::CycleSortOrder, Some("PlayerView")),
        KeyBinding::new("c", actions::CycleChannelFilter, Some("PlayerView")),
        // Navigation - PlayerView context so NumberInput/Input editing isn't intercepted
        KeyBinding::new("left", actions::SelectLeft, Some("PlayerView")),
        KeyBinding::new("right", actions::SelectRight, Some("PlayerView")),
        KeyBinding::new("up", actions::SelectUp, Some("PlayerView")),
        KeyBinding::new("down", actions::SelectDown, Some("PlayerView")),
        // Vim-style navigation alternatives (hjkl)
        KeyBinding::new("h", actions::SelectLeft, Some("PlayerView")),
        KeyBinding::new("l", actions::SelectRight, Some("PlayerView")),
        KeyBinding::new("k", actions::SelectUp, Some("PlayerView")),
        KeyBinding::new("j", actions::SelectDown, Some("PlayerView")),
        // Page navigation - PlayerView context so text editing isn't intercepted
        KeyBinding::new("pageup", actions::SelectPrevPage, Some("PlayerView")),
        KeyBinding::new("pagedown", actions::SelectNextPage, Some("PlayerView")),
        // Library pagination (Ctrl/Cmd for page switching) - keep global
        KeyBinding::new("ctrl-left", actions::PrevPage, None),
        KeyBinding::new("ctrl-right", actions::NextPage, None),
        KeyBinding::new("cmd-left", actions::PrevPage, None),
        KeyBinding::new("cmd-right", actions::NextPage, None),
        // Enter action - PlayerView context so text editing can use Enter
        KeyBinding::new("a", actions::Enter, Some("PlayerView")),
        // Remove/delete
        KeyBinding::new("d", actions::RemoveItem, Some("PlayerView")),
        KeyBinding::new("delete", actions::RemoveItem, Some("PlayerView")),
        // Plugin controls - PlayerView context
        KeyBinding::new("u", actions::MovePluginUp, Some("PlayerView")),
        KeyBinding::new("shift-n", actions::MovePluginDown, Some("PlayerView")),
        // Directory management
        KeyBinding::new("shift-a", actions::AddDirectory, Some("PlayerView")),
        KeyBinding::new(
            "secondary-shift-s",
            actions::ScanLibrary,
            Some("PlayerView"),
        ),
        KeyBinding::new("S", actions::SwitchToSettings, Some("PlayerView")),
        // Level meter controls - PlayerView context so text editing isn't intercepted
        KeyBinding::new(
            "ctrl-tab",
            actions::SelectNextMeterGroup,
            Some("PlayerView"),
        ),
        KeyBinding::new(
            "ctrl-shift-tab",
            actions::SelectPrevMeterGroup,
            Some("PlayerView"),
        ),
        KeyBinding::new("m", actions::ToggleMeterMute, Some("PlayerView")),
        KeyBinding::new("shift-m", actions::ToggleMeterSolo, Some("PlayerView")),
        KeyBinding::new("ctrl-m", actions::ToggleMeterDim, None),
        KeyBinding::new("x", actions::ClearMeterMutesSolos, Some("PlayerView")),
    ]
}

/// Get documented keybindings from the exact runtime registrations for the
/// selected preset. Semantic descriptions live in the catalog, while key
/// labels are generated from `KeyBinding::keystrokes()` so they cannot drift.
#[must_use]
pub fn get_documented_keybindings(preset: KeymapPreset) -> Vec<DocumentedKeybinding> {
    let runtime_bindings = get_keybindings(preset);
    catalog::documented_keybindings_from_runtime(&runtime_bindings)
}

/// Get contextual help for one screen from the authoritative runtime
/// registrations. The screen catalog contributes descriptions and semantic
/// grouping only; key labels always come from `KeyBinding::keystrokes()`.
#[must_use]
pub fn get_documented_keybindings_for_screen(
    screen: crate::app::Screen,
    preset: KeymapPreset,
) -> Vec<DocumentedKeybinding> {
    let runtime_bindings = get_keybindings(preset);
    catalog::documented_keybindings_for_screen_from_runtime(screen, &runtime_bindings)
}

/// Contextual shortcut labels with the same overrides as the active keymap.
#[must_use]
pub fn get_documented_keybindings_for_screen_with_overrides(
    screen: crate::app::Screen,
    preset: KeymapPreset,
    overrides: &[CustomKeybinding],
) -> Vec<DocumentedKeybinding> {
    let runtime_bindings = get_keybindings_with_overrides(preset, overrides);
    catalog::documented_keybindings_for_screen_from_runtime(screen, &runtime_bindings)
}

/// Search executable command-palette rows using gpui-keybinding's discovery
/// backend. Copy and categories are localized before indexing, so queries work
/// in the language currently shown by the application.
pub fn search_command_palette_commands(
    preset: KeymapPreset,
    query: &str,
    action_text: impl Fn(&'static str) -> &'static str,
    category_text: impl Fn(KeybindingCategory) -> &'static str,
) -> Vec<CommandPaletteCommand> {
    use gpui_keybinding::{
        DocumentedKeybinding as ToolkitDocumentedKeybinding,
        KeybindingCategory as ToolkitKeybindingCategory, command_palette_entries,
        search_command_palette,
    };

    let source = get_documented_keybindings(preset)
        .into_iter()
        .filter_map(|binding| {
            let action_name = binding.action_name?;
            Some((
                action_name,
                binding.key,
                binding.raw_key_spec,
                action_text(binding.description).to_string(),
                category_text(binding.category).to_string(),
            ))
        })
        .collect::<Vec<_>>();

    let searchable = source
        .iter()
        .map(|(_, key, raw_key_spec, description, category)| {
            ToolkitDocumentedKeybinding::new(
                key.clone(),
                description.clone(),
                ToolkitKeybindingCategory::Custom(category.clone()),
            )
            .with_raw_key_spec(raw_key_spec.clone())
        })
        .collect::<Vec<_>>();
    let entries = command_palette_entries(&searchable);

    search_command_palette(&entries, query)
        .into_iter()
        .filter_map(|entry| {
            source
                .iter()
                .find(|(_, key, _, description, category)| {
                    *key == *entry.key
                        && *description == *entry.description
                        && category.as_str() == entry.category.name()
                })
                .map(
                    |(action_name, key, _, description, category)| CommandPaletteCommand {
                        action_name,
                        key: key.clone(),
                        description: description.clone(),
                        category: category.clone(),
                    },
                )
        })
        .collect()
}

/// Clone the exact action registered for a palette row. Dispatching this box
/// therefore reaches the same handler as pressing the documented shortcut.
#[must_use]
pub fn command_palette_action(preset: KeymapPreset, action_name: &str) -> Option<Box<dyn Action>> {
    get_keybindings(preset)
        .into_iter()
        .find(|binding| binding.action().name() == action_name)
        .map(|binding| binding.action().boxed_clone())
}

/// Validate the authoritative runtime/documentation registry for one preset.
/// This is intentionally public so integration and release QA can enforce the
/// same conflict and missing-command rules used by the application.
///
/// # Errors
/// Returns an error if a keybinding cannot be parsed or the action registry is inconsistent.
pub fn validate_keybinding_registry(preset: KeymapPreset) -> Result<(), String> {
    use std::collections::BTreeMap;

    let runtime_bindings = get_keybindings(preset);
    let mut seen = BTreeMap::new();
    for binding in &runtime_bindings {
        let keys = binding
            .keystrokes()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let context = format!("{:?}", binding.predicate());
        let action = binding.action().name();
        let identity = (context, keys);
        if let Some(previous) = seen.insert(identity.clone(), action) {
            return Err(format!(
                "{preset:?} registers both {previous} and {action} for {identity:?}"
            ));
        }
    }

    let missing = catalog::missing_documented_commands(&runtime_bindings);
    if !missing.is_empty() {
        return Err(format!(
            "{preset:?} is missing runtime commands documented as: {}",
            missing.join(", ")
        ));
    }
    Ok(())
}
