//! Microsoft 365 Windows 11 Floating Ribbon Card, Titlebar, QAT, Tell Me,
//! Backstage `File` View, and Office Status Bar.

pub mod backstage;
pub mod bar;
pub mod layout;
pub mod status_bar;
pub mod titlebar;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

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
    pub popup_anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// Records the painted window bounds of a clickable chrome control into `slot`
/// so Fluent dropdown popups anchor directly beneath the clicked control.
pub(crate) fn track_bounds(slot: Rc<Cell<Bounds<Pixels>>>) -> AnyElement {
    canvas(|_, _, _| (), move |bounds, _, _, _| slot.set(bounds))
        .absolute()
        .inset_0()
        .into_any_element()
}

fn hsla_to_rgb_hex(color: Hsla) -> u32 {
    let rgba: Rgba = color.into();
    (((rgba.r.clamp(0.0, 1.0) * 255.0).round() as u32) << 16)
        | (((rgba.g.clamp(0.0, 1.0) * 255.0).round() as u32) << 8)
        | ((rgba.b.clamp(0.0, 1.0) * 255.0).round() as u32)
}

fn build_multicolor_svg_image(raw_svg: &[u8], color_hex: u32) -> Arc<Image> {
    let resolved_bytes = match std::str::from_utf8(raw_svg) {
        Ok(svg_str) if svg_str.contains("currentColor") => {
            let hex = format!("#{:06X}", color_hex & 0x00FF_FFFF);
            svg_str.replace("currentColor", &hex).into_bytes()
        }
        _ => raw_svg.to_vec(),
    };
    Arc::new(Image::from_bytes(ImageFormat::Svg, resolved_bytes))
}

fn cached_multicolor_svg_image(asset_name: &str, raw_svg: &[u8], color_hex: u32) -> Arc<Image> {
    static CACHE: OnceLock<Mutex<HashMap<(String, u32), Arc<Image>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (asset_name.to_string(), color_hex);
    if let Ok(guard) = cache.lock()
        && let Some(found) = guard.get(&key)
    {
        return found.clone();
    }
    let image = build_multicolor_svg_image(raw_svg, color_hex);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, image.clone());
    }
    image
}

/// Renders an icon through GPUI: multi-color/duotone Fluent icons use full-color RGBA `img()`
/// rendering (matching the Web UI Studio), while monochrome icons use GPUI's tinted `svg()`.
pub(crate) fn fluent_svg(asset_name: &str, size_px: f32, color: Hsla) -> AnyElement {
    if let Some(raw_svg) = crate::theme::icons::resolve_multicolor(asset_name) {
        let image = cached_multicolor_svg_image(asset_name, raw_svg, hsla_to_rgb_hex(color));
        return img(image)
            .size(px(size_px))
            .object_fit(ObjectFit::Contain)
            .into_any_element();
    }
    let path: SharedString = format!("icons/material/{asset_name}.svg").into();
    svg()
        .path(path)
        .size(px(size_px))
        .text_color(color)
        .into_any_element()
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
