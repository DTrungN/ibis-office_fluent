//! 24px Microsoft 365 Windows 11 Status Bar with 1px top border, app-specific status items,
//! View switcher buttons, and Zoom controls (`-`, percentage, `+`).

use gpui_kit::component::h_flex;
use gpui_kit::*;

use crate::contract::{AppKind, ChromeSnapshot};
use crate::ribbon::layout::STATUS_BAR_HEIGHT;
use crate::ribbon::{ChromeCallbacks, fluent_svg};
use crate::theme::FluentPalette;

fn view_switcher_items(
    app: AppKind,
) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    match app {
        AppKind::Word => &[
            ("view-print", "Print Layout", "description", "docx.print-layout"),
            ("view-web", "Web Layout", "grid_on", "docx.view.web-layout"),
            ("view-outline", "Outline", "format_list_bulleted", "docx.view.outline"),
        ],
        AppKind::Excel => &[
            ("view-normal", "Normal", "grid_on", "xlsx.normal-view"),
            ("view-page", "Page Layout", "description", "xlsx.page-layout"),
            ("view-break", "Page Break Preview", "insert_page_break", "xlsx.page-break-preview"),
        ],
        AppKind::PowerPoint => &[
            ("view-normal", "Normal", "table_chart", "pptx.view.normal"),
            ("view-sorter", "Slide Sorter", "grid_on", "pptx.view.slide-sorter"),
            ("view-show", "Slide Show", "slideshow", "pptx.slideshow.from-current"),
        ],
        _ => &[],
    }
}

/// Renders the 24px Microsoft 365 Office Status Bar.
pub fn render_status_bar(
    snapshot: &ChromeSnapshot,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let hover_bg = rgb(palette.hover);
    let on_zoom_out = callbacks.on_zoom_step.clone();
    let on_zoom_in = callbacks.on_zoom_step.clone();
    let on_zoom_reset = callbacks.on_zoom_reset.clone();
    let icon_color: Hsla = rgb(palette.text_secondary).into();

    let status_items = snapshot
        .status_texts
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|text| {
            div()
                .text_size(px(11.0))
                .text_color(rgb(palette.text_secondary))
                .child(text.clone())
        });

    let view_buttons = view_switcher_items(snapshot.app)
        .iter()
        .map(|(id, _label, svg_name, cmd)| {
            let on_cmd = callbacks.on_command.clone();
            let cmd_id = *cmd;
            div()
                .id(*id)
                .w(px(22.0))
                .h(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.0))
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_click(move |_, window, cx| on_cmd(cmd_id, window, cx))
                .child(fluent_svg(svg_name, 14.0, icon_color))
        });

    let zoom_norm = ((snapshot.zoom_percent as f32 - 25.0) / 175.0).clamp(0.0, 1.0);
    let thumb_left = (zoom_norm * 56.0).round();

    h_flex()
        .id("fluent-status-bar")
        .w_full()
        .h(px(STATUS_BAR_HEIGHT))
        .flex_shrink_0()
        .px(px(10.0))
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .bg(rgb(palette.shell_canvas))
        .border_t_1()
        .border_color(rgb(palette.border))
        // Left: App-specific status items (Page/Words, Sum/Avg/Count, Slide X of Y)
        .child(
            h_flex()
                .items_center()
                .gap(px(12.0))
                .overflow_hidden()
                .children(status_items),
        )
        // Right: View Switcher icons + Zoom slider (- [---|---] + 100%)
        .child(
            h_flex()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .child(h_flex().items_center().gap(px(2.0)).children(view_buttons))
                .child(div().w(px(1.0)).h(px(14.0)).bg(rgb(palette.divider)))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(3.0))
                        .child(
                            div()
                                .id("fluent-zoom-out")
                                .w(px(18.0))
                                .h(px(18.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.0))
                                .text_size(px(12.0))
                                .text_color(rgb(palette.text_primary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover_bg))
                                .on_click(move |_, window, cx| on_zoom_out(false, window, cx))
                                .child("−"),
                        )
                        .child(
                            div()
                                .id("fluent-zoom-slider")
                                .relative()
                                .w(px(60.0))
                                .h(px(14.0))
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .on_click({
                                    let on_zoom_reset = on_zoom_reset.clone();
                                    move |_, window, cx| on_zoom_reset(window, cx)
                                })
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(1.5))
                                        .bg(rgb(palette.divider)),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(24.0))
                                        .w(px(1.0))
                                        .h(px(6.0))
                                        .bg(rgb(palette.text_secondary)),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(thumb_left))
                                        .w(px(4.0))
                                        .h(px(10.0))
                                        .rounded(px(1.5))
                                        .bg(rgb(palette.text_secondary)),
                                ),
                        )
                        .child(
                            div()
                                .id("fluent-zoom-in")
                                .w(px(18.0))
                                .h(px(18.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.0))
                                .text_size(px(12.0))
                                .text_color(rgb(palette.text_primary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover_bg))
                                .on_click(move |_, window, cx| on_zoom_in(true, window, cx))
                                .child("+"),
                        )
                        .child(
                            div()
                                .id("fluent-zoom-percent")
                                .h(px(20.0))
                                .px(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.0))
                                .text_size(px(11.0))
                                .text_color(rgb(palette.text_primary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover_bg))
                                .on_click(move |_, window, cx| on_zoom_reset(window, cx))
                                .child(format!("{}%", snapshot.zoom_percent)),
                        ),
                ),
        )
        .into_any_element()
}
