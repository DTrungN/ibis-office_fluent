//! Phase 3 TDD integration tests for Fluent 2 theme tokens, WCAG 2.1 AA contrast,
//! per-app Microsoft 365 Windows 11 accents, and upstream shell RGB mapping.

use ibis_office_fluent::contract::AppKind;
use ibis_office_fluent::theme::{
    contrast_ratio, load_tokens, load_tokens_with_override, map_shell_rgb, relative_luminance,
    FluentPalette,
};

#[test]
fn tokens_json_loads_and_matches_m365_windows11_accents() {
    let tokens = load_tokens();

    // Word: Light #185ABD, Dark #479EF5
    assert_eq!(tokens.accents.word.light.accent, 0x185ABD);
    assert_eq!(tokens.accents.word.dark.accent, 0x479EF5);

    // Excel: Light #107C41, Dark #54B054
    assert_eq!(tokens.accents.excel.light.accent, 0x107C41);
    assert_eq!(tokens.accents.excel.dark.accent, 0x54B054);

    // PowerPoint: Light #C43E1C, Dark #F06449
    assert_eq!(tokens.accents.powerpoint.light.accent, 0xC43E1C);
    assert_eq!(tokens.accents.powerpoint.dark.accent, 0xF06449);

    // FluentPalette::for_app resolves the exact per-app accents
    assert_eq!(FluentPalette::for_app(AppKind::Word, false).accent, 0x185ABD);
    assert_eq!(FluentPalette::for_app(AppKind::Word, true).accent, 0x479EF5);
    assert_eq!(FluentPalette::for_app(AppKind::Excel, false).accent, 0x107C41);
    assert_eq!(FluentPalette::for_app(AppKind::Excel, true).accent, 0x54B054);
    assert_eq!(FluentPalette::for_app(AppKind::PowerPoint, false).accent, 0xC43E1C);
    assert_eq!(FluentPalette::for_app(AppKind::PowerPoint, true).accent, 0xF06449);
}

#[test]
fn fluent2_surfaces_radii_and_typography_match_spec() {
    let tokens = load_tokens();

    // Light surfaces
    assert_eq!(tokens.surfaces.light.canvas, 0xF3F3F3);
    assert_eq!(tokens.surfaces.light.card, 0xFFFFFF);

    // Dark surfaces (ribbon backdrop #1F1F1F, shell canvas #202020, card #2B2B2B)
    assert_eq!(tokens.surfaces.dark.canvas, 0x1F1F1F);
    assert_eq!(tokens.surfaces.dark.shell_canvas, 0x202020);
    assert_eq!(tokens.surfaces.dark.card, 0x2B2B2B);

    // Corner radii: control 4.0px, card 8.0px
    assert!((tokens.radii.control - 4.0).abs() < f32::EPSILON);
    assert!((tokens.radii.card - 8.0).abs() < f32::EPSILON);

    // Typography: Segoe UI Variable (fallback Segoe UI), Tab 13px, Ribbon button 12px, Group label 11px, Status bar 12px
    assert_eq!(tokens.typography.font_family, "Segoe UI Variable");
    assert_eq!(tokens.typography.fallback_font_family, "Segoe UI");
    assert!((tokens.typography.tab_size - 13.0).abs() < f32::EPSILON);
    assert!((tokens.typography.ribbon_button_size - 12.0).abs() < f32::EPSILON);
    assert!((tokens.typography.group_label_size - 11.0).abs() < f32::EPSILON);
    assert!((tokens.typography.status_bar_size - 12.0).abs() < f32::EPSILON);
}

#[test]
fn wcag21_luminance_and_contrast_formula_exactness() {
    assert!((relative_luminance(0x000000) - 0.0).abs() < 1e-6);
    assert!((relative_luminance(0xFFFFFF) - 1.0).abs() < 1e-6);
    assert!((contrast_ratio(0x000000, 0xFFFFFF) - 21.0).abs() < 1e-4);
    assert!((contrast_ratio(0xFFFFFF, 0x000000) - 21.0).abs() < 1e-4);
    assert!((contrast_ratio(0x777777, 0x777777) - 1.0).abs() < 1e-6);
}

#[test]
fn wcag_aa_contrast_passes_for_all_surfaces_and_app_accents() {
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        for kind in [AppKind::Word, AppKind::Excel, AppKind::PowerPoint] {
            let p = FluentPalette::for_app(kind, dark);

            // Primary text on canvas & card >= 4.5:1
            let text_on_canvas = contrast_ratio(p.text_primary, p.canvas);
            assert!(
                text_on_canvas >= 4.5,
                "{kind:?} {mode} primary text on canvas contrast {text_on_canvas:.2} < 4.5"
            );

            let text_on_card = contrast_ratio(p.text_primary, p.card);
            assert!(
                text_on_card >= 4.5,
                "{kind:?} {mode} primary text on card contrast {text_on_card:.2} < 4.5"
            );

            // Secondary text on card >= 4.5:1
            let secondary_on_card = contrast_ratio(p.text_secondary, p.card);
            assert!(
                secondary_on_card >= 4.5,
                "{kind:?} {mode} secondary text on card contrast {secondary_on_card:.2} < 4.5"
            );

            // Accent foreground text on accent background >= 4.5:1
            let accent_fg_on_bg = contrast_ratio(p.accent_foreground, p.accent);
            assert!(
                accent_fg_on_bg >= 4.5,
                "{kind:?} {mode} accent foreground (#{:06X}) on accent (#{:06X}) contrast {accent_fg_on_bg:.2} < 4.5",
                p.accent_foreground,
                p.accent
            );
        }
    }
}

#[test]
fn map_shell_rgb_remaps_key_upstream_chrome_constants() {
    // Key upstream chrome constants from crates/ibis-office-shell/src/chrome.rs
    let upstream_constants = [
        0xf8fafd, // APP_BG
        0xedf2f7, // TOOLBAR_BG
        0xffffff, // surface / card
        0xdadce0, // BORDER
        0x2d599f, // PRIMARY_BUTTON_BG
        0xe8f0fe, // SELECTED_ROW_BG
    ];

    for dark in [false, true] {
        for kind in [AppKind::Word, AppKind::Excel, AppKind::PowerPoint] {
            let palette = FluentPalette::for_app(kind, dark);
            for hex in upstream_constants {
                assert!(
                    map_shell_rgb(hex, kind, dark).is_some(),
                    "expected upstream chrome color 0x{hex:06X} to map for {kind:?} dark={dark}"
                );
            }

            // Specific semantic mappings
            assert_eq!(map_shell_rgb(0xf8fafd, kind, dark), Some(palette.canvas));
            assert_eq!(map_shell_rgb(0xffffff, kind, dark), Some(palette.card));
            assert_eq!(map_shell_rgb(0xdadce0, kind, dark), Some(palette.border));
            assert_eq!(map_shell_rgb(0x2d599f, kind, dark), Some(palette.accent));
            assert_eq!(map_shell_rgb(0xe8f0fe, kind, dark), Some(palette.selection_bg));
        }
    }

    // Unmapped arbitrary document/custom color returns None (clean fallback)
    assert_eq!(map_shell_rgb(0x123456, AppKind::Word, false), None);
}

#[test]
fn tokens_override_parses_custom_json() {
    let raw = include_str!("../config/tokens.json");
    let modified = raw.replace("\"#185ABD\"", "\"#1144AA\"");
    let overridden = load_tokens_with_override(&modified).expect("override JSON should parse");
    assert_eq!(overridden.accents.word.light.accent, 0x1144AA);
}
