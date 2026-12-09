//! Phase 2 TDD (Red -> Green): Keymap conflict detection, per-app context isolation,
//! and user-settings override merging across Word, Excel, and PowerPoint profiles.

use ibis_office_fluent::contract::AppKind;
use ibis_office_fluent::keymap::{
    detect_conflicts, load_embedded_profile, load_profile, load_profile_with_override,
    lookup_binding,
};

#[test]
fn all_three_profiles_load_with_zero_conflicts() {
    let cases = [
        (AppKind::Word, "FluentWord"),
        (AppKind::Excel, "FluentExcel"),
        (AppKind::PowerPoint, "FluentPowerPoint"),
    ];

    for (kind, expected_context) in cases {
        let profile = load_embedded_profile(kind)
            .unwrap_or_else(|e| panic!("failed to load embedded profile for {kind:?}: {e}"));
        assert_eq!(profile.app, kind);
        assert_eq!(
            profile.context, expected_context,
            "profile for {kind:?} must use its dedicated context"
        );
        assert!(
            !profile.bindings.is_empty(),
            "profile for {kind:?} must define keybindings"
        );

        let conflicts = detect_conflicts(&profile);
        assert!(
            conflicts.is_empty(),
            "profile {expected_context} has duplicate/conflicting keystroke bindings: {conflicts:#?}"
        );
    }
}

#[test]
fn load_profile_works_for_all_apps_and_rejects_non_app_kinds() {
    for kind in [AppKind::Word, AppKind::Excel, AppKind::PowerPoint] {
        let profile = load_profile(kind)
            .unwrap_or_else(|e| panic!("load_profile({kind:?}) failed: {e}"));
        assert_eq!(profile.app, kind);
        assert!(detect_conflicts(&profile).is_empty());
    }

    assert!(load_embedded_profile(AppKind::Start).is_err());
    assert!(load_embedded_profile(AppKind::Pdf).is_err());
    assert!(load_embedded_profile(AppKind::Diagram).is_err());
}

#[test]
fn no_app_specific_conflicting_key_is_placed_in_global_or_base_editor_context() {
    let conflicting_keys = [
        "ctrl+d",
        "ctrl+h",
        "ctrl+g",
        "ctrl+m",
        "ctrl+0",
        "ctrl+shift+n",
        "ctrl+alt+1",
        "ctrl+alt+2",
        "ctrl+alt+3",
        "f5",
        "shift+f5",
        "shift+f3",
    ];

    for kind in [AppKind::Word, AppKind::Excel, AppKind::PowerPoint] {
        let profile = load_embedded_profile(kind).expect("embedded profile loads");
        assert_ne!(profile.context, "BaseEditor");
        assert_ne!(profile.context, "None");
        assert!(!profile.context.is_empty());

        for binding in &profile.bindings {
            if let Some(sub) = binding.context.as_deref() {
                assert_ne!(
                    sub, "BaseEditor",
                    "binding {:?} in {:?} must not target BaseEditor",
                    binding, kind
                );
                assert_ne!(
                    sub, "None",
                    "binding {:?} in {:?} must not target None",
                    binding, kind
                );
            }
        }

        // Verify none of the conflicting keys leak into a global context string.
        for key in conflicting_keys {
            if let Some(b) = lookup_binding(&profile, key, None) {
                assert_ne!(b.context.as_deref(), Some("BaseEditor"));
                assert_ne!(b.context.as_deref(), Some("None"));
            }
        }
    }
}

#[test]
fn detect_conflicts_catches_normalized_duplicate_bindings() {
    let mut profile = load_embedded_profile(AppKind::Word).expect("word profile");
    profile.bindings.push(ibis_office_fluent::contract::KeyBindingSpec {
        keystroke: "SHIFT+CTRL+V".to_string(),
        command_id: "edit.paste-duplicate-test".to_string(),
        context: None,
        description: Some("intentional conflict for test".to_string()),
    });

    let conflicts = detect_conflicts(&profile);
    assert!(
        !conflicts.is_empty(),
        "detect_conflicts must catch case/modifier-order duplicate Ctrl+Shift+V"
    );
    assert_eq!(conflicts[0].normalized_keystroke, "ctrl+shift+v");
}

#[test]
fn user_settings_override_merges_and_overrides_cleanly() {
    let override_toml = r#"
app = "word"
context = "FluentWord"

[[bindings]]
keystroke = "Ctrl+D"
command_id = "user.custom.font-dialog"
description = "User override for Font dialog"

[[bindings]]
keystroke = "Ctrl+Alt+Shift+Z"
command_id = "user.custom.macro"
description = "User added custom binding"
"#;

    let merged = load_profile_with_override(AppKind::Word, override_toml)
        .expect("override TOML should merge cleanly");

    assert!(
        detect_conflicts(&merged).is_empty(),
        "merged profile must have zero conflicts"
    );

    let font = lookup_binding(&merged, "Ctrl+D", None).expect("Ctrl+D binding");
    assert_eq!(font.command_id, "user.custom.font-dialog");

    let custom = lookup_binding(&merged, "Ctrl+Alt+Shift+Z", None).expect("custom binding");
    assert_eq!(custom.command_id, "user.custom.macro");

    // Non-overridden defaults must remain intact.
    let paste_plain = lookup_binding(&merged, "Ctrl+Shift+V", None).expect("Ctrl+Shift+V");
    assert_eq!(paste_plain.command_id, "edit.paste-plain");
}
