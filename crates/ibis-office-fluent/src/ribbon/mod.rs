//! Microsoft 365 Windows 11 Floating Ribbon Card, Titlebar, QAT, Tell Me,
//! Backstage `File` View, and Office Status Bar.

pub mod backstage;
pub mod bar;
pub mod layout;
pub mod status_bar;
pub mod titlebar;

use std::rc::Rc;

use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::FluentState;
use crate::contract::ChromeSnapshot;
use crate::theme::FluentPalette;

/// Active section within the full-window Backstage `File` overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackstageSection {
    #[default]
    Home,
    New,
    Open,
    Info,
    Save,
    SaveAs,
    Print,
    Export,
    Options,
    About,
}

/// Native window control button action from the Fluent Titlebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControl {
    Minimize,
    MaximizeOrRestore,
    Close,
}

/// Type alias for a zero-argument GPUI UI callback.
pub type ActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;
/// Type alias for a string-argument GPUI UI callback (command ID or tab ID).
pub type CommandCallback = Rc<dyn Fn(&str, &mut Window, &mut App)>;
/// Type alias for a boolean-argument GPUI UI callback.
pub type BoolCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// Type alias for a Backstage section selection callback.
pub type BackstageSectionCallback = Rc<dyn Fn(BackstageSection, &mut Window, &mut App)>;
/// Type alias for a Fluent window control button callback.
pub type WindowControlCallback = Rc<dyn Fn(WindowControl, &mut Window, &mut App)>;

/// Type-erased callback bridge passed from `ibis-office-shell` into `ibis-office-fluent`
/// so Ribbon, Titlebar, Backstage, and Status Bar invoke live shell handlers with zero
/// cyclic crate dependencies.
#[derive(Clone)]
pub struct ChromeCallbacks {
    pub on_command: CommandCallback,
    pub on_tell_me: ActionCallback,
    pub on_select_tab: CommandCallback,
    pub on_toggle_backstage: BoolCallback,
    pub on_select_backstage_section: BackstageSectionCallback,
    pub on_toggle_simplified: ActionCallback,
    pub on_toggle_collapsed: ActionCallback,
    pub on_zoom_step: BoolCallback,
    pub on_zoom_reset: ActionCallback,
    pub on_open_about: ActionCallback,
    pub on_window_control: WindowControlCallback,
}

/// Renders an SVG icon through GPUI's `AssetSource` (`icons/material/<name>.svg`),
/// which `ibis-office-shell` intercepts and resolves to MIT Fluent UI System Icons
/// with automatic Material Symbols fallback.
pub(crate) fn fluent_svg(asset_name: &str, size_px: f32, color: Hsla) -> Svg {
    let path: SharedString = format!("icons/material/{asset_name}.svg").into();
    svg().path(path).size(px(size_px)).text_color(color)
}

/// Renders the complete Microsoft 365 Windows 11 top chrome:
/// 40px Titlebar (App badge + QAT + Title + Tell Me + Window controls),
/// 32px Ribbon Tab Strip, and 94px Floating Ribbon Card (or 44px Simplified / hidden Collapsed).
pub fn render_top_chrome(
    snapshot: &ChromeSnapshot,
    state: &FluentState,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let palette = FluentPalette::for_app(snapshot.app, snapshot.dark_mode);
    let layout_spec = layout::load_ribbon(snapshot.app);

    v_flex()
        .w_full()
        .flex_shrink_0()
        .bg(rgb(palette.shell_canvas))
        .text_color(rgb(palette.text_primary))
        .child(titlebar::render_titlebar(snapshot, &palette, callbacks))
        .child(bar::render_ribbon(
            snapshot,
            state,
            &layout_spec,
            &palette,
            callbacks,
        ))
        .into_any_element()
}

/// Renders the full-window Microsoft 365 Backstage `File` overlay.
pub fn render_backstage_overlay(
    snapshot: &ChromeSnapshot,
    state: &FluentState,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let palette = FluentPalette::for_app(snapshot.app, snapshot.dark_mode);
    backstage::render_backstage(snapshot, state, &palette, callbacks)
}

/// Renders the 24px Microsoft 365 Office Status Bar with app stats, view switcher, and zoom controls.
pub fn render_status_bar(snapshot: &ChromeSnapshot, callbacks: &ChromeCallbacks) -> AnyElement {
    let palette = FluentPalette::for_app(snapshot.app, snapshot.dark_mode);
    status_bar::render_status_bar(snapshot, &palette, callbacks)
}
