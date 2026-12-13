//! Fluent 2 UI, Microsoft Office Ribbon, per-app keymaps, and Alt KeyTips
//! for `ibis-office_fluent`.
//!
//! All new UI, theming, keymap, and updater isolation code lives in this crate
//! so upstream merges from `ibisjp/ibis-office` remain conflict-free.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{Bounds, Pixels};

pub mod contract;
pub mod keymap;
pub mod ribbon;
pub mod theme;
pub mod updater_config;

/// Crate identifier for the Fluent UI extension crate.
pub const CRATE_NAME: &str = "ibis-office-fluent";

/// Returns whether the Fluent UI crate is linked and active.
pub const fn is_fluent_ui_crate_available() -> bool {
    true
}

/// Persistent Fluent UI state stored as a single `#[cfg(feature = "fluent-ui")]`
/// field on `BaseEditor` (holds KeyTips state machine and Phase 4 Ribbon/Backstage state).
#[derive(Debug, Clone)]
pub struct FluentState {
    pub keytips: keymap::keytips::KeyTipsEngine,
    pub active_tab: String,
    pub backstage_open: bool,
    pub backstage_section: ribbon::BackstageSection,
    pub ribbon_collapsed: bool,
    pub simplified_ribbon: bool,
    pub popup_anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Default for FluentState {
    fn default() -> Self {
        Self {
            keytips: keymap::keytips::KeyTipsEngine::default(),
            active_tab: "home".to_string(),
            backstage_open: false,
            backstage_section: ribbon::BackstageSection::Home,
            ribbon_collapsed: false,
            simplified_ribbon: false,
            popup_anchor: Rc::new(Cell::new(None)),
        }
    }
}

impl FluentState {
    /// Returns the effective [`ribbon::layout::RibbonMode`] derived from collapsed/simplified flags.
    pub const fn ribbon_mode(&self) -> ribbon::layout::RibbonMode {
        if self.ribbon_collapsed {
            ribbon::layout::RibbonMode::Collapsed
        } else if self.simplified_ribbon {
            ribbon::layout::RibbonMode::Simplified
        } else {
            ribbon::layout::RibbonMode::Classic
        }
    }

    /// Toggles collapsed ribbon state (`Ctrl+F1`).
    pub fn toggle_ribbon_collapsed(&mut self) {
        let next = ribbon::layout::next_mode_on_collapse_toggle(self.ribbon_mode());
        self.apply_ribbon_mode(next);
    }

    /// Toggles between Classic (94px) and Simplified (44px) Floating Ribbon Card.
    pub fn toggle_simplified_ribbon(&mut self) {
        let next = ribbon::layout::next_mode_on_simplified_toggle(self.ribbon_mode());
        self.apply_ribbon_mode(next);
    }

    fn apply_ribbon_mode(&mut self, mode: ribbon::layout::RibbonMode) {
        match mode {
            ribbon::layout::RibbonMode::Classic => {
                self.ribbon_collapsed = false;
                self.simplified_ribbon = false;
            }
            ribbon::layout::RibbonMode::Simplified => {
                self.ribbon_collapsed = false;
                self.simplified_ribbon = true;
            }
            ribbon::layout::RibbonMode::Collapsed => {
                self.ribbon_collapsed = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_smoke_test() {
        assert_eq!(CRATE_NAME, "ibis-office-fluent");
        assert!(is_fluent_ui_crate_available());
    }
}
