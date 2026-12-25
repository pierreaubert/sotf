use super::plugin_theme_id::PluginThemeId;
use super::rack_theme_state::RackThemeState;
use super::resolve_plugin_theme;
use crate::theme::Theme;
use std::collections::HashMap;

use super::*;

#[test]
fn id_default_is_graphite() {
    assert_eq!(PluginThemeId::default(), PluginThemeId::Graphite);
}

#[test]
fn id_cycle_visits_all_three() {
    let mut id = PluginThemeId::Graphite;
    let mut seen = vec![id];
    for _ in 0..3 {
        id = id.next();
        seen.push(id);
    }
    // Cycle of length 3 returns to start by step 3.
    assert_eq!(seen[0], seen[3]);
    // All three are present in the first three steps.
    assert!(seen.contains(&PluginThemeId::Graphite));
    assert!(seen.contains(&PluginThemeId::StudioCream));
    assert!(seen.contains(&PluginThemeId::Brutalist));
}

#[test]
fn override_wins_over_rack_default() {
    let mut state = RackThemeState {
        rack_theme: PluginThemeId::Graphite,
        ..Default::default()
    };
    state.set_override(2, PluginThemeId::Brutalist);
    assert_eq!(state.resolved_id(2), PluginThemeId::Brutalist);
    assert_eq!(state.resolved_id(0), PluginThemeId::Graphite);
    assert_eq!(state.resolved_id(1), PluginThemeId::Graphite);
}

#[test]
fn clear_override_reverts_to_rack() {
    let mut state = RackThemeState {
        rack_theme: PluginThemeId::Graphite,
        ..Default::default()
    };
    state.set_override(2, PluginThemeId::Brutalist);
    state.clear_override(2);
    assert_eq!(state.resolved_id(2), PluginThemeId::Graphite);
    assert!(state.overrides.is_empty());
}

#[test]
fn swap_overrides_with_two_set_swaps_them() {
    let mut state = RackThemeState {
        rack_theme: PluginThemeId::Graphite,
        ..Default::default()
    };
    state.set_override(1, PluginThemeId::StudioCream);
    state.set_override(2, PluginThemeId::Brutalist);
    state.swap_overrides(1, 2);
    assert_eq!(state.resolved_id(1), PluginThemeId::Brutalist);
    assert_eq!(state.resolved_id(2), PluginThemeId::StudioCream);
}

#[test]
fn swap_overrides_with_one_set_moves_it() {
    let mut state = RackThemeState {
        rack_theme: PluginThemeId::Graphite,
        ..Default::default()
    };
    state.set_override(1, PluginThemeId::Brutalist);
    // index 2 has no override → after swap, index 2 has Brutalist, 1 reverts.
    state.swap_overrides(1, 2);
    assert_eq!(state.resolved_id(1), PluginThemeId::Graphite);
    assert_eq!(state.resolved_id(2), PluginThemeId::Brutalist);
    assert_eq!(state.overrides.len(), 1);
}

#[test]
fn swap_overrides_self_is_noop() {
    let mut state = RackThemeState {
        rack_theme: PluginThemeId::Graphite,
        ..Default::default()
    };
    state.set_override(1, PluginThemeId::Brutalist);
    state.swap_overrides(1, 1);
    assert_eq!(state.resolved_id(1), PluginThemeId::Brutalist);
}

#[test]
fn on_plugin_removed_shifts_higher_indices_down() {
    let mut state = RackThemeState {
        rack_theme: PluginThemeId::Graphite,
        ..Default::default()
    };
    state.set_override(0, PluginThemeId::Brutalist);
    state.set_override(2, PluginThemeId::StudioCream);
    state.set_override(4, PluginThemeId::Brutalist);

    // Remove plugin at index 2: index 0 stays, index 4 → 3, index 2 dropped.
    state.on_plugin_removed(2);

    assert_eq!(state.resolved_id(0), PluginThemeId::Brutalist);
    assert_eq!(state.resolved_id(2), PluginThemeId::Graphite); // dropped
    assert_eq!(state.resolved_id(3), PluginThemeId::Brutalist); // was 4
    assert_eq!(state.overrides.len(), 2);
}

#[test]
fn apply_to_overrides_chassis_fields_only() {
    use crate::theme::ThemeId;
    let base = crate::theme::Theme::from_id(ThemeId::Dark);
    let chassis = PluginThemeId::Brutalist.theme();
    let merged = chassis.apply_to(&base);

    // Chassis-affecting fields are replaced with PluginTheme values.
    assert_eq!(merged.background, chassis.chassis_bg_top);
    assert_eq!(merged.background_secondary, chassis.panel_bg);
    assert_eq!(merged.surface, chassis.panel_bg);
    assert_eq!(merged.border, chassis.section_divider);
    assert_eq!(merged.accent, chassis.accent);
    assert_eq!(merged.text_primary, chassis.ink_hi);
    assert_eq!(merged.text_secondary, chassis.ink);
    assert_eq!(merged.text_muted, chassis.ink_mid);

    // Semantic colors are inherited from the base theme — the brutalist
    // chassis must not erase the global error / warning palette.
    assert_eq!(merged.error, base.error);
    assert_eq!(merged.warning, base.warning);
    assert_eq!(merged.success, base.success);

    // Meter palette is preserved (used by the meter plugin family).
    assert_eq!(merged.meter_normal, base.meter_normal);
    assert_eq!(merged.meter_warning, base.meter_warning);
    assert_eq!(merged.meter_clip, base.meter_clip);
}

#[test]
fn accessibility_palettes_use_the_high_contrast_chassis() {
    use crate::theme::ThemeId;

    let app_theme = Theme::from_id(ThemeId::Protanopia);
    assert_eq!(
        plugin_theme_id_for_app_theme(PluginThemeId::Graphite, &app_theme, ThemeId::Protanopia,),
        PluginThemeId::Brutalist
    );
    assert_eq!(
        plugin_theme_id_for_app_theme(
            PluginThemeId::StudioCream,
            &Theme::from_id(ThemeId::BlackAndWhite),
            ThemeId::BlackAndWhite,
        ),
        PluginThemeId::Brutalist
    );
}

#[test]
fn set_override_does_not_silently_validate_index() {
    // The state object itself does not know how many plugins exist —
    // bounds checking is the caller's responsibility. This test pins
    // that contract so a future refactor doesn't accidentally start
    // dropping out-of-range overrides (which would also paper over
    // legitimate caller bugs).
    let mut state = RackThemeState::default();
    state.set_override(99, PluginThemeId::Brutalist);
    assert_eq!(state.overrides.len(), 1);
    assert_eq!(state.resolved_id(99), PluginThemeId::Brutalist);
}

#[test]
fn each_preset_resolves_to_a_distinct_theme() {
    // Sanity: presets must produce theme structs (no panics in match arms).
    let _g = PluginThemeId::Graphite.theme();
    let _s = PluginThemeId::StudioCream.theme();
    let _b = PluginThemeId::Brutalist.theme();

    // Themes should differ in their core accent — otherwise users can't
    // tell them apart.
    let g = PluginThemeId::Graphite.theme();
    let s = PluginThemeId::StudioCream.theme();
    let b = PluginThemeId::Brutalist.theme();
    assert!(
        g.accent_arc != s.accent_arc || g.accent != s.accent,
        "Graphite and StudioCream must have different accents"
    );
    assert!(
        g.accent_arc != b.accent_arc || g.accent != b.accent,
        "Graphite and Brutalist must have different accents"
    );
}

#[test]
fn editorial_chassis_caption_inks_meet_wcag_text_contrast() {
    use crate::theme::accessible::{WCAG_AA_TEXT_CONTRAST, contrast_ratio};

    for theme in [
        PluginThemeId::Graphite.theme(),
        PluginThemeId::StudioCream.theme(),
    ] {
        assert!(
            contrast_ratio(theme.ink_low, theme.panel_bg) >= WCAG_AA_TEXT_CONTRAST,
            "ink_low must remain readable on the chassis panel"
        );
        assert!(
            contrast_ratio(theme.ink_faint, theme.panel_bg) >= WCAG_AA_TEXT_CONTRAST,
            "ink_faint must remain readable on the chassis panel"
        );
    }
}

#[test]
fn apply_to_sets_accessible_text_and_icon_on_accent_for_all_presets() {
    use crate::theme::ThemeId;
    use crate::theme::accessible::{WCAG_AA_TEXT_CONTRAST, contrast_ratio};

    let base = crate::theme::Theme::from_id(ThemeId::Dark);
    for id in PluginThemeId::all() {
        let merged = id.theme().apply_to(&base);
        let text_ratio = contrast_ratio(merged.text_on_accent, merged.accent);
        let icon_ratio = contrast_ratio(merged.icon_on_accent, merged.accent);
        assert!(
            text_ratio >= WCAG_AA_TEXT_CONTRAST,
            "{id:?} text_on_accent contrast {text_ratio:.2}:1 must be >= {WCAG_AA_TEXT_CONTRAST}"
        );
        assert!(
            icon_ratio >= WCAG_AA_TEXT_CONTRAST,
            "{id:?} icon_on_accent contrast {icon_ratio:.2}:1 must be >= {WCAG_AA_TEXT_CONTRAST}"
        );
    }
}

#[test]
fn resolve_uses_override_when_present() {
    let mut overrides = HashMap::new();
    overrides.insert(1, PluginThemeId::Brutalist);
    let theme = resolve_plugin_theme(1, PluginThemeId::Graphite, &overrides);
    // Brutalist's accent should match the brutalist preset.
    assert_eq!(
        theme.accent_arc,
        PluginThemeId::Brutalist.theme().accent_arc
    );
}

#[test]
fn resolve_uses_rack_default_when_no_override() {
    let overrides = HashMap::new();
    let theme = resolve_plugin_theme(7, PluginThemeId::Graphite, &overrides);
    assert_eq!(theme.accent_arc, PluginThemeId::Graphite.theme().accent_arc);
}
