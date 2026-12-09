//! Pure-Rust Alt KeyTips state machine for Microsoft Office sequential keyboard navigation.
//!
//! State flow:
//! - Press & release `Alt` alone -> `Idle` -> `Root` (shows tab keytip badges: `F`, `H`, `N`, ...).
//! - Press a tab letter (e.g. `H`) -> `InTab("home")` (shows Home tab command badges).
//! - Press a 1-key command -> `KeyTipsOutcome::Execute(cmd_id)` and resets to `Idle`.
//! - Press a multi-key prefix (e.g. `V` in Excel Home) -> `InSubMenu { tab: "home", prefix: "V" }`.
//! - Press the completing key (e.g. `V` for `VV`) -> `KeyTipsOutcome::Execute("xlsx.paste-values")` and resets to `Idle`.
//! - `Esc` steps back one level (`InSubMenu` -> `InTab` -> `Root` -> `Idle`).
//! - Any `Alt+<key>` combo (such as `Alt+Tab`, `Alt+Q`, `Alt+=`) cancels cleanly without opening `Root` on Alt release.
//! - Mouse click or window blur calls `cancel()` to immediately reset to `Idle`.

use crate::contract::AppKind;

/// Current state of the Alt KeyTips navigation engine.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum KeyTipsState {
    #[default]
    Idle,
    Root,
    InTab(String),
    InSubMenu {
        tab: String,
        prefix: String,
    },
}

/// A visible KeyTip badge to render over a Ribbon tab or command button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyTipBadge {
    /// Uppercase key sequence shown inside the badge (e.g., `"H"`, `"V"`, `"VV"`).
    pub key: String,
    /// Human-readable label of the tab or command.
    pub label: String,
    /// Target tab ID (in `Root`) or shell command ID (in `InTab`/`InSubMenu`).
    pub target_id: String,
}

/// Outcome of handling a key-down event in [`KeyTipsEngine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyTipsOutcome {
    /// KeyTips did not consume the key; let normal key handling proceed.
    Ignored,
    /// KeyTips consumed the key (state transitioned or invalid letter ignored while active).
    Consumed,
    /// KeyTips completed a sequence and requests executing the given shell `command_id`.
    Execute(String),
}

#[derive(Debug, Clone, Copy)]
struct TabTip {
    key: &'static str,
    tab_id: &'static str,
    label: &'static str,
}

#[derive(Debug, Clone, Copy)]
struct CommandTip {
    sequence: &'static str,
    label: &'static str,
    command_id: &'static str,
}

/// Pure-Rust state machine for MS Office Alt KeyTips.
#[derive(Debug, Clone)]
pub struct KeyTipsEngine {
    app: AppKind,
    state: KeyTipsState,
    alt_held: bool,
    alt_combo: bool,
}

impl Default for KeyTipsEngine {
    fn default() -> Self {
        Self::new(AppKind::Start)
    }
}

impl KeyTipsEngine {
    /// Creates a new KeyTips engine in [`KeyTipsState::Idle`] for `app`.
    pub fn new(app: AppKind) -> Self {
        Self {
            app,
            state: KeyTipsState::Idle,
            alt_held: false,
            alt_combo: false,
        }
    }

    /// Returns the active [`AppKind`].
    pub const fn app(&self) -> AppKind {
        self.app
    }

    /// Updates the active [`AppKind`], cancelling any in-progress sequence if it changed.
    pub fn set_app(&mut self, app: AppKind) {
        if self.app != app {
            self.app = app;
            self.cancel();
        }
    }

    /// Returns the current [`KeyTipsState`].
    pub const fn state(&self) -> &KeyTipsState {
        &self.state
    }

    /// Returns `true` when KeyTips badges are currently active.
    pub const fn is_active(&self) -> bool {
        !matches!(self.state, KeyTipsState::Idle)
    }

    /// Immediately resets the state machine to [`KeyTipsState::Idle`] (e.g., on mouse click or window blur).
    pub fn cancel(&mut self) {
        self.state = KeyTipsState::Idle;
        self.alt_held = false;
        self.alt_combo = false;
    }

    /// Handles changes in the `Alt` modifier state.
    ///
    /// Returns `true` if the visible KeyTips state changed.
    pub fn on_alt_changed(&mut self, alt_held: bool) -> bool {
        if alt_held {
            if !self.alt_held {
                self.alt_held = true;
                self.alt_combo = false;
            }
            return false;
        }

        // Alt was released.
        let was_held = self.alt_held;
        let was_combo = self.alt_combo;
        self.alt_held = false;
        self.alt_combo = false;

        if !was_held || was_combo {
            return false;
        }

        // Alt pressed and released alone -> toggle Idle <-> Root (or cancel deeper state to Idle).
        match self.state {
            KeyTipsState::Idle => {
                if !tabs_for_app(self.app).is_empty() {
                    self.state = KeyTipsState::Root;
                    true
                } else {
                    false
                }
            }
            KeyTipsState::Root | KeyTipsState::InTab(_) | KeyTipsState::InSubMenu { .. } => {
                self.state = KeyTipsState::Idle;
                true
            }
        }
    }

    /// Handles a key-down event.
    ///
    /// - `key`: key name (e.g., `"h"`, `"V"`, `"escape"`, `"tab"`, `"1"`).
    /// - `alt`, `ctrl`, `shift`: active modifier states.
    pub fn on_key_down(&mut self, key: &str, alt: bool, ctrl: bool, _shift: bool) -> KeyTipsOutcome {
        let lower = key.trim().to_ascii_lowercase();

        // Ignore bare modifier key events.
        if matches!(lower.as_str(), "alt" | "control" | "ctrl" | "shift" | "meta" | "super") {
            return KeyTipsOutcome::Ignored;
        }

        // Any key pressed while Alt is held is an Alt+key combination (e.g., Alt+Tab, Alt+Q, Alt+=),
        // never "Alt alone". Record the combo so releasing Alt will not activate Root.
        if alt || self.alt_held {
            self.alt_combo = true;
            if self.is_active() {
                self.state = KeyTipsState::Idle;
            }
            return KeyTipsOutcome::Ignored;
        }

        if !self.is_active() {
            return KeyTipsOutcome::Ignored;
        }

        // Ctrl shortcuts cancel KeyTips and pass through to normal shortcut dispatch.
        if ctrl {
            self.state = KeyTipsState::Idle;
            return KeyTipsOutcome::Ignored;
        }

        // Escape steps back one level at a time.
        if lower == "escape" || lower == "esc" {
            self.state = match &self.state {
                KeyTipsState::InSubMenu { tab, .. } => KeyTipsState::InTab(tab.clone()),
                KeyTipsState::InTab(_) => KeyTipsState::Root,
                KeyTipsState::Root | KeyTipsState::Idle => KeyTipsState::Idle,
            };
            return KeyTipsOutcome::Consumed;
        }

        let token = lower.to_ascii_uppercase();
        if token.len() != 1 || !token.chars().all(|c| c.is_ascii_alphanumeric()) {
            return KeyTipsOutcome::Consumed;
        }

        match self.state.clone() {
            KeyTipsState::Idle => KeyTipsOutcome::Ignored,
            KeyTipsState::Root => {
                if let Some(tab) = tabs_for_app(self.app).iter().find(|t| t.key == token) {
                    self.state = KeyTipsState::InTab(tab.tab_id.to_string());
                }
                KeyTipsOutcome::Consumed
            }
            KeyTipsState::InTab(tab) => self.advance_tab_sequence(&tab, "", &token),
            KeyTipsState::InSubMenu { tab, prefix } => {
                self.advance_tab_sequence(&tab, &prefix, &token)
            }
        }
    }

    fn advance_tab_sequence(&mut self, tab: &str, prefix: &str, next_char: &str) -> KeyTipsOutcome {
        let candidate = format!("{prefix}{next_char}");
        let cmds = commands_for_tab(self.app, tab);

        // Exact match executes immediately and exits KeyTips mode.
        if let Some(cmd) = cmds.iter().find(|c| c.sequence == candidate) {
            self.state = KeyTipsState::Idle;
            return KeyTipsOutcome::Execute(cmd.command_id.to_string());
        }

        // Prefix match transitions into (or stays within) InSubMenu.
        if cmds.iter().any(|c| c.sequence.starts_with(&candidate)) {
            self.state = KeyTipsState::InSubMenu {
                tab: tab.to_string(),
                prefix: candidate,
            };
        }

        KeyTipsOutcome::Consumed
    }

    /// Returns the KeyTip badges currently visible for the active state.
    pub fn active_badges(&self) -> Vec<KeyTipBadge> {
        match &self.state {
            KeyTipsState::Idle => Vec::new(),
            KeyTipsState::Root => tabs_for_app(self.app)
                .iter()
                .map(|t| KeyTipBadge {
                    key: t.key.to_string(),
                    label: t.label.to_string(),
                    target_id: t.tab_id.to_string(),
                })
                .collect(),
            KeyTipsState::InTab(tab) => commands_for_tab(self.app, tab)
                .iter()
                .map(|c| KeyTipBadge {
                    key: c.sequence.to_string(),
                    label: c.label.to_string(),
                    target_id: c.command_id.to_string(),
                })
                .collect(),
            KeyTipsState::InSubMenu { tab, prefix } => commands_for_tab(self.app, tab)
                .iter()
                .filter_map(|c| {
                    c.sequence.strip_prefix(prefix.as_str()).map(|rem| KeyTipBadge {
                        key: rem.to_string(),
                        label: c.label.to_string(),
                        target_id: c.command_id.to_string(),
                    })
                })
                .collect(),
        }
    }
}

const EXCEL_TABS: &[TabTip] = &[
    TabTip { key: "F", tab_id: "file", label: "File" },
    TabTip { key: "H", tab_id: "home", label: "Home" },
    TabTip { key: "N", tab_id: "insert", label: "Insert" },
    TabTip { key: "P", tab_id: "page_layout", label: "Page Layout" },
    TabTip { key: "M", tab_id: "formulas", label: "Formulas" },
    TabTip { key: "A", tab_id: "data", label: "Data" },
    TabTip { key: "R", tab_id: "review", label: "Review" },
    TabTip { key: "W", tab_id: "view", label: "View" },
];

const WORD_TABS: &[TabTip] = &[
    TabTip { key: "F", tab_id: "file", label: "File" },
    TabTip { key: "H", tab_id: "home", label: "Home" },
    TabTip { key: "N", tab_id: "insert", label: "Insert" },
    TabTip { key: "G", tab_id: "design", label: "Design" },
    TabTip { key: "P", tab_id: "layout", label: "Layout" },
    TabTip { key: "S", tab_id: "references", label: "References" },
    TabTip { key: "M", tab_id: "mailings", label: "Mailings" },
    TabTip { key: "R", tab_id: "review", label: "Review" },
    TabTip { key: "W", tab_id: "view", label: "View" },
];

const PPTX_TABS: &[TabTip] = &[
    TabTip { key: "F", tab_id: "file", label: "File" },
    TabTip { key: "H", tab_id: "home", label: "Home" },
    TabTip { key: "N", tab_id: "insert", label: "Insert" },
    TabTip { key: "G", tab_id: "design", label: "Design" },
    TabTip { key: "K", tab_id: "transitions", label: "Transitions" },
    TabTip { key: "A", tab_id: "animations", label: "Animations" },
    TabTip { key: "S", tab_id: "slideshow", label: "Slide Show" },
    TabTip { key: "R", tab_id: "review", label: "Review" },
    TabTip { key: "W", tab_id: "view", label: "View" },
];

fn tabs_for_app(app: AppKind) -> &'static [TabTip] {
    match app {
        AppKind::Excel => EXCEL_TABS,
        AppKind::Word => WORD_TABS,
        AppKind::PowerPoint => PPTX_TABS,
        AppKind::Pdf | AppKind::Diagram | AppKind::Start => &[],
    }
}

const FILE_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "N", label: "New", command_id: "file.new.document" },
    CommandTip { sequence: "O", label: "Open", command_id: "file.open" },
    CommandTip { sequence: "S", label: "Save", command_id: "file.save" },
    CommandTip { sequence: "A", label: "Save As", command_id: "file.save-as" },
    CommandTip { sequence: "P", label: "Print", command_id: "file.print" },
    CommandTip { sequence: "E", label: "Export PDF", command_id: "file.export.pdf" },
    CommandTip { sequence: "C", label: "Close", command_id: "file.close" },
];

const EXCEL_HOME_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "VP", label: "Paste", command_id: "edit.paste" },
    CommandTip { sequence: "VV", label: "Paste Values", command_id: "xlsx.paste-values" },
    CommandTip { sequence: "VS", label: "Paste Special", command_id: "xlsx.paste-special-dialog" },
    CommandTip { sequence: "X", label: "Cut", command_id: "edit.cut" },
    CommandTip { sequence: "C", label: "Copy", command_id: "edit.copy" },
    CommandTip { sequence: "1", label: "Bold", command_id: "bold" },
    CommandTip { sequence: "2", label: "Italic", command_id: "italic" },
    CommandTip { sequence: "3", label: "Underline", command_id: "underline" },
    CommandTip { sequence: "U", label: "AutoSum", command_id: "xlsx.autosum" },
    CommandTip { sequence: "P", label: "Percent Style", command_id: "percent" },
    CommandTip { sequence: "K", label: "Comma Style", command_id: "comma" },
    CommandTip { sequence: "W", label: "Wrap Text", command_id: "wrap" },
    CommandTip { sequence: "M", label: "Merge Cells", command_id: "merge" },
    CommandTip { sequence: "FD", label: "Find & Replace", command_id: "edit.find-replace" },
];

const EXCEL_INSERT_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "T", label: "Table", command_id: "xlsx.insert-table" },
    CommandTip { sequence: "P", label: "Pictures", command_id: "insert.image" },
    CommandTip { sequence: "C", label: "Chart", command_id: "insert.chart" },
    CommandTip { sequence: "I", label: "Link", command_id: "insert.link" },
];

const EXCEL_FORMULAS_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "U", label: "AutoSum", command_id: "xlsx.autosum" },
    CommandTip { sequence: "H", label: "Show Formulas", command_id: "xlsx.show-formulas" },
    CommandTip { sequence: "N", label: "Name Manager", command_id: "xlsx.named-ranges" },
];

const EXCEL_DATA_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "S", label: "Sort", command_id: "xlsx.sort" },
    CommandTip { sequence: "T", label: "Filter", command_id: "xlsx.filter" },
    CommandTip { sequence: "V", label: "Data Validation", command_id: "xlsx.validation" },
];

const EXCEL_VIEW_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "F", label: "Freeze Panes", command_id: "xlsx.freeze-panes" },
    CommandTip { sequence: "VG", label: "Gridlines", command_id: "xlsx.gridlines" },
    CommandTip { sequence: "VF", label: "Formula Bar", command_id: "xlsx.formula-bar" },
    CommandTip { sequence: "Q", label: "Zoom", command_id: "view.zoom-dialog" },
];

const WORD_HOME_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "VP", label: "Paste", command_id: "edit.paste" },
    CommandTip { sequence: "VT", label: "Paste Plain Text", command_id: "edit.paste-plain" },
    CommandTip { sequence: "VF", label: "Paste Format", command_id: "edit.paste-format" },
    CommandTip { sequence: "VS", label: "Paste Special", command_id: "docx.paste-special" },
    CommandTip { sequence: "X", label: "Cut", command_id: "edit.cut" },
    CommandTip { sequence: "C", label: "Copy", command_id: "edit.copy" },
    CommandTip { sequence: "1", label: "Bold", command_id: "bold" },
    CommandTip { sequence: "2", label: "Italic", command_id: "italic" },
    CommandTip { sequence: "3", label: "Underline", command_id: "underline" },
    CommandTip { sequence: "FN", label: "Font Dialog", command_id: "docx.font.custom" },
    CommandTip { sequence: "U", label: "Bullets", command_id: "bullets" },
    CommandTip { sequence: "N", label: "Numbering", command_id: "numbered" },
    CommandTip { sequence: "AI", label: "Increase Indent", command_id: "indent-more" },
    CommandTip { sequence: "AO", label: "Decrease Indent", command_id: "indent-less" },
    CommandTip { sequence: "FD", label: "Find & Replace", command_id: "edit.find-replace" },
    CommandTip { sequence: "8", label: "Show/Hide Marks", command_id: "docx.formatting-marks" },
];

const WORD_INSERT_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "T", label: "Table", command_id: "insert.table" },
    CommandTip { sequence: "P", label: "Pictures", command_id: "insert.image" },
    CommandTip { sequence: "B", label: "Page Break", command_id: "docx.page-break" },
    CommandTip { sequence: "I", label: "Link", command_id: "insert.link" },
    CommandTip { sequence: "L", label: "Comment", command_id: "insert.comment" },
];

const WORD_VIEW_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "P", label: "Print Layout", command_id: "docx.print-layout" },
    CommandTip { sequence: "R", label: "Ruler", command_id: "docx.ruler" },
    CommandTip { sequence: "K", label: "Navigation Pane", command_id: "docx.navigation-pane" },
    CommandTip { sequence: "Q", label: "Zoom", command_id: "view.zoom-dialog" },
];

const PPTX_HOME_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "VP", label: "Paste", command_id: "edit.paste" },
    CommandTip { sequence: "VT", label: "Paste Plain Text", command_id: "edit.paste-plain" },
    CommandTip { sequence: "VF", label: "Paste Format", command_id: "edit.paste-format" },
    CommandTip { sequence: "I", label: "New Slide", command_id: "pptx.new-slide" },
    CommandTip { sequence: "X", label: "Cut", command_id: "edit.cut" },
    CommandTip { sequence: "C", label: "Copy", command_id: "edit.copy" },
    CommandTip { sequence: "1", label: "Bold", command_id: "bold" },
    CommandTip { sequence: "2", label: "Italic", command_id: "italic" },
    CommandTip { sequence: "3", label: "Underline", command_id: "underline" },
    CommandTip { sequence: "G", label: "Group", command_id: "pptx.group" },
    CommandTip { sequence: "U", label: "Ungroup", command_id: "pptx.ungroup" },
    CommandTip { sequence: "FD", label: "Find & Replace", command_id: "edit.find-replace" },
];

const PPTX_INSERT_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "T", label: "Table", command_id: "insert.table" },
    CommandTip { sequence: "P", label: "Pictures", command_id: "insert.image" },
    CommandTip { sequence: "X", label: "Text Box", command_id: "insert.text-box" },
    CommandTip { sequence: "C", label: "Chart", command_id: "insert.chart" },
];

const PPTX_SLIDESHOW_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "B", label: "From Beginning", command_id: "pptx.slideshow.beginning" },
    CommandTip { sequence: "C", label: "From Current Slide", command_id: "pptx.slideshow.current" },
];

const PPTX_VIEW_COMMANDS: &[CommandTip] = &[
    CommandTip { sequence: "Q", label: "Zoom", command_id: "view.zoom-dialog" },
    CommandTip { sequence: "F", label: "Fit to Window", command_id: "view.zoom-fit" },
];

fn commands_for_tab(app: AppKind, tab_id: &str) -> &'static [CommandTip] {
    if tab_id == "file" {
        return FILE_COMMANDS;
    }
    match (app, tab_id) {
        (AppKind::Excel, "home") => EXCEL_HOME_COMMANDS,
        (AppKind::Excel, "insert") => EXCEL_INSERT_COMMANDS,
        (AppKind::Excel, "formulas") => EXCEL_FORMULAS_COMMANDS,
        (AppKind::Excel, "data") => EXCEL_DATA_COMMANDS,
        (AppKind::Excel, "view") => EXCEL_VIEW_COMMANDS,
        (AppKind::Word, "home") => WORD_HOME_COMMANDS,
        (AppKind::Word, "insert") => WORD_INSERT_COMMANDS,
        (AppKind::Word, "view") => WORD_VIEW_COMMANDS,
        (AppKind::PowerPoint, "home") => PPTX_HOME_COMMANDS,
        (AppKind::PowerPoint, "insert") => PPTX_INSERT_COMMANDS,
        (AppKind::PowerPoint, "slideshow") => PPTX_SLIDESHOW_COMMANDS,
        (AppKind::PowerPoint, "view") => PPTX_VIEW_COMMANDS,
        _ => &[],
    }
}
