//! Data-driven Microsoft 365 Windows 11 Ribbon layout loader, contextual tab resolver,
//! 3-tier responsive collapse engine, Tell Me fallback search, and locked geometry calculator.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::contract::{
    AppKind, ChromeSnapshot, CommandEntry, RibbonControlKind, RibbonLayoutSpec, RibbonTabSpec,
    ToolbarScene,
};

/// Locked Microsoft 365 Windows 11 geometry constants (logical pixels).
pub const TITLEBAR_HEIGHT: f32 = 40.0;
pub const TELL_ME_RADIUS: f32 = 4.0;
pub const TAB_STRIP_HEIGHT: f32 = 32.0;
pub const TAB_ACTIVE_UNDERLINE_HEIGHT: f32 = 2.5;
pub const CLASSIC_RIBBON_CARD_HEIGHT: f32 = 94.0;
pub const SIMPLIFIED_RIBBON_CARD_HEIGHT: f32 = 44.0;
pub const RIBBON_CARD_RADIUS: f32 = 8.0;
pub const RIBBON_CARD_BORDER: f32 = 1.0;
pub const RIBBON_CARD_OUTER_PAD_X: f32 = 6.0;
pub const RIBBON_CARD_OUTER_PAD_BOTTOM: f32 = 4.0;
pub const STATUS_BAR_HEIGHT: f32 = 24.0;
pub const STATUS_BAR_BORDER_TOP: f32 = 1.0;

/// Required AGPL-3.0 section 7(b) / `NOTICE` attribution text & upstream link.
pub const BACKSTAGE_ATTRIBUTION_TEXT: &str = "Powered by ibisOffice";
pub const BACKSTAGE_ATTRIBUTION_URL: &str = "https://github.com/ibisjp/ibis-office";

/// Embedded default Ribbon TOML layouts.
pub const WORD_RIBBON_TOML: &str = include_str!("../../config/ribbon_word.toml");
pub const EXCEL_RIBBON_TOML: &str = include_str!("../../config/ribbon_excel.toml");
pub const PPTX_RIBBON_TOML: &str = include_str!("../../config/ribbon_pptx.toml");

/// Display mode of the Microsoft 365 Ribbon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RibbonMode {
    /// Classic 3-row Floating Ribbon Card (94px).
    #[default]
    Classic,
    /// Single-row Simplified Ribbon Card (44px).
    Simplified,
    /// Collapsed via `Ctrl+F1` (tab strip only, card hidden).
    Collapsed,
}

/// 3-tier responsive layout density based on window viewport width.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonDensity {
    /// >= 1100px: full large buttons with labels and visible galleries.
    Expanded,
    /// 820px..1100px: compact small buttons and tighter spacing.
    Compact,
    /// < 820px: groups collapse into single dropdown buttons.
    CollapsedToDropdown,
}

/// Axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }
}

/// Computed vertical chrome geometry for automated layout verification.
#[derive(Debug, Clone, PartialEq)]
pub struct ChromeGeometry {
    pub titlebar: RectF,
    pub tab_strip: RectF,
    pub ribbon_card: Option<RectF>,
    pub document_viewport: RectF,
    pub status_bar: RectF,
    pub tell_me_radius: f32,
    pub tab_underline_height: f32,
    pub ribbon_card_radius: f32,
    pub ribbon_card_border: f32,
    pub status_bar_border_top: f32,
}

/// Computes the 3-tier responsive density for a given viewport width.
pub fn density_for_width(width: f32) -> RibbonDensity {
    if width >= 1100.0 {
        RibbonDensity::Expanded
    } else if width >= 820.0 {
        RibbonDensity::Compact
    } else {
        RibbonDensity::CollapsedToDropdown
    }
}

/// Transitions [`RibbonMode`] when the user presses `Ctrl+F1` or clicks the collapse chevron.
pub const fn next_mode_on_collapse_toggle(current: RibbonMode) -> RibbonMode {
    match current {
        RibbonMode::Classic | RibbonMode::Simplified => RibbonMode::Collapsed,
        RibbonMode::Collapsed => RibbonMode::Classic,
    }
}

/// Transitions [`RibbonMode`] when the user toggles Classic <-> Simplified Ribbon.
pub const fn next_mode_on_simplified_toggle(current: RibbonMode) -> RibbonMode {
    match current {
        RibbonMode::Classic | RibbonMode::Collapsed => RibbonMode::Simplified,
        RibbonMode::Simplified => RibbonMode::Classic,
    }
}

/// Computes the locked Microsoft 365 Windows 11 vertical layout rectangles for a window.
pub fn compute_chrome_geometry(
    window_width: f32,
    window_height: f32,
    mode: RibbonMode,
) -> ChromeGeometry {
    let titlebar = RectF::new(0.0, 0.0, window_width, TITLEBAR_HEIGHT);
    let tab_strip = RectF::new(0.0, titlebar.bottom(), window_width, TAB_STRIP_HEIGHT);

    let (ribbon_card, top_chrome_bottom) = match mode {
        RibbonMode::Classic => {
            let card = RectF::new(
                RIBBON_CARD_OUTER_PAD_X,
                tab_strip.bottom(),
                (window_width - RIBBON_CARD_OUTER_PAD_X * 2.0).max(0.0),
                CLASSIC_RIBBON_CARD_HEIGHT,
            );
            let bottom = card.bottom() + RIBBON_CARD_OUTER_PAD_BOTTOM;
            (Some(card), bottom)
        }
        RibbonMode::Simplified => {
            let card = RectF::new(
                RIBBON_CARD_OUTER_PAD_X,
                tab_strip.bottom(),
                (window_width - RIBBON_CARD_OUTER_PAD_X * 2.0).max(0.0),
                SIMPLIFIED_RIBBON_CARD_HEIGHT,
            );
            let bottom = card.bottom() + RIBBON_CARD_OUTER_PAD_BOTTOM;
            (Some(card), bottom)
        }
        RibbonMode::Collapsed => (None, tab_strip.bottom()),
    };

    let status_y = (window_height - STATUS_BAR_HEIGHT).max(top_chrome_bottom);
    let status_bar = RectF::new(0.0, status_y, window_width, STATUS_BAR_HEIGHT);
    let doc_height = (status_y - top_chrome_bottom).max(0.0);
    let document_viewport = RectF::new(0.0, top_chrome_bottom, window_width, doc_height);

    ChromeGeometry {
        titlebar,
        tab_strip,
        ribbon_card,
        document_viewport,
        status_bar,
        tell_me_radius: TELL_ME_RADIUS,
        tab_underline_height: TAB_ACTIVE_UNDERLINE_HEIGHT,
        ribbon_card_radius: RIBBON_CARD_RADIUS,
        ribbon_card_border: RIBBON_CARD_BORDER,
        status_bar_border_top: STATUS_BAR_BORDER_TOP,
    }
}

/// Returns the mandatory AGPL-3.0 / `NOTICE` Backstage `About` attribution pair.
pub const fn backstage_about_metadata() -> (&'static str, &'static str) {
    (BACKSTAGE_ATTRIBUTION_TEXT, BACKSTAGE_ATTRIBUTION_URL)
}

fn embedded_toml_for(app: AppKind) -> &'static str {
    match app {
        AppKind::Word => WORD_RIBBON_TOML,
        AppKind::Excel => EXCEL_RIBBON_TOML,
        AppKind::PowerPoint => PPTX_RIBBON_TOML,
        AppKind::Pdf | AppKind::Diagram | AppKind::Start => WORD_RIBBON_TOML,
    }
}

fn config_filename_for(app: AppKind) -> &'static str {
    match app {
        AppKind::Word => "ribbon_word.toml",
        AppKind::Excel => "ribbon_excel.toml",
        AppKind::PowerPoint => "ribbon_pptx.toml",
        AppKind::Pdf | AppKind::Diagram | AppKind::Start => "ribbon_word.toml",
    }
}

fn user_override_path(app: AppKind) -> Option<PathBuf> {
    let filename = config_filename_for(app);
    if let Ok(dir) = std::env::var("IBIS_FLUENT_CONFIG_DIR")
        && !dir.trim().is_empty()
    {
        return Some(PathBuf::from(dir).join(filename));
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg).join("ibis-office-fluent").join(filename));
    }
    if let Ok(appdata) = std::env::var("APPDATA")
        && !appdata.trim().is_empty()
    {
        return Some(
            PathBuf::from(appdata)
                .join("ibis-office-fluent")
                .join(filename),
        );
    }
    None
}

/// Loads the Ribbon layout for `app`, checking user config overrides before falling back to embedded TOML.
pub fn load_ribbon(app: AppKind) -> RibbonLayoutSpec {
    if let Some(path) = user_override_path(app)
        && let Ok(contents) = std::fs::read_to_string(path)
        && let Ok(parsed) = RibbonLayoutSpec::from_toml(&contents)
    {
        return parsed;
    }
    RibbonLayoutSpec::from_toml(embedded_toml_for(app))
        .expect("embedded ribbon_*.toml must be valid RibbonLayoutSpec")
}

/// Loads the Ribbon layout for `app`, applying an explicit TOML override string if provided.
pub fn load_ribbon_with_override(
    app: AppKind,
    override_toml: Option<&str>,
) -> Result<RibbonLayoutSpec, toml::de::Error> {
    match override_toml {
        Some(raw) => RibbonLayoutSpec::from_toml(raw),
        None => RibbonLayoutSpec::from_toml(embedded_toml_for(app)),
    }
}

fn context_matches_scene(scene_tag: &str, active_contexts: &[String]) -> bool {
    let tag = scene_tag.to_ascii_lowercase();
    active_contexts.iter().any(|ctx| {
        let lower = ctx.to_ascii_lowercase();
        match tag.as_str() {
            "table" => lower.contains("table"),
            "image" => lower.contains("picture") || lower.contains("image"),
            "shape" => lower.contains("shape"),
            "chart" => lower.contains("chart"),
            _ => lower == tag,
        }
    })
}

/// Resolves all standard tabs plus matching contextual tabs for the active `scene` and `active_contexts`.
pub fn visible_tabs<'a>(
    layout: &'a RibbonLayoutSpec,
    scene: &ToolbarScene,
    active_contexts: &[String],
) -> Vec<&'a RibbonTabSpec> {
    let scene_str = scene.as_str();
    layout
        .tabs
        .iter()
        .filter(|tab| match &tab.contextual_scene {
            None => true,
            Some(required) => {
                required.eq_ignore_ascii_case(scene_str)
                    || context_matches_scene(required, active_contexts)
            }
        })
        .collect()
}

/// Collects every `command_id` referenced by controls or group dialog launchers in `layout`.
pub fn all_mapped_command_ids(layout: &RibbonLayoutSpec) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for tab in &layout.tabs {
        for group in &tab.groups {
            if let Some(launcher) = &group.dialog_launcher_command {
                ids.insert(launcher.clone());
            }
            for ctrl in &group.controls {
                if ctrl.kind != RibbonControlKind::Separator && !ctrl.command_id.is_empty() {
                    ids.insert(ctrl.command_id.clone());
                }
            }
        }
    }
    ids
}

/// Returns commands present in `snapshot.commands` that are NOT mapped in `layout`
/// (guarantees zero lost upstream features via Tell Me fallback).
pub fn unmapped_commands<'a>(
    layout: &RibbonLayoutSpec,
    snapshot: &'a ChromeSnapshot,
) -> Vec<&'a CommandEntry> {
    let mapped = all_mapped_command_ids(layout);
    snapshot
        .commands
        .iter()
        .filter(|cmd| !mapped.contains(&cmd.id))
        .collect()
}

/// Searches all commands in `snapshot.commands` (both Ribbon-mapped and unmapped upstream commands)
/// by case-insensitive substring match against `label` or `id`.
pub fn tell_me_search<'a>(
    _layout: &RibbonLayoutSpec,
    snapshot: &'a ChromeSnapshot,
    query: &str,
) -> Vec<&'a CommandEntry> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return snapshot.commands.iter().collect();
    }
    snapshot
        .commands
        .iter()
        .filter(|cmd| {
            cmd.label.to_ascii_lowercase().contains(&q) || cmd.id.to_ascii_lowercase().contains(&q)
        })
        .collect()
}
