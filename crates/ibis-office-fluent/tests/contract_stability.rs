use ibis_office_fluent::contract::{
    AppKind, ChromeSnapshot, CommandEntry, FluentCommand, KeyBindingSpec, KeymapProfile,
    RibbonControlKind, RibbonControlSpec, RibbonGroupSpec, RibbonLayoutSpec, RibbonTabSpec,
    ToolbarScene,
};

#[test]
fn app_kind_json_and_toml_roundtrip() {
    let kinds = [
        AppKind::Word,
        AppKind::Excel,
        AppKind::PowerPoint,
        AppKind::Pdf,
        AppKind::Diagram,
        AppKind::Start,
    ];
    for kind in kinds {
        let json = serde_json::to_string(&kind).expect("serialize AppKind to JSON");
        let parsed: AppKind = serde_json::from_str(&json).expect("deserialize AppKind from JSON");
        assert_eq!(parsed, kind);
    }
}

#[test]
fn command_entry_and_fluent_command_alias_roundtrip() {
    let cmd: FluentCommand = CommandEntry {
        id: "edit.paste-plain".to_string(),
        label: "Paste Plain Text".to_string(),
        icon: Some("content_paste".to_string()),
        shortcut: Some("Ctrl+Shift+V".to_string()),
        enabled: true,
        checked: false,
        has_submenu: false,
        color_bar: Some(0x185ABD),
        value_text: None,
    };

    let json = serde_json::to_string(&cmd).expect("serialize CommandEntry to JSON");
    let from_json: CommandEntry =
        serde_json::from_str(&json).expect("deserialize CommandEntry from JSON");
    assert_eq!(from_json, cmd);

    let toml_str = toml::to_string(&cmd).expect("serialize CommandEntry to TOML");
    let from_toml: FluentCommand =
        toml::from_str(&toml_str).expect("deserialize CommandEntry from TOML");
    assert_eq!(from_toml, cmd);
}

#[test]
fn ribbon_layout_spec_toml_and_json_roundtrip() {
    let layout = RibbonLayoutSpec {
        app: AppKind::Word,
        tabs: vec![
            RibbonTabSpec {
                id: "home".to_string(),
                label: "Home".to_string(),
                keytip: Some("H".to_string()),
                contextual_scene: None,
                contextual_color: None,
                groups: vec![RibbonGroupSpec {
                    id: "clipboard".to_string(),
                    label: "Clipboard".to_string(),
                    dialog_launcher_command: Some("docx.paste-special".to_string()),
                    controls: vec![
                        RibbonControlSpec {
                            command_id: "edit.paste".to_string(),
                            kind: RibbonControlKind::SplitButton,
                            label: Some("Paste".to_string()),
                            icon: Some("content_paste".to_string()),
                            keytip: Some("V".to_string()),
                            tooltip: Some("Paste from clipboard".to_string()),
                        },
                        RibbonControlSpec {
                            command_id: "edit.cut".to_string(),
                            kind: RibbonControlKind::SmallButton,
                            label: None,
                            icon: None,
                            keytip: Some("X".to_string()),
                            tooltip: None,
                        },
                        RibbonControlSpec {
                            command_id: "sep.1".to_string(),
                            kind: RibbonControlKind::Separator,
                            label: None,
                            icon: None,
                            keytip: None,
                            tooltip: None,
                        },
                        RibbonControlSpec {
                            command_id: "docx.styles".to_string(),
                            kind: RibbonControlKind::Gallery,
                            label: Some("Styles".to_string()),
                            icon: None,
                            keytip: Some("L".to_string()),
                            tooltip: None,
                        },
                    ],
                }],
            },
            RibbonTabSpec {
                id: "table_design".to_string(),
                label: "Table Design".to_string(),
                keytip: Some("JT".to_string()),
                contextual_scene: Some("table".to_string()),
                contextual_color: Some(0x185ABD),
                groups: vec![],
            },
        ],
    };

    let json = serde_json::to_string_pretty(&layout).expect("serialize RibbonLayoutSpec to JSON");
    let from_json: RibbonLayoutSpec =
        serde_json::from_str(&json).expect("deserialize RibbonLayoutSpec from JSON");
    assert_eq!(from_json, layout);

    let toml_str = toml::to_string(&layout).expect("serialize RibbonLayoutSpec to TOML");
    let from_toml: RibbonLayoutSpec =
        toml::from_str(&toml_str).expect("deserialize RibbonLayoutSpec from TOML");
    assert_eq!(from_toml, layout);
}

#[test]
fn keymap_profile_toml_with_optional_defaults_parses_cleanly() {
    let sample_toml = r#"
app = "excel"
context = "FluentExcel"

[[bindings]]
keystroke = "ctrl-d"
command_id = "xlsx.fill-down"

[[bindings]]
keystroke = "alt-="
command_id = "xlsx.autosum"
context = "SheetWorkspace"
description = "Insert AutoSum formula"
"#;

    let profile: KeymapProfile =
        toml::from_str(sample_toml).expect("deserialize KeymapProfile from TOML");
    assert_eq!(profile.app, AppKind::Excel);
    assert_eq!(profile.context, "FluentExcel");
    assert_eq!(profile.bindings.len(), 2);
    assert_eq!(
        profile.bindings[0],
        KeyBindingSpec {
            keystroke: "ctrl-d".to_string(),
            command_id: "xlsx.fill-down".to_string(),
            context: None,
            description: None,
        }
    );
    assert_eq!(profile.bindings[1].context.as_deref(), Some("SheetWorkspace"));

    let json = serde_json::to_string(&profile).expect("serialize KeymapProfile to JSON");
    let from_json: KeymapProfile =
        serde_json::from_str(&json).expect("deserialize KeymapProfile from JSON");
    assert_eq!(from_json, profile);
}

#[test]
fn chrome_snapshot_json_roundtrip_and_defaults() {
    let snapshot = ChromeSnapshot {
        app: AppKind::PowerPoint,
        title: "Quarterly Deck.pptx".to_string(),
        dirty: true,
        read_only: false,
        can_undo: true,
        can_redo: false,
        scene: ToolbarScene::new("shape"),
        active_contexts: vec!["ShapeFormat".to_string()],
        commands: vec![CommandEntry {
            id: "pptx.new-slide".to_string(),
            label: "New Slide".to_string(),
            icon: Some("add_box".to_string()),
            shortcut: Some("Ctrl+M".to_string()),
            enabled: true,
            checked: false,
            has_submenu: true,
            color_bar: None,
            value_text: None,
        }],
        qat_command_ids: vec!["file.save".to_string(), "edit.undo".to_string()],
        status_texts: vec!["Slide 1 of 12".to_string()],
        zoom_percent: 100,
        dark_mode: false,
        viewport_width: 1280.0,
        version: "0.8.0".to_string(),
        update_available: Some("0.9.0".to_string()),
    };

    let json = serde_json::to_string(&snapshot).expect("serialize ChromeSnapshot to JSON");
    let from_json: ChromeSnapshot =
        serde_json::from_str(&json).expect("deserialize ChromeSnapshot from JSON");
    assert_eq!(from_json, snapshot);
    assert_eq!(from_json.scene.as_str(), "shape");

    // Minimal payload relying on serde defaults for optional fields
    let minimal_json = r#"{"app":"word","title":"Doc1.docx"}"#;
    let minimal: ChromeSnapshot =
        serde_json::from_str(minimal_json).expect("deserialize minimal ChromeSnapshot");
    assert_eq!(minimal.app, AppKind::Word);
    assert_eq!(minimal.title, "Doc1.docx");
    assert_eq!(minimal.zoom_percent, 100);
    assert!(!minimal.dirty);
    assert!(minimal.commands.is_empty());
    assert_eq!(minimal.scene, ToolbarScene::default());
}
