//! Shell-agnostic data contract between `ibis-office-shell` and `ibis-office-fluent`.
//!
//! All types in this module are pure serializable data structures with zero
//! dependency on `ibis-office-shell` or any core/format crate. This keeps
//! `ibis-office-fluent` isolated from upstream core changes and prevents
//! unnecessary rebuilds when core/format crates change.

use serde::{Deserialize, Serialize};

/// Application/document kind used for Fluent accents, keymaps, and Ribbon layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppKind {
    Word,
    Excel,
    PowerPoint,
    Pdf,
    Diagram,
    #[default]
    Start,
}

impl AppKind {
    /// Returns the Fluent keymap context identifier for this app kind.
    pub const fn fluent_key_context(self) -> Option<&'static str> {
        match self {
            Self::Word => Some("FluentWord"),
            Self::Excel => Some("FluentExcel"),
            Self::PowerPoint => Some("FluentPowerPoint"),
            Self::Pdf | Self::Diagram | Self::Start => None,
        }
    }
}

/// A shell-agnostic command entry extracted 1-way from `Menus` and `ToolItem`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandEntry {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub shortcut: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub checked: bool,
    #[serde(default)]
    pub has_submenu: bool,
    #[serde(default)]
    pub color_bar: Option<u32>,
    #[serde(default)]
    pub value_text: Option<String>,
}

/// Stable alias for [`CommandEntry`].
pub type FluentCommand = CommandEntry;

/// Current toolbar/selection scene reported by the active format editor
/// (e.g., `"none"`, `"table"`, `"image"`, `"cell"`, `"shape"`, `"video"`, `"line"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ToolbarScene(pub String);

impl ToolbarScene {
    pub const NONE: &'static str = "none";
    pub const TABLE: &'static str = "table";
    pub const IMAGE: &'static str = "image";
    pub const CELL: &'static str = "cell";
    pub const SHAPE: &'static str = "shape";
    pub const VIDEO: &'static str = "video";
    pub const LINE: &'static str = "line";

    pub fn new(scene: impl Into<String>) -> Self {
        Self(scene.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for ToolbarScene {
    fn default() -> Self {
        Self(Self::NONE.to_string())
    }
}

/// Visual control kind within a Ribbon group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RibbonControlKind {
    LargeButton,
    #[default]
    SmallButton,
    SplitButton,
    Dropdown,
    ComboBox,
    Gallery,
    Separator,
}

/// Specification of a single Ribbon control bound to a shell `command_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonControlSpec {
    pub command_id: String,
    #[serde(default)]
    pub kind: RibbonControlKind,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub keytip: Option<String>,
    #[serde(default)]
    pub tooltip: Option<String>,
    #[serde(default)]
    pub row: Option<u8>,
    #[serde(default)]
    pub width: Option<u16>,
    #[serde(default)]
    pub show_label: Option<bool>,
    #[serde(default)]
    pub display_text: Option<String>,
}

/// Specification of a Ribbon group containing related controls and an optional dialog launcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonGroupSpec {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub dialog_launcher_command: Option<String>,
    #[serde(default)]
    pub controls: Vec<RibbonControlSpec>,
}

/// Specification of a Ribbon tab (standard or contextual).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonTabSpec {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub keytip: Option<String>,
    #[serde(default)]
    pub contextual_scene: Option<String>,
    #[serde(default)]
    pub contextual_color: Option<u32>,
    #[serde(default)]
    pub groups: Vec<RibbonGroupSpec>,
}

/// Complete data-driven Ribbon layout for a single [`AppKind`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonLayoutSpec {
    pub app: AppKind,
    #[serde(default)]
    pub tabs: Vec<RibbonTabSpec>,
}

impl RibbonLayoutSpec {
    /// Parses a [`RibbonLayoutSpec`] from a TOML string.
    pub fn from_toml(input: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(input)
    }

    /// Serializes this [`RibbonLayoutSpec`] to a TOML string.
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }

    /// Parses a [`RibbonLayoutSpec`] from a JSON string.
    pub fn from_json(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }

    /// Serializes this [`RibbonLayoutSpec`] to a JSON string.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// A single keybinding entry mapping a keystroke to a shell command ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBindingSpec {
    pub keystroke: String,
    pub command_id: String,
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// Per-application keymap profile loaded from `config/keymap_*.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeymapProfile {
    pub app: AppKind,
    pub context: String,
    #[serde(default)]
    pub bindings: Vec<KeyBindingSpec>,
}

impl KeymapProfile {
    /// Parses a [`KeymapProfile`] from a TOML string.
    pub fn from_toml(input: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(input)
    }

    /// Serializes this [`KeymapProfile`] to a TOML string.
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }
}

/// Snapshot of shell chrome state passed 1-way from `ibis-office-shell` to `ibis-office-fluent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChromeSnapshot {
    pub app: AppKind,
    pub title: String,
    #[serde(default)]
    pub dirty: bool,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub can_undo: bool,
    #[serde(default)]
    pub can_redo: bool,
    #[serde(default)]
    pub scene: ToolbarScene,
    #[serde(default)]
    pub active_contexts: Vec<String>,
    #[serde(default)]
    pub commands: Vec<CommandEntry>,
    #[serde(default)]
    pub qat_command_ids: Vec<String>,
    #[serde(default)]
    pub status_texts: Vec<String>,
    #[serde(default = "default_zoom_percent")]
    pub zoom_percent: u32,
    #[serde(default)]
    pub dark_mode: bool,
    #[serde(default = "default_viewport_width")]
    pub viewport_width: f32,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub update_available: Option<String>,
}

impl ChromeSnapshot {
    /// Parses a [`ChromeSnapshot`] from a JSON string.
    pub fn from_json(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }

    /// Serializes this [`ChromeSnapshot`] to a JSON string.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

const fn default_true() -> bool {
    true
}

const fn default_zoom_percent() -> u32 {
    100
}

const fn default_viewport_width() -> f32 {
    1280.0
}
