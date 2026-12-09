//! Full-window Microsoft 365 Backstage `File` overlay with app-accent left navigation rail
//! and AGPL-3.0 / `NOTICE` compliant `About` view (`"Powered by ibisOffice"`).

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::FluentState;
use crate::contract::{AppKind, ChromeSnapshot};
use crate::ribbon::layout::{BACKSTAGE_ATTRIBUTION_TEXT, BACKSTAGE_ATTRIBUTION_URL};
use crate::ribbon::{BackstageSection, ChromeCallbacks, fluent_svg};
use crate::theme::FluentPalette;

fn app_display_name(app: AppKind) -> &'static str {
    match app {
        AppKind::Word => "Document Writer (Fluent)",
        AppKind::Excel => "Spreadsheet Editor (Fluent)",
        AppKind::PowerPoint => "Presentation Studio (Fluent)",
        AppKind::Pdf => "PDF Viewer (Fluent)",
        AppKind::Diagram => "Diagram Editor (Fluent)",
        AppKind::Start => "Office Suite (Fluent)",
    }
}

fn nav_button(
    id: &'static str,
    label: &'static str,
    section: BackstageSection,
    active: bool,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let on_select = callbacks.on_select_backstage_section.clone();
    let hover_bg = rgb(palette.accent_hover);
    let active_bg = rgb(palette.accent_active);

    div()
        .id(id)
        .w_full()
        .h(px(38.0))
        .px(px(18.0))
        .flex()
        .items_center()
        .text_size(px(13.0))
        .text_color(rgb(palette.accent_foreground))
        .when(active, |d| d.bg(active_bg).font_weight(FontWeight::SEMIBOLD))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(move |_, window, cx| on_select(section, window, cx))
        .child(label)
        .into_any_element()
}

fn action_card(
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    svg_name: &'static str,
    cmd_id: &'static str,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let on_cmd = callbacks.on_command.clone();
    let on_close = callbacks.on_toggle_backstage.clone();
    let hover_bg = rgb(palette.hover);
    let icon_color: Hsla = rgb(palette.accent).into();

    h_flex()
        .id(id)
        .w(px(260.0))
        .p(px(14.0))
        .gap(px(12.0))
        .items_center()
        .bg(rgb(palette.card))
        .border_1()
        .border_color(rgb(palette.border))
        .rounded(px(palette.radius_card))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(move |_, window, cx| {
            on_close(false, window, cx);
            on_cmd(cmd_id, window, cx);
        })
        .child(fluent_svg(svg_name, 22.0, icon_color))
        .child(
            v_flex()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette.text_primary))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(palette.text_secondary))
                        .child(subtitle),
                ),
        )
        .into_any_element()
}

/// Renders the full-window Microsoft 365 Backstage `File` overlay.
pub fn render_backstage(
    snapshot: &ChromeSnapshot,
    state: &FluentState,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let on_close = callbacks.on_toggle_backstage.clone();
    let on_open_about = callbacks.on_open_about.clone();
    let hover_accent = rgb(palette.accent_hover);
    let accent_fg: Hsla = rgb(palette.accent_foreground).into();
    let section = state.backstage_section;

    let content_pane = match section {
        BackstageSection::Home => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.text_primary))
                    .child("Home"),
            )
            .child(
                h_flex()
                    .gap(px(12.0))
                    .flex_wrap()
                    .child(action_card(
                        "bs-new-word",
                        "New Document",
                        "Blank Word document (.docx)",
                        "description",
                        "file.new.document",
                        palette,
                        callbacks,
                    ))
                    .child(action_card(
                        "bs-new-excel",
                        "New Workbook",
                        "Blank Excel workbook (.xlsx)",
                        "grid_on",
                        "file.new.workbook",
                        palette,
                        callbacks,
                    ))
                    .child(action_card(
                        "bs-new-ppt",
                        "New Presentation",
                        "Blank PowerPoint deck (.pptx)",
                        "slideshow",
                        "file.new.presentation",
                        palette,
                        callbacks,
                    )),
            ),
        BackstageSection::New => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("New"),
            )
            .child(
                h_flex()
                    .gap(px(12.0))
                    .flex_wrap()
                    .child(action_card(
                        "bs-tab-new-word",
                        "Blank Document",
                        "Create a new .docx document",
                        "note_add",
                        "file.new.document",
                        palette,
                        callbacks,
                    ))
                    .child(action_card(
                        "bs-tab-new-excel",
                        "Blank Workbook",
                        "Create a new .xlsx workbook",
                        "table_chart",
                        "file.new.workbook",
                        palette,
                        callbacks,
                    ))
                    .child(action_card(
                        "bs-tab-new-ppt",
                        "Blank Presentation",
                        "Create a new .pptx presentation",
                        "add_to_photos",
                        "file.new.presentation",
                        palette,
                        callbacks,
                    )),
            ),
        BackstageSection::Open => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Open"),
            )
            .child(action_card(
                "bs-open-file",
                "Browse Files...",
                "Open a local document, workbook, or presentation",
                "folder_open",
                "file.open",
                palette,
                callbacks,
            )),
        BackstageSection::Info => v_flex()
            .gap(px(14.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Info"),
            )
            .child(
                div()
                    .p(px(14.0))
                    .bg(rgb(palette.card))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .rounded(px(palette.radius_card))
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(div().text_size(px(13.0)).child(format!(
                                "Document: {}",
                                if snapshot.title.is_empty() {
                                    "Untitled"
                                } else {
                                    &snapshot.title
                                }
                            )))
                            .child(div().text_size(px(12.0)).text_color(rgb(palette.text_secondary)).child(format!(
                                "Status: {}",
                                if snapshot.dirty {
                                    "Unsaved changes"
                                } else {
                                    "Saved"
                                }
                            ))),
                    ),
            )
            .child(action_card(
                "bs-info-protect",
                "Protect Document",
                "Configure document protection and permissions",
                "info",
                "file.protect",
                palette,
                callbacks,
            )),
        BackstageSection::Save => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Save"),
            )
            .child(action_card(
                "bs-do-save",
                "Save Current File",
                "Save changes to the active document (Ctrl+S)",
                "save",
                "file.save",
                palette,
                callbacks,
            )),
        BackstageSection::SaveAs => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Save As (F12)"),
            )
            .child(action_card(
                "bs-do-save-as",
                "Save As...",
                "Choose a new filename or folder (F12)",
                "save_as",
                "file.save-as",
                palette,
                callbacks,
            )),
        BackstageSection::Print => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Print"),
            )
            .child(action_card(
                "bs-do-print",
                "Print Document",
                "Open print preview and printer settings (Ctrl+P)",
                "print",
                "file.print",
                palette,
                callbacks,
            )),
        BackstageSection::Export => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Export"),
            )
            .child(action_card(
                "bs-export-pdf",
                "Create PDF Document",
                "Export the current file as a PDF",
                "picture_as_pdf",
                "file.export.pdf",
                palette,
                callbacks,
            )),
        BackstageSection::Options => v_flex()
            .gap(px(16.0))
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Options"),
            )
            .child(action_card(
                "bs-open-options",
                "Application Settings",
                "Open language, theme, and editor preferences",
                "settings",
                "tools.settings",
                palette,
                callbacks,
            )),
        BackstageSection::About => {
            let hover_btn = rgb(palette.hover);
            v_flex()
                .gap(px(14.0))
                .child(
                    div()
                        .text_size(px(22.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("About"),
                )
                .child(
                    v_flex()
                        .max_w(px(520.0))
                        .p(px(18.0))
                        .gap(px(8.0))
                        .bg(rgb(palette.card))
                        .border_1()
                        .border_color(rgb(palette.border))
                        .rounded(px(palette.radius_card))
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette.text_primary))
                                .child(app_display_name(snapshot.app)),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(rgb(palette.text_secondary))
                                .child(format!("Version {}", snapshot.version)),
                        )
                        .child(div().h(px(1.0)).w_full().bg(rgb(palette.divider)))
                        .child(
                            div()
                                .id("backstage-about-powered")
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette.text_primary))
                                .child(BACKSTAGE_ATTRIBUTION_TEXT),
                        )
                        .child(
                            div()
                                .id("backstage-about-url")
                                .text_size(px(12.0))
                                .text_color(rgb(palette.accent))
                                .child(BACKSTAGE_ATTRIBUTION_URL),
                        )
                        .child(
                            div()
                                .id("backstage-open-about-dialog")
                                .mt(px(6.0))
                                .px(px(12.0))
                                .py(px(6.0))
                                .w(px(180.0))
                                .rounded(px(palette.radius_control))
                                .border_1()
                                .border_color(rgb(palette.border))
                                .text_size(px(12.0))
                                .text_color(rgb(palette.text_primary))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover_btn))
                                .on_click(move |_, window, cx| on_open_about(window, cx))
                                .child("License & Credits..."),
                        ),
                )
        }
    };

    h_flex()
        .id("fluent-backstage-overlay")
        .absolute()
        .inset_0()
        .bg(rgb(palette.canvas))
        .text_color(rgb(palette.text_primary))
        // Left navigation rail in app accent
        .child(
            v_flex()
                .w(px(196.0))
                .h_full()
                .flex_shrink_0()
                .py(px(12.0))
                .bg(rgb(palette.accent))
                .child(
                    div()
                        .id("fluent-backstage-back")
                        .mx(px(14.0))
                        .mb(px(12.0))
                        .w(px(34.0))
                        .h(px(34.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_accent))
                        .on_click(move |_, window, cx| on_close(false, window, cx))
                        .child(fluent_svg("chevron_left", 20.0, accent_fg)),
                )
                .child(nav_button(
                    "bs-nav-home",
                    "Home",
                    BackstageSection::Home,
                    section == BackstageSection::Home,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-new",
                    "New",
                    BackstageSection::New,
                    section == BackstageSection::New,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-open",
                    "Open",
                    BackstageSection::Open,
                    section == BackstageSection::Open,
                    palette,
                    callbacks,
                ))
                .child(
                    div()
                        .my(px(8.0))
                        .mx(px(16.0))
                        .h(px(1.0))
                        .bg(rgb(palette.accent_hover)),
                )
                .child(nav_button(
                    "bs-nav-info",
                    "Info",
                    BackstageSection::Info,
                    section == BackstageSection::Info,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-save",
                    "Save",
                    BackstageSection::Save,
                    section == BackstageSection::Save,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-save-as",
                    "Save As (F12)",
                    BackstageSection::SaveAs,
                    section == BackstageSection::SaveAs,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-print",
                    "Print",
                    BackstageSection::Print,
                    section == BackstageSection::Print,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-export",
                    "Export",
                    BackstageSection::Export,
                    section == BackstageSection::Export,
                    palette,
                    callbacks,
                ))
                .child(div().flex_1())
                .child(nav_button(
                    "bs-nav-options",
                    "Options",
                    BackstageSection::Options,
                    section == BackstageSection::Options,
                    palette,
                    callbacks,
                ))
                .child(nav_button(
                    "bs-nav-about",
                    "About",
                    BackstageSection::About,
                    section == BackstageSection::About,
                    palette,
                    callbacks,
                )),
        )
        // Right content pane
        .child(
            div()
                .flex_1()
                .h_full()
                .p(px(28.0))
                .bg(rgb(palette.canvas))
                .child(content_pane),
        )
        .into_any_element()
}
