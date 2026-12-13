use std::collections::HashSet;

use ibis_office_fluent::contract::{
    AppKind, ChromeSnapshot, CommandEntry, RibbonControlKind, ToolbarScene,
};
use ibis_office_fluent::ribbon::layout::{
    load_ribbon, tell_me_search, unmapped_commands, visible_tabs,
};

fn known_shared_commands() -> HashSet<&'static str> {
    [
        "file.new.document",
        "file.new.workbook",
        "file.new.presentation",
        "file.open",
        "file.save",
        "file.save-as",
        "file.copy",
        "file.export.pdf",
        "file.print",
        "file.info",
        "file.protect",
        "file.page-setup",
        "file.close",
        "file.quit",
        "edit.undo",
        "edit.redo",
        "edit.cut",
        "edit.copy",
        "edit.paste",
        "edit.paste-plain",
        "edit.paste-match",
        "edit.copy-format",
        "edit.paste-format",
        "edit.select-all",
        "edit.delete",
        "edit.duplicate",
        "edit.find-replace",
        "edit.go-to",
        "insert.table",
        "insert.image",
        "insert.shape",
        "insert.chart",
        "insert.smartart",
        "insert.text-box",
        "insert.equation",
        "insert.symbol",
        "insert.link",
        "insert.comment",
        "format.clear",
        "format.options",
        "view.sidebar",
        "view.menus",
        "view.zoom-in",
        "view.zoom-out",
        "view.zoom-100",
        "view.zoom-fit",
        "view.zoom-dialog",
        "view.fullscreen",
        "tools.settings",
        "help.search",
        "help.about",
        // Common toolbar button IDs bridged in shell
        "bold",
        "italic",
        "underline",
        "strikethrough",
        "text-color",
        "highlight",
        "fill",
        "borders",
        "align-left",
        "align-center",
        "align-right",
        "align-justify",
        "line-spacing",
        "bullets",
        "numbered",
        "indent-less",
        "indent-more",
        "clear-format",
        "format-options",
        "font",
        "font-size",
        "font-size-increase",
        "font-size-decrease",
    ]
    .into_iter()
    .collect()
}

fn known_word_commands() -> HashSet<&'static str> {
    let mut set = known_shared_commands();
    set.extend([
        "docx.font.custom",
        "docx.paste-special",
        "docx.bullet.toggle",
        "docx.list.toggle",
        "docx.formatting-marks",
        "docx.page-break",
        "docx.column-break",
        "docx.blank-page",
        "docx.cover",
        "docx.header-footer",
        "docx.page-number",
        "docx.bookmark",
        "docx.cross-reference",
        "docx.table-of-contents",
        "docx.print-layout",
        "docx.view.web-layout",
        "docx.view.outline",
        "docx.view.draft",
        "docx.view.read-mode",
        "docx.ruler",
        "docx.gridlines",
        "docx.navigation-pane",
        "docx.styles.gallery",
        "docx.case.toggle",
        "formatting-marks",
        "crop",
        "reset-image",
        "replace-image",
        "docx.chrome.subscript",
        "docx.chrome.superscript",
        "docx.drop-cap",
        "docx.field.date",
        "docx.fields.insert",
        "docx.fields.update",
        "docx.watermark",
        "docx.columns",
        "docx.line-numbers",
        "docx.selection-pane",
        "docx.footnote",
        "docx.endnote",
        "docx.caption.insert",
        "docx.index.mark",
        "docx.index",
        "docx.mail-merge",
        "docx.compare",
        "docx.page-movement.vertical",
        "docx.page-movement.side-to-side",
        "docx.new-window",
        "docx.arrange-all",
        "docx.split",
        "docx.sync-scrolling",
    ]);
    set
}

fn known_excel_commands() -> HashSet<&'static str> {
    let mut set = known_shared_commands();
    set.extend([
        "xlsx.paste-values",
        "xlsx.paste-special-dialog",
        "xlsx.autosum",
        "xlsx.autosum.average",
        "xlsx.autosum.count",
        "xlsx.autosum.max",
        "xlsx.autosum.min",
        "xlsx.format-cells",
        "xlsx.format-as-table",
        "xlsx.cell-styles.gallery",
        "xlsx.conditional-formatting",
        "xlsx.insert-table",
        "xlsx.sort",
        "xlsx.filter",
        "xlsx.validation",
        "xlsx.freeze-panes",
        "xlsx.freeze-top-row",
        "xlsx.freeze-first-column",
        "xlsx.unfreeze-panes",
        "xlsx.normal-view",
        "xlsx.page-layout",
        "xlsx.page-break-preview",
        "xlsx.gridlines",
        "xlsx.headings",
        "xlsx.formula-bar",
        "xlsx.show-formulas",
        "xlsx.named-ranges",
        "xlsx.protect",
        "xlsx.insert-row-above",
        "xlsx.insert-column-left",
        "xlsx.delete-row",
        "xlsx.delete-column",
        "currency",
        "percent",
        "comma",
        "decimal-less",
        "decimal-more",
        "number-format",
        "merge",
        "wrap",
        "functions",
        "crop",
        "reset-image",
        "replace-image",
        "xlsx.pivot-insert",
        "xlsx.sparkline-line",
        "xlsx.sparkline-column",
        "xlsx.sparkline-winloss",
        "xlsx.slicer-settings",
        "xlsx.pivot-insert-timeline",
        "xlsx.header-footer",
        "xlsx.margins",
        "xlsx.orientation-portrait",
        "xlsx.orientation-landscape",
        "xlsx.paper-size",
        "xlsx.print-area-menu",
        "xlsx.page-break",
        "xlsx.print-titles",
        "xlsx.define-name",
        "xlsx.trace-precedents",
        "xlsx.trace-dependents",
        "xlsx.evaluate-formula",
        "xlsx.calculate-now",
        "xlsx.calculate-sheet",
        "xlsx.import-text",
        "xlsx.query-from-table",
        "xlsx.advanced-filter",
        "xlsx.text-to-columns",
        "xlsx.flash-fill",
        "xlsx.remove-duplicates",
        "xlsx.consolidate",
        "xlsx.goal-seek",
        "xlsx.scenario-manager",
        "xlsx.forecast-sheet",
        "xlsx.group",
        "xlsx.ungroup",
        "xlsx.subtotal",
        "xlsx.spelling",
        "xlsx.thesaurus",
        "xlsx.custom-views",
        "xlsx.split",
        "xlsx.arrange-all",
        "xlsx.3d-model",
        "xlsx.screenshot",
        "xlsx.theme",
        "xlsx.theme-colors",
        "xlsx.theme-fonts",
        "xlsx.theme-effects",
        "xlsx.scale-to-fit",
        "xlsx.selection-pane",
        "xlsx.financial-functions",
        "xlsx.logical-functions",
        "xlsx.text-functions",
        "xlsx.datetime-functions",
        "xlsx.lookup-functions",
        "xlsx.math-functions",
        "xlsx.use-in-formula",
        "xlsx.create-from-selection",
        "xlsx.remove-arrows",
        "xlsx.watch-window",
        "xlsx.calculate-options",
        "xlsx.filter-clear",
        "xlsx.data-table",
        "xlsx.ruler",
        "xlsx.new-window",
        "xlsx.hide-window",
        "xlsx.unhide-window",
        "view.side-by-side",
        "xlsx.sync-scrolling",
        "xlsx.reset-window-position",
        "valign-top",
        "valign-center",
        "valign-bottom",
    ]);
    set
}

fn known_pptx_commands() -> HashSet<&'static str> {
    let mut set = known_shared_commands();
    set.extend([
        "pptx.new-slide",
        "pptx.new-slide-layout",
        "pptx.slide-layouts.gallery",
        "pptx.duplicate-slide",
        "pptx.group",
        "pptx.ungroup",
        "pptx.case.sentence",
        "pptx.case.lower",
        "pptx.case.upper",
        "pptx.case.title",
        "pptx.case.toggle",
        "pptx.background",
        "pptx.align",
        "pptx.animation.painter",
        "pptx.animation.copy",
        "pptx.animation.paste",
        "pptx.transitions",
        "pptx.slideshow.from-start",
        "pptx.slideshow.from-current",
        "pptx.view.normal",
        "pptx.view.slide-sorter",
        "pptx.view.notes",
        "tool-select",
        "tool-text",
        "insert-image",
        "insert-shape",
        "insert-line",
        "crop",
        "reset-image",
        "replace-image",
        "picture-color",
        "remove-background",
        "picture-correction",
        "picture-artistic",
        "pptx.3d-model",
        "pptx.action-buttons",
        "pptx.header-footer",
        "pptx.animation.preview",
        "pptx.animation.add",
        "pptx.animation.pane",
        "pptx.compare.title",
        "pptx.master-view",
        "pptx.gridlines",
        "pptx.guides",
        "pptx.notes",
    ]);
    set
}

fn assert_layout_valid(app: AppKind, known: &HashSet<&str>) {
    let layout = load_ribbon(app);
    assert_eq!(layout.app, app);
    assert!(!layout.tabs.is_empty(), "{app:?} ribbon must have tabs");

    let mut has_gallery = false;
    let mut has_dialog_launcher = false;

    for tab in &layout.tabs {
        assert!(!tab.id.trim().is_empty(), "{app:?} tab has empty id");
        assert!(!tab.label.trim().is_empty(), "{app:?} tab has empty label");
        assert!(
            !tab.groups.is_empty(),
            "{app:?} tab '{}' must have at least one group",
            tab.id
        );

        for group in &tab.groups {
            assert!(!group.id.trim().is_empty(), "group id cannot be empty");
            assert!(!group.label.trim().is_empty(), "group label cannot be empty");

            if let Some(launcher) = &group.dialog_launcher_command {
                has_dialog_launcher = true;
                assert!(
                    known.contains(launcher.as_str()),
                    "{app:?} group '{}' dialog_launcher_command '{}' is not in verified registry",
                    group.id,
                    launcher
                );
            }

            assert!(
                !group.controls.is_empty(),
                "{app:?} group '{}' must have controls",
                group.id
            );
            for ctrl in &group.controls {
                if ctrl.kind == RibbonControlKind::Separator {
                    continue;
                }
                if ctrl.kind == RibbonControlKind::Gallery {
                    has_gallery = true;
                }
                assert!(
                    !ctrl.command_id.trim().is_empty(),
                    "{app:?} control in group '{}' has empty command_id",
                    group.id
                );
                assert!(
                    known.contains(ctrl.command_id.as_str()),
                    "{app:?} control command_id '{}' in tab '{}' / group '{}' is not in verified registry",
                    ctrl.command_id,
                    tab.id,
                    group.id
                );
            }
        }
    }

    assert!(
        has_gallery,
        "{app:?} ribbon must include a Live Preview Gallery control"
    );
    assert!(
        has_dialog_launcher,
        "{app:?} ribbon must include at least one group Dialog Launcher"
    );
}

#[test]
fn word_ribbon_maps_only_verified_commands_with_gallery_and_launcher() {
    assert_layout_valid(AppKind::Word, &known_word_commands());
}

#[test]
fn excel_ribbon_maps_only_verified_commands_with_gallery_and_launcher() {
    assert_layout_valid(AppKind::Excel, &known_excel_commands());
}

#[test]
fn pptx_ribbon_maps_only_verified_commands_with_gallery_and_launcher() {
    assert_layout_valid(AppKind::PowerPoint, &known_pptx_commands());
}

#[test]
fn contextual_tabs_appear_only_for_matching_scene_or_context() {
    let word = load_ribbon(AppKind::Word);
    let default_tabs = visible_tabs(&word, &ToolbarScene::new(ToolbarScene::NONE), &[]);
    assert!(
        !default_tabs
            .iter()
            .any(|t| t.label == "Table Design" || t.label == "Picture Format"),
        "contextual tabs must stay hidden when scene is 'none'"
    );

    let table_tabs = visible_tabs(&word, &ToolbarScene::new(ToolbarScene::TABLE), &[]);
    assert!(
        table_tabs.iter().any(|t| t.label == "Table Design"),
        "Word table scene must surface 'Table Design'"
    );
    assert!(
        table_tabs
            .iter()
            .any(|t| t.id == "table_layout" && t.label == "Layout"),
        "Word table scene must surface contextual 'Layout'"
    );

    let image_tabs = visible_tabs(&word, &ToolbarScene::new(ToolbarScene::IMAGE), &[]);
    assert!(
        image_tabs.iter().any(|t| t.label == "Picture Format"),
        "Word image scene must surface 'Picture Format'"
    );

    let ppt = load_ribbon(AppKind::PowerPoint);
    let shape_tabs = visible_tabs(&ppt, &ToolbarScene::new(ToolbarScene::SHAPE), &[]);
    assert!(
        shape_tabs.iter().any(|t| t.label == "Shape Format"),
        "PowerPoint shape scene must surface 'Shape Format'"
    );

    // Excel uses ContextMenu names (e.g., TableDesign) even when toolbar_scene == "cell".
    let excel = load_ribbon(AppKind::Excel);
    let excel_ctx_tabs = visible_tabs(
        &excel,
        &ToolbarScene::new(ToolbarScene::CELL),
        &["TableDesign".to_string()],
    );
    assert!(
        excel_ctx_tabs.iter().any(|t| t.label == "Table Design"),
        "Excel TableDesign context must surface 'Table Design'"
    );
}

#[test]
fn tell_me_fallback_surfaces_unmapped_upstream_commands() {
    let word = load_ribbon(AppKind::Word);
    let snapshot = ChromeSnapshot {
        app: AppKind::Word,
        title: "Report.docx".to_string(),
        dirty: false,
        read_only: false,
        can_undo: true,
        can_redo: false,
        scene: ToolbarScene::default(),
        active_contexts: vec![],
        commands: vec![
            CommandEntry {
                id: "edit.paste".to_string(),
                label: "Paste".to_string(),
                icon: Some("content_paste".to_string()),
                shortcut: Some("Ctrl+V".to_string()),
                enabled: true,
                checked: false,
                has_submenu: false,
                color_bar: None,
                value_text: None,
            },
            CommandEntry {
                id: "upstream.brand-new-ai-summarize".to_string(),
                label: "Summarize Document".to_string(),
                icon: None,
                shortcut: None,
                enabled: true,
                checked: false,
                has_submenu: false,
                color_bar: None,
                value_text: None,
            },
        ],
        qat_command_ids: vec![],
        status_texts: vec![],
        zoom_percent: 100,
        dark_mode: false,
        viewport_width: 1280.0,
        version: "0.1.0".to_string(),
        update_available: None,
    };

    let unmapped = unmapped_commands(&word, &snapshot);
    assert!(
        unmapped
            .iter()
            .any(|cmd| cmd.id == "upstream.brand-new-ai-summarize"),
        "unmapped upstream command must be detected by unmapped_commands()"
    );

    let results = tell_me_search(&word, &snapshot, "summarize");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "upstream.brand-new-ai-summarize");
}
