//! Phase 2 TDD (Red -> Green): Fixed MS Office Windows shortcut parity table
//! across Shared, Word (`FluentWord`), Excel (`FluentExcel`), and PowerPoint (`FluentPowerPoint`).

use ibis_office_fluent::contract::AppKind;
use ibis_office_fluent::keymap::{load_embedded_profile, lookup_binding};

fn assert_binding(kind: AppKind, keystroke: &str, expected_commands: &[&str]) {
    let profile = load_embedded_profile(kind)
        .unwrap_or_else(|e| panic!("failed to load profile for {kind:?}: {e}"));
    let binding = lookup_binding(&profile, keystroke, None).unwrap_or_else(|| {
        panic!(
            "missing MS Office parity binding `{keystroke}` in {:?} ({})",
            kind, profile.context
        )
    });
    assert!(
        expected_commands.contains(&binding.command_id.as_str()),
        "{kind:?} `{keystroke}` mapped to `{}`, expected one of {:?}",
        binding.command_id,
        expected_commands
    );
}

#[test]
fn shared_msoffice_shortcuts_present_in_all_three_profiles() {
    for kind in [AppKind::Word, AppKind::Excel, AppKind::PowerPoint] {
        assert_binding(kind, "F12", &["file.save-as", "SaveAs"]);
        assert_binding(kind, "Ctrl+F1", &["view.menus", "ToggleRibbon"]);
        assert_binding(kind, "Alt+Q", &["help.search", "TellMeSearch"]);
    }
}

#[test]
fn word_msoffice_parity_table() {
    let cases: &[(&str, &[&str])] = &[
        ("Ctrl+D", &["docx.font.custom"]),
        ("Ctrl+H", &["edit.find-replace"]),
        ("Ctrl+G", &["edit.go-to", "OpenGoTo"]),
        ("F5", &["edit.go-to", "OpenGoTo"]),
        // Locked user decision: Word 365 Paste Plain Text
        ("Ctrl+Shift+V", &["edit.paste-plain", "PastePlain"]),
        ("Ctrl+Alt+V", &["edit.paste-format", "PasteFormat"]),
        ("Ctrl+Alt+1", &["docx.heading-1", "ApplyHeading1"]),
        ("Ctrl+Alt+2", &["docx.heading-2", "ApplyHeading2"]),
        ("Ctrl+Alt+3", &["docx.heading-3", "ApplyHeading3"]),
        ("Ctrl+Shift+N", &["docx.normal-style", "ApplyNormalStyle"]),
        ("Ctrl+M", &["indent-more"]),
        ("Shift+F3", &["docx.case.toggle", "ConvertCaseToggle"]),
    ];

    for (key, expected) in cases {
        assert_binding(AppKind::Word, key, expected);
    }
}

#[test]
fn excel_msoffice_parity_table() {
    let cases: &[(&str, &[&str])] = &[
        ("Ctrl+H", &["edit.find-replace"]),
        ("Ctrl+D", &["xlsx.fill-down", "FillDown"]),
        ("Ctrl+R", &["xlsx.fill-right", "FillRight"]),
        // Must NOT be shadowed by ViewZoomActual
        ("Ctrl+0", &["xlsx.hide-columns", "HideColumns"]),
        ("Ctrl+Shift+1", &["xlsx.number-format.number"]),
        ("Ctrl+Shift+2", &["xlsx.number-format.time"]),
        ("Ctrl+Shift+3", &["xlsx.number-format.date"]),
        ("Ctrl+Shift+4", &["xlsx.number-format.currency"]),
        ("Ctrl+Shift+5", &["xlsx.number-format.percent"]),
        ("Ctrl+Shift+6", &["xlsx.number-format.scientific"]),
        ("F2", &["xlsx.edit-cell", "EditCell"]),
        ("F4", &["xlsx.cycle-reference", "CycleReference"]),
        ("F9", &["xlsx.calculate-now", "CalculateNow"]),
        ("Alt+=", &["xlsx.autosum"]),
    ];

    for (key, expected) in cases {
        assert_binding(AppKind::Excel, key, expected);
    }
}

#[test]
fn powerpoint_msoffice_parity_table() {
    let cases: &[(&str, &[&str])] = &[
        ("Ctrl+M", &["pptx.new-slide", "AddSlide"]),
        ("Ctrl+D", &["edit.duplicate", "DuplicatePresentationSelection"]),
        ("Ctrl+G", &["pptx.group", "GroupShapes"]),
        ("Ctrl+Shift+G", &["pptx.ungroup", "UngroupShapes"]),
        ("F5", &["pptx.slideshow.beginning", "StartSlideshowFromBeginning"]),
        ("Shift+F5", &["pptx.slideshow.current", "StartSlideshow"]),
        ("Shift+F3", &["pptx.case.toggle"]),
    ];

    for (key, expected) in cases {
        assert_binding(AppKind::PowerPoint, key, expected);
    }
}
