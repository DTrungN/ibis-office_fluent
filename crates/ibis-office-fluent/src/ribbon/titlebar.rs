//! 40px Microsoft 365 Windows 11 Titlebar with App Badge, Quick Access Toolbar (QAT),
//! document title + dirty indicator, centered `Tell Me (Alt+Q)` pill, and Fluent window controls.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::h_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::contract::{AppKind, ChromeSnapshot};
use crate::ribbon::layout::{TELL_ME_RADIUS, TITLEBAR_HEIGHT};
use crate::ribbon::{ChromeCallbacks, WindowControl, fluent_svg, track_bounds};
use crate::theme::FluentPalette;

fn app_badge_letter(app: AppKind) -> &'static str {
    match app {
        AppKind::Word => "W",
        AppKind::Excel => "X",
        AppKind::PowerPoint => "P",
        AppKind::Pdf => "PDF",
        AppKind::Diagram => "D",
        AppKind::Start => "O",
    }
}

fn app_badge_layout(label: &str) -> (f32, f32) {
    if label.len() > 1 {
        (10.0, 5.0)
    } else {
        (12.0, 0.0)
    }
}

fn qat_button(
    id: &'static str,
    svg_name: &'static str,
    cmd_id: &'static str,
    enabled: bool,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let hover_bg = rgb(palette.header_hover());
    let icon_color: Hsla = rgb(palette.header_fg()).into();
    let on_cmd = callbacks.on_command.clone();

    div()
        .id(id)
        .w(px(28.0))
        .h(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(palette.radius_control))
        .when(!enabled, |d| d.opacity(0.45))
        .when(enabled, |d| {
            d.cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_click(move |_, window, cx| on_cmd(cmd_id, window, cx))
        })
        .child(fluent_svg(svg_name, 15.0, icon_color))
        .into_any_element()
}

fn window_control_btn(
    id: &'static str,
    glyph: &'static str,
    control: WindowControl,
    is_close: bool,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let on_ctrl = callbacks.on_window_control.clone();
    let hover_bg = if is_close {
        rgb(0xC42B1C)
    } else {
        rgb(palette.header_hover())
    };
    let text_color = rgb(palette.header_fg());
    let hover_text = if is_close {
        rgb(0xFFFFFF)
    } else {
        text_color
    };

    div()
        .id(id)
        .w(px(46.0))
        .h(px(TITLEBAR_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .text_color(text_color)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_text))
        .on_click(move |_, window, cx| on_ctrl(control, window, cx))
        .child(glyph)
        .into_any_element()
}

/// Renders the 40px Microsoft 365 Windows 11 Colored Titlebar.
pub fn render_titlebar(
    snapshot: &ChromeSnapshot,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let on_tell_me = callbacks.on_tell_me.clone();
    let title_text = if snapshot.title.is_empty() {
        "Untitled".to_string()
    } else {
        snapshot.title.clone()
    };

    let header_bg = rgb(palette.header_bg());
    let header_hover = rgb(palette.header_hover());
    let search_bg = rgb(palette.header_search_bg());
    let search_fg = rgb(palette.header_search_fg());
    let search_icon: Hsla = search_fg.into();
    let badge_label = app_badge_letter(snapshot.app);
    let (badge_text_size, badge_pad_x) = app_badge_layout(badge_label);
    let tell_me_bounds = Rc::new(Cell::new(Bounds::default()));
    let tell_me_anchor = callbacks.popup_anchor.clone();

    h_flex()
        .id("fluent-titlebar")
        .w_full()
        .h(px(TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .pl(px(10.0))
        .bg(header_bg)
        .items_center()
        .justify_between()
        .gap(px(8.0))
        // Left: App Badge + QAT (Save, Undo, Redo) + Document Title
        .child(
            h_flex()
                .items_center()
                .gap(px(4.0))
                .flex_shrink_0()
                .child(
                    div()
                        .min_w(px(22.0))
                        .h(px(22.0))
                        .px(px(badge_pad_x))
                        .mr(px(2.0))
                        .rounded(px(4.0))
                        .bg(rgb(palette.accent))
                        .text_color(rgb(palette.accent_foreground))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(badge_text_size))
                        .font_weight(FontWeight::BOLD)
                        .child(badge_label),
                )
                .child(qat_button(
                    "fluent-qat-save",
                    "save",
                    "file.save",
                    !snapshot.read_only,
                    palette,
                    callbacks,
                ))
                .child(qat_button(
                    "fluent-qat-undo",
                    "undo",
                    "edit.undo",
                    snapshot.can_undo,
                    palette,
                    callbacks,
                ))
                .child(qat_button(
                    "fluent-qat-redo",
                    "redo",
                    "edit.redo",
                    snapshot.can_redo,
                    palette,
                    callbacks,
                ))
                .child(div().w(px(1.0)).h(px(16.0)).mx(px(4.0)).bg(header_hover))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(5.0))
                        .max_w(px(260.0))
                        .overflow_hidden()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(palette.header_fg()))
                                .truncate()
                                .child(title_text),
                        )
                        .when(snapshot.dirty, |d| {
                            d.child(
                                div()
                                    .w(px(6.0))
                                    .h(px(6.0))
                                    .rounded_full()
                                    .bg(rgb(palette.header_fg())),
                            )
                        }),
                ),
        )
        // Center: Tell Me (Alt+Q) search pill (4px radius)
        .child(
            div()
                .id("fluent-tell-me")
                .relative()
                .flex_1()
                .max_w(px(420.0))
                .min_w(px(140.0))
                .h(px(26.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .bg(search_bg)
                .border_1()
                .border_color(rgb(palette.border))
                .rounded(px(TELL_ME_RADIUS))
                .cursor_pointer()
                .hover(move |s| s.opacity(0.92))
                .on_click({
                    let bounds_slot = tell_me_bounds.clone();
                    move |_, window, cx| {
                        tell_me_anchor.set(Some(bounds_slot.get()));
                        on_tell_me(window, cx);
                    }
                })
                .child(track_bounds(tell_me_bounds))
                .child(fluent_svg("search", 14.0, search_icon))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(search_fg)
                        .truncate()
                        .child("Search (Alt+Q)"),
                ),
        )
        // Right: Windows Fluent window controls
        .child(
            h_flex()
                .items_center()
                .flex_shrink_0()
                .child(window_control_btn(
                    "fluent-win-min",
                    "—",
                    WindowControl::Minimize,
                    false,
                    palette,
                    callbacks,
                ))
                .child(window_control_btn(
                    "fluent-win-max",
                    "□",
                    WindowControl::MaximizeOrRestore,
                    false,
                    palette,
                    callbacks,
                ))
                .child(window_control_btn(
                    "fluent-win-close",
                    "✕",
                    WindowControl::Close,
                    true,
                    palette,
                    callbacks,
                )),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{AppKind, app_badge_layout, app_badge_letter};

    #[test]
    fn app_badge_layout_adapts_for_multi_char_pdf_label() {
        for app in [
            AppKind::Word,
            AppKind::Excel,
            AppKind::PowerPoint,
            AppKind::Diagram,
            AppKind::Start,
        ] {
            let label = app_badge_letter(app);
            assert_eq!(label.len(), 1);
            assert_eq!(app_badge_layout(label), (12.0, 0.0));
        }

        let pdf_label = app_badge_letter(AppKind::Pdf);
        assert_eq!(pdf_label, "PDF");
        assert_eq!(app_badge_layout(pdf_label), (10.0, 5.0));
    }
}
