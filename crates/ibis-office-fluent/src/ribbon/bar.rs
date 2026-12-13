//! 32px Microsoft 365 Ribbon Tab Strip and 94px Classic / 44px Simplified Floating Ribbon Card
//! with 3-tier responsive collapse, Live Preview Gallery, Dialog Launchers (`⬊`), and Alt KeyTips badges.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::FluentState;
use crate::contract::{
    AppKind, ChromeSnapshot, CommandEntry, RibbonControlKind, RibbonControlSpec, RibbonGroupSpec,
    RibbonLayoutSpec, RibbonTabSpec,
};
use crate::keymap::keytips::{KeyTipBadge, KeyTipsState};
use crate::ribbon::layout::{
    CLASSIC_RIBBON_CARD_HEIGHT, RIBBON_CARD_OUTER_PAD_BOTTOM, RIBBON_CARD_OUTER_PAD_X,
    RIBBON_CARD_RADIUS, RibbonDensity, RibbonMode, SIMPLIFIED_RIBBON_CARD_HEIGHT,
    TAB_ACTIVE_UNDERLINE_HEIGHT, TAB_STRIP_HEIGHT, density_for_width, visible_tabs,
};
use crate::ribbon::{ChromeCallbacks, fluent_svg, track_bounds};
use crate::theme::FluentPalette;

fn keytip_badge_el(text: &str) -> AnyElement {
    div()
        .px(px(4.0))
        .py(px(1.0))
        .rounded(px(3.0))
        .bg(rgb(0x1F1F1F))
        .border_1()
        .border_color(rgb(0x4A4A4A))
        .text_color(rgb(0xFFFFFF))
        .text_size(px(10.0))
        .font_weight(FontWeight::BOLD)
        .child(text.to_string())
        .into_any_element()
}

fn find_command<'a>(
    commands: &'a HashMap<&'a str, &'a CommandEntry>,
    command_id: &str,
) -> Option<&'a CommandEntry> {
    commands.get(command_id).copied()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GalleryPreviewTile {
    sample: &'static str,
    name: &'static str,
    is_bold: bool,
    bg: u32,
    sample_fg: u32,
    label_fg: u32,
    preserve_bg_on_hover: bool,
    command_id: Option<&'static str>,
}

fn gallery_preview_tiles(app: AppKind, palette: &FluentPalette) -> Vec<GalleryPreviewTile> {
    match app {
        AppKind::Word => {
            let heading2_fg = if palette.dark {
                palette.accent_hover
            } else {
                0x2F5496
            };
            vec![
                GalleryPreviewTile {
                    sample: "AaBbCc",
                    name: "Normal",
                    is_bold: false,
                    bg: palette.card,
                    sample_fg: palette.text_primary,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
                GalleryPreviewTile {
                    sample: "AaBbCc",
                    name: "Heading 1",
                    is_bold: true,
                    bg: palette.card,
                    sample_fg: palette.accent,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
                GalleryPreviewTile {
                    sample: "AaBbCc",
                    name: "Heading 2",
                    is_bold: true,
                    bg: palette.card,
                    sample_fg: heading2_fg,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
                GalleryPreviewTile {
                    sample: "AaBbCc",
                    name: "Title",
                    is_bold: true,
                    bg: palette.card,
                    sample_fg: palette.text_primary,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
            ]
        }
        AppKind::Excel => vec![
            GalleryPreviewTile {
                sample: "Normal",
                name: "Normal",
                is_bold: false,
                bg: palette.card,
                sample_fg: palette.text_primary,
                label_fg: palette.text_secondary,
                preserve_bg_on_hover: false,
                command_id: Some("xlsx.cell-style.normal"),
            },
            GalleryPreviewTile {
                sample: "Bad",
                name: "Bad",
                is_bold: false,
                bg: 0xFFC7CE,
                sample_fg: 0x9C0006,
                label_fg: 0x7A0005,
                preserve_bg_on_hover: true,
                command_id: Some("xlsx.cell-style.bad"),
            },
            GalleryPreviewTile {
                sample: "Good",
                name: "Good",
                is_bold: false,
                bg: 0xC6EFCE,
                sample_fg: 0x006100,
                label_fg: 0x004D00,
                preserve_bg_on_hover: true,
                command_id: Some("xlsx.cell-style.good"),
            },
        ],
        _ => {
            let title_fg = if palette.dark {
                palette.accent_hover
            } else {
                palette.accent
            };
            vec![
                GalleryPreviewTile {
                    sample: "Title",
                    name: "Title Slide",
                    is_bold: true,
                    bg: palette.card,
                    sample_fg: title_fg,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
                GalleryPreviewTile {
                    sample: "Content",
                    name: "Title & Content",
                    is_bold: false,
                    bg: palette.card,
                    sample_fg: palette.text_primary,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
                GalleryPreviewTile {
                    sample: "2 Col",
                    name: "Two Content",
                    is_bold: false,
                    bg: palette.card,
                    sample_fg: palette.text_secondary,
                    label_fg: palette.text_secondary,
                    preserve_bg_on_hover: false,
                    command_id: None,
                },
            ]
        }
    }
}

fn render_gallery_strip(
    ctrl: &RibbonControlSpec,
    app: AppKind,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
    badge: Option<&str>,
) -> AnyElement {
    let cmd_id = ctrl.command_id.clone();
    let hover_bg = rgb(palette.hover);
    let border_col = rgb(palette.border);
    let accent_border = rgb(palette.accent);
    let tile_width = if app == AppKind::Excel { 48.0 } else { 62.0 };
    let tiles = gallery_preview_tiles(app, palette);
    let gallery_bounds = Rc::new(Cell::new(Bounds::default()));

    h_flex()
        .id(SharedString::from(format!("fluent-gallery-{}", ctrl.command_id)))
        .relative()
        .h(px(60.0))
        .pl(px(4.0))
        .py(px(4.0))
        .gap(px(3.0))
        .items_center()
        .bg(rgb(palette.toolbar))
        .border_1()
        .border_color(border_col)
        .rounded(px(palette.radius_card))
        .child(track_bounds(gallery_bounds.clone()))
        .children(tiles.into_iter().enumerate().map(|(idx, tile)| {
            let on_cmd = callbacks.on_command.clone();
            let anchor = callbacks.popup_anchor.clone();
            let bounds_slot = gallery_bounds.clone();
            let target_cmd = tile
                .command_id
                .map(str::to_string)
                .unwrap_or_else(|| cmd_id.clone());

            v_flex()
                .id(SharedString::from(format!(
                    "fluent-gallery-tile-{}-{idx}",
                    ctrl.command_id
                )))
                .w(px(tile_width))
                .h(px(50.0))
                .px(px(4.0))
                .py(px(3.0))
                .items_center()
                .justify_between()
                .bg(rgb(tile.bg))
                .border_1()
                .border_color(border_col)
                .rounded(px(palette.radius_control))
                .cursor_pointer()
                .when(tile.preserve_bg_on_hover, |d| {
                    d.hover(move |s| s.border_color(accent_border))
                })
                .when(!tile.preserve_bg_on_hover, |d| {
                    d.hover(move |s| s.bg(hover_bg).border_color(accent_border))
                })
                .on_click(move |_, window, cx| {
                    anchor.set(Some(bounds_slot.get()));
                    on_cmd(&target_cmd, window, cx);
                })
                .child(
                    div()
                        .text_size(px(12.0))
                        .when(tile.is_bold, |d| d.font_weight(FontWeight::BOLD))
                        .text_color(rgb(tile.sample_fg))
                        .truncate()
                        .child(tile.sample),
                )
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(rgb(tile.label_fg))
                        .truncate()
                        .child(tile.name),
                )
        }))
        .child({
            let on_cmd = callbacks.on_command.clone();
            let anchor = callbacks.popup_anchor.clone();
            let bounds_slot = gallery_bounds;
            let more_cmd = cmd_id;

            v_flex()
                .id(SharedString::from(format!(
                    "fluent-gallery-more-{}",
                    ctrl.command_id
                )))
                .w(px(14.0))
                .h_full()
                .border_l_1()
                .border_color(border_col)
                .items_center()
                .justify_around()
                .text_size(px(7.0))
                .text_color(rgb(palette.text_secondary))
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_click(move |_, window, cx| {
                    anchor.set(Some(bounds_slot.get()));
                    on_cmd(&more_cmd, window, cx);
                })
                .child("▲")
                .child("▼")
                .child("⤓")
        })
        .when_some(badge, |d, tip| {
            d.child(div().absolute().top(px(2.0)).right(px(2.0)).child(keytip_badge_el(tip)))
        })
        .into_any_element()
}

struct ControlRenderCtx<'a> {
    app: AppKind,
    density: RibbonDensity,
    simplified: bool,
    show_small_labels: bool,
    compact_row_height: f32,
    commands: &'a HashMap<&'a str, &'a CommandEntry>,
    palette: &'a FluentPalette,
    callbacks: &'a ChromeCallbacks,
}

fn is_icon_only_in_classic(cmd_id: &str) -> bool {
    matches!(
        cmd_id,
        "bold"
            | "italic"
            | "underline"
            | "strikethrough"
            | "clear-format"
            | "bullets"
            | "numbered"
            | "indent-less"
            | "indent-more"
            | "borders"
            | "fill"
            | "text-color"
            | "highlight"
            | "line-spacing"
            | "align-left"
            | "align-center"
            | "align-right"
            | "align-justify"
    )
}

fn render_control(
    ctrl: &RibbonControlSpec,
    badge: Option<&str>,
    ctx: &ControlRenderCtx<'_>,
) -> AnyElement {
    let ControlRenderCtx {
        app,
        density,
        simplified,
        show_small_labels,
        compact_row_height,
        commands,
        palette,
        callbacks,
    } = *ctx;

    if ctrl.kind == RibbonControlKind::Separator {
        return div()
            .w(px(1.0))
            .h(px(if simplified { 20.0 } else { 44.0 }))
            .bg(rgb(palette.divider))
            .into_any_element();
    }

    if ctrl.kind == RibbonControlKind::Gallery && !simplified && density == RibbonDensity::Expanded {
        return render_gallery_strip(ctrl, app, palette, callbacks, badge);
    }

    let entry = find_command(commands, &ctrl.command_id);
    let enabled = entry.map(|e| e.enabled).unwrap_or(true);
    let checked = entry.map(|e| e.checked).unwrap_or(false);
    let color_bar = entry.and_then(|e| e.color_bar);
    let label = ctrl
        .label
        .as_deref()
        .or_else(|| entry.map(|e| e.label.as_str()))
        .unwrap_or(&ctrl.command_id)
        .to_string();

    if ctrl.kind == RibbonControlKind::ComboBox {
        let display_val = entry
            .and_then(|e| e.value_text.as_deref())
            .or(ctrl.display_text.as_deref())
            .unwrap_or(&label)
            .to_string();
        let box_width = ctrl.width.unwrap_or(110) as f32;
        let box_height = compact_row_height.min(24.0);
        let cmd_id = ctrl.command_id.clone();
        let on_cmd = callbacks.on_command.clone();
        let hover_bg = rgb(palette.toolbar);
        let ctrl_bounds = Rc::new(Cell::new(Bounds::default()));
        let anchor = callbacks.popup_anchor.clone();

        return h_flex()
            .id(SharedString::from(format!("fluent-combo-{}", ctrl.command_id)))
            .relative()
            .w(px(box_width))
            .h(px(box_height))
            .px(px(6.0))
            .items_center()
            .justify_between()
            .gap(px(4.0))
            .bg(rgb(palette.card))
            .border_1()
            .border_color(rgb(palette.border))
            .rounded(px(palette.radius_control))
            .when(!enabled, |d| d.opacity(0.42))
            .when(enabled, |d| {
                let bounds_slot = ctrl_bounds.clone();
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_, window, cx| {
                        anchor.set(Some(bounds_slot.get()));
                        on_cmd(&cmd_id, window, cx);
                    })
            })
            .child(track_bounds(ctrl_bounds))
            .child(
                div()
                    .flex_1()
                    .text_size(px(11.0))
                    .text_color(rgb(palette.text_primary))
                    .truncate()
                    .child(display_val),
            )
            .child(
                div()
                    .text_size(px(8.0))
                    .text_color(rgb(palette.text_secondary))
                    .child("▾"),
            )
            .when_some(badge, |d, tip| {
                d.child(div().absolute().top(px(-4.0)).right(px(-2.0)).child(keytip_badge_el(tip)))
            })
            .into_any_element();
    }
    let svg_name = ctrl
        .icon
        .as_deref()
        .or_else(|| entry.and_then(|e| e.icon.as_deref()))
        .unwrap_or("style");

    let hover_bg = rgb(palette.hover);
    let active_bg = rgb(palette.selection_bg);
    let icon_color: Hsla = if checked {
        rgb(palette.accent).into()
    } else {
        rgb(palette.icon).into()
    };
    let text_color = rgb(palette.text_primary);
    let cmd_id = ctrl.command_id.clone();
    let on_cmd = callbacks.on_command.clone();
    let has_dropdown = matches!(
        ctrl.kind,
        RibbonControlKind::SplitButton | RibbonControlKind::Dropdown
    );

    let is_large = !simplified
        && density == RibbonDensity::Expanded
        && (ctrl.kind == RibbonControlKind::LargeButton
            || (ctrl.kind == RibbonControlKind::SplitButton && ctrl.command_id == "edit.paste"));

    let ctrl_bounds = Rc::new(Cell::new(Bounds::default()));
    let anchor = callbacks.popup_anchor.clone();

    if is_large {
        v_flex()
            .id(SharedString::from(format!("fluent-ctrl-{}", ctrl.command_id)))
            .relative()
            .min_w(px(40.0))
            .h(px(62.0))
            .px(px(3.0))
            .py(px(3.0))
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .rounded(px(palette.radius_control))
            .when(checked, |d| d.bg(active_bg))
            .when(!enabled, |d| d.opacity(0.42))
            .when(enabled, |d| {
                let bounds_slot = ctrl_bounds.clone();
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_, window, cx| {
                        anchor.set(Some(bounds_slot.get()));
                        on_cmd(&cmd_id, window, cx);
                    })
            })
            .child(track_bounds(ctrl_bounds))
            .child(fluent_svg(svg_name, 22.0, icon_color))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(text_color)
                            .truncate()
                            .max_w(px(62.0))
                            .child(label),
                    )
                    .when(has_dropdown, |d| {
                        d.child(
                            div()
                                .text_size(px(9.0))
                                .text_color(rgb(palette.text_secondary))
                                .child("▾"),
                        )
                    }),
            )
            .when_some(badge, |d, tip| {
                d.child(div().absolute().bottom(px(1.0)).right(px(1.0)).child(keytip_badge_el(tip)))
            })
            .into_any_element()
    } else {
        let show_label = if !simplified && density == RibbonDensity::Expanded {
            ctrl.show_label
                .unwrap_or_else(|| show_small_labels || !is_icon_only_in_classic(&ctrl.command_id))
        } else {
            false
        };
        let show_color_bar = color_bar
            .filter(|_| matches!(ctrl.command_id.as_str(), "fill" | "text-color" | "highlight"));
        let icon_el = match show_color_bar {
            Some(c_bar) => div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .child(fluent_svg(svg_name, 15.0, icon_color))
                .child(
                    div()
                        .absolute()
                        .bottom(px(-2.0))
                        .left(px(1.0))
                        .right(px(1.0))
                        .h(px(3.0))
                        .rounded(px(1.0))
                        .bg(rgb(c_bar)),
                )
                .into_any_element(),
            None => fluent_svg(svg_name, 15.0, icon_color).into_any_element(),
        };

        h_flex()
            .id(SharedString::from(format!("fluent-ctrl-{}", ctrl.command_id)))
            .relative()
            .h(px(compact_row_height))
            .px(px(if show_label { 4.0 } else { 3.0 }))
            .items_center()
            .gap(px(2.0))
            .rounded(px(palette.radius_control))
            .when(checked, |d| d.bg(active_bg))
            .when(!enabled, |d| d.opacity(0.42))
            .when(enabled, |d| {
                let bounds_slot = ctrl_bounds.clone();
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_, window, cx| {
                        anchor.set(Some(bounds_slot.get()));
                        on_cmd(&cmd_id, window, cx);
                    })
            })
            .child(track_bounds(ctrl_bounds))
            .child(icon_el)
            .when(show_label, |d| {
                d.child(
                    div()
                        .text_size(px(11.0))
                        .text_color(text_color)
                        .truncate()
                        .max_w(px(72.0))
                        .child(label),
                )
            })
            .when(has_dropdown, |d| {
                d.child(
                    div()
                        .text_size(px(8.0))
                        .text_color(rgb(palette.text_secondary))
                        .child("▾"),
                )
            })
            .when_some(badge, |d, tip| {
                d.child(div().absolute().top(px(-4.0)).right(px(-2.0)).child(keytip_badge_el(tip)))
            })
            .into_any_element()
    }
}

fn render_group(
    group: &RibbonGroupSpec,
    app: AppKind,
    density: RibbonDensity,
    commands: &HashMap<&str, &CommandEntry>,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
    active_badges: &[KeyTipBadge],
) -> AnyElement {
    let hover_bg = rgb(palette.hover);

    if density == RibbonDensity::CollapsedToDropdown {
        let first_cmd = group
            .controls
            .iter()
            .find(|c| c.kind != RibbonControlKind::Separator)
            .map(|c| c.command_id.clone())
            .unwrap_or_default();
        let first_svg = group
            .controls
            .iter()
            .find_map(|c| c.icon.as_deref())
            .unwrap_or("style");
        let on_cmd = callbacks.on_command.clone();
        let icon_color: Hsla = rgb(palette.icon).into();
        let grp_bounds = Rc::new(Cell::new(Bounds::default()));
        let anchor = callbacks.popup_anchor.clone();

        return v_flex()
            .id(SharedString::from(format!("fluent-grp-dd-{}", group.id)))
            .relative()
            .h(px(CLASSIC_RIBBON_CARD_HEIGHT - 12.0))
            .px(px(8.0))
            .items_center()
            .justify_center()
            .gap(px(3.0))
            .rounded(px(palette.radius_control))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click({
                let bounds_slot = grp_bounds.clone();
                move |_, window, cx| {
                    if !first_cmd.is_empty() {
                        anchor.set(Some(bounds_slot.get()));
                        on_cmd(&first_cmd, window, cx);
                    }
                }
            })
            .child(track_bounds(grp_bounds))
            .child(fluent_svg(first_svg, 20.0, icon_color))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(palette.text_primary))
                    .child(format!("{} ▾", group.label)),
            )
            .into_any_element();
    }

    // Separate primary controls (62px) and compact rows so Classic Ribbon packs cleanly in 94px.
    let mut primary_controls = Vec::new();
    let mut small_controls = Vec::new();
    for ctrl in &group.controls {
        let is_primary = ctrl.row.is_none()
            && density == RibbonDensity::Expanded
            && (ctrl.kind == RibbonControlKind::LargeButton
                || ctrl.kind == RibbonControlKind::Gallery
                || (ctrl.kind == RibbonControlKind::SplitButton
                    && ctrl.command_id == "edit.paste"));
        if is_primary {
            primary_controls.push(ctrl);
        } else {
            small_controls.push(ctrl);
        }
    }

    let badge_for = |cmd_id: &str| -> Option<&str> {
        active_badges
            .iter()
            .find(|b| b.target_id == cmd_id)
            .map(|b| b.key.as_str())
    };

    let has_explicit_rows = small_controls
        .iter()
        .any(|c| matches!(c.row, Some(1..=3)));
    let stacked_list_group = matches!(group.id.as_str(), "clipboard" | "editing");

    let mut explicit_rows: Vec<Vec<&RibbonControlSpec>> = Vec::new();
    let compact_row_height = if has_explicit_rows {
        let row1: Vec<&RibbonControlSpec> = small_controls.iter().copied().filter(|c| c.row == Some(1)).collect();
        let row2: Vec<&RibbonControlSpec> = small_controls.iter().copied().filter(|c| c.row == Some(2)).collect();
        let row3: Vec<&RibbonControlSpec> = small_controls.iter().copied().filter(|c| c.row == Some(3)).collect();
        let extra: Vec<&RibbonControlSpec> = small_controls
            .iter()
            .copied()
            .filter(|c| !matches!(c.row, Some(1..=3)))
            .collect();
        for r in [row1, row2, row3, extra] {
            if !r.is_empty() {
                explicit_rows.push(r);
            }
        }
        if explicit_rows.len() >= 3 { 20.0 } else { 26.0 }
    } else if stacked_list_group {
        20.0
    } else {
        25.0
    };

    let ctx = ControlRenderCtx {
        app,
        density,
        simplified: false,
        show_small_labels: stacked_list_group,
        compact_row_height,
        commands,
        palette,
        callbacks,
    };

    let mut controls_row = h_flex().items_center().gap(px(2.0)).flex_1();
    for ctrl in primary_controls {
        controls_row = controls_row.child(render_control(ctrl, badge_for(&ctrl.command_id), &ctx));
    }

    if !small_controls.is_empty() {
        let mut grid_col = v_flex().gap(px(3.0)).justify_center();
        if has_explicit_rows {
            for row_ctrls in explicit_rows {
                let mut sub_row = h_flex().items_center().gap(px(2.0));
                for ctrl in row_ctrls {
                    sub_row = sub_row.child(render_control(ctrl, badge_for(&ctrl.command_id), &ctx));
                }
                grid_col = grid_col.child(sub_row);
            }
        } else if stacked_list_group {
            for ctrl in small_controls {
                grid_col = grid_col.child(render_control(ctrl, badge_for(&ctrl.command_id), &ctx));
            }
        } else {
            let row_len = small_controls.len().div_ceil(2).max(1);
            for chunk in small_controls.chunks(row_len) {
                let mut sub_row = h_flex().items_center().gap(px(2.0));
                for ctrl in chunk {
                    sub_row = sub_row.child(render_control(ctrl, badge_for(&ctrl.command_id), &ctx));
                }
                grid_col = grid_col.child(sub_row);
            }
        }
        controls_row = controls_row.child(grid_col);
    }

    let launcher_el = group.dialog_launcher_command.as_ref().map(|launcher_cmd| {
        let cmd = launcher_cmd.clone();
        let on_cmd = callbacks.on_command.clone();
        div()
            .id(SharedString::from(format!("fluent-launcher-{}", group.id)))
            .w(px(16.0))
            .h(px(16.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(3.0))
            .text_size(px(10.0))
            .text_color(rgb(palette.text_secondary))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(move |_, window, cx| on_cmd(&cmd, window, cx))
            .child("⬊")
    });

    v_flex()
        .h(px(CLASSIC_RIBBON_CARD_HEIGHT - 10.0))
        .px(px(4.0))
        .justify_between()
        .child(controls_row)
        .child(
            h_flex()
                .w_full()
                .h(px(16.0))
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(
                    div()
                        .flex_1()
                        .text_center()
                        .text_size(px(11.0))
                        .text_color(rgb(palette.text_secondary))
                        .truncate()
                        .child(group.label.clone()),
                )
                .children(launcher_el),
        )
        .into_any_element()
}

/// Renders the 32px Tab Strip + Floating Ribbon Card (Classic 94px, Simplified 44px, or Collapsed).
pub fn render_ribbon(
    snapshot: &ChromeSnapshot,
    state: &FluentState,
    layout_spec: &RibbonLayoutSpec,
    palette: &FluentPalette,
    callbacks: &ChromeCallbacks,
) -> AnyElement {
    let tabs = visible_tabs(layout_spec, &snapshot.scene, &snapshot.active_contexts);
    let active_tab: Option<&RibbonTabSpec> = tabs
        .iter()
        .copied()
        .find(|t| t.id == state.active_tab)
        .or_else(|| tabs.first().copied());

    let mode = state.ribbon_mode();
    let density = density_for_width(snapshot.viewport_width);
    let active_badges = state.keytips.active_badges();
    let in_root_keytips = matches!(state.keytips.state(), KeyTipsState::Root);

    let command_map: HashMap<&str, &CommandEntry> = snapshot
        .commands
        .iter()
        .map(|c| (c.id.as_str(), c))
        .collect();

    let on_backstage = callbacks.on_toggle_backstage.clone();
    let on_simplified = callbacks.on_toggle_simplified.clone();
    let on_collapsed = callbacks.on_toggle_collapsed.clone();
    let header_bg = rgb(palette.header_bg());
    let header_hover = rgb(palette.header_hover());

    // 32px Tab Strip (colored Office header)
    let mut tab_strip = h_flex()
        .id("fluent-tab-strip")
        .w_full()
        .h(px(TAB_STRIP_HEIGHT))
        .px(px(10.0))
        .items_end()
        .justify_between()
        .bg(header_bg);

    let mut left_tabs = h_flex().items_end().gap(px(2.0));

    // `File` tab on the colored header (opens Backstage)
    let file_badge = in_root_keytips.then(|| keytip_badge_el("F"));
    left_tabs = left_tabs.child(
        div()
            .id("fluent-tab-file")
            .relative()
            .h(px(TAB_STRIP_HEIGHT - 2.0))
            .px(px(12.0))
            .mr(px(2.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_t(px(palette.radius_control))
            .text_color(rgb(palette.header_fg()))
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |s| s.bg(header_hover))
            .on_click(move |_, window, cx| on_backstage(true, window, cx))
            .child("File")
            .when_some(file_badge, |d, b| {
                d.child(div().absolute().bottom(px(-6.0)).right(px(2.0)).child(b))
            }),
    );

    for tab in &tabs {
        let is_active = active_tab.is_some_and(|a| a.id == tab.id) && mode != RibbonMode::Collapsed;
        let is_contextual = tab.contextual_scene.is_some();
        let tab_id = tab.id.clone();
        let on_select = callbacks.on_select_tab.clone();
        let tab_accent = tab.contextual_color.unwrap_or(palette.accent);
        let tab_badge = if in_root_keytips {
            tab.keytip.as_deref().map(keytip_badge_el)
        } else {
            None
        };

        left_tabs = left_tabs.child(
            div()
                .id(SharedString::from(format!("fluent-tab-{}", tab.id)))
                .relative()
                .h(px(TAB_STRIP_HEIGHT - 2.0))
                .px(px(11.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded_t(px(palette.radius_control))
                .when(is_active && palette.dark, |d| d.bg(rgb(palette.card)))
                .when(!is_active, |d| d.hover(move |s| s.bg(header_hover)))
                .on_click(move |_, window, cx| on_select(&tab_id, window, cx))
                .when(is_contextual, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(6.0))
                            .right(px(6.0))
                            .h(px(2.0))
                            .bg(rgb(tab_accent)),
                    )
                })
                .child(
                    div()
                        .text_size(px(13.0))
                        .when(is_active, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .text_color(if is_active {
                            rgb(palette.text_primary)
                        } else {
                            rgb(palette.header_fg())
                        })
                        .when(!is_active, |d| d.opacity(0.92))
                        .child(tab.label.clone()),
                )
                .when(is_active, |d| {
                    d.child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left(px(6.0))
                            .right(px(6.0))
                            .h(px(TAB_ACTIVE_UNDERLINE_HEIGHT))
                            .rounded_full()
                            .bg(rgb(tab_accent)),
                    )
                })
                .when_some(tab_badge, |d, b| {
                    d.child(div().absolute().bottom(px(-4.0)).right(px(2.0)).child(b))
                }),
        );
    }

    // Right-side Ribbon mode toggles (Simplified/Classic + Collapse Ctrl+F1)
    let mode_label = match mode {
        RibbonMode::Simplified => "Classic",
        _ => "Simplified",
    };
    let collapse_svg = if mode == RibbonMode::Collapsed {
        "expand_more"
    } else {
        "expand_less"
    };
    let icon_color: Hsla = rgb(palette.header_fg()).into();

    let right_controls = h_flex()
        .items_center()
        .pb(px(3.0))
        .gap(px(4.0))
        .child(
            div()
                .id("fluent-toggle-simplified")
                .h(px(24.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .rounded(px(palette.radius_control))
                .text_size(px(11.0))
                .text_color(rgb(palette.header_fg()))
                .opacity(0.9)
                .cursor_pointer()
                .hover(move |s| s.bg(header_hover))
                .on_click(move |_, window, cx| on_simplified(window, cx))
                .child(mode_label),
        )
        .child(
            div()
                .id("fluent-toggle-collapse")
                .w(px(24.0))
                .h(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(palette.radius_control))
                .cursor_pointer()
                .hover(move |s| s.bg(header_hover))
                .on_click(move |_, window, cx| on_collapsed(window, cx))
                .child(fluent_svg(collapse_svg, 16.0, icon_color)),
        );

    tab_strip = tab_strip.child(left_tabs).child(right_controls);

    // Floating Ribbon Card (Classic 94px / Simplified 44px / Collapsed hidden)
    let ribbon_card = match (mode, active_tab) {
        (RibbonMode::Collapsed, _) | (_, None) => None,
        (RibbonMode::Classic, Some(tab)) => {
            let mut card_inner = h_flex()
                .id("fluent-ribbon-card")
                .w_full()
                .h(px(CLASSIC_RIBBON_CARD_HEIGHT))
                .px(px(4.0))
                .py(px(4.0))
                .items_center()
                .gap(px(2.0))
                .overflow_hidden()
                .bg(rgb(palette.card))
                .border_1()
                .border_color(rgb(palette.border))
                .rounded(px(RIBBON_CARD_RADIUS));

            for (idx, group) in tab.groups.iter().enumerate() {
                if idx > 0 {
                    card_inner = card_inner.child(
                        div()
                            .w(px(1.0))
                            .h(px(CLASSIC_RIBBON_CARD_HEIGHT - 22.0))
                            .bg(rgb(palette.divider)),
                    );
                }
                card_inner = card_inner.child(render_group(
                    group,
                    snapshot.app,
                    density,
                    &command_map,
                    palette,
                    callbacks,
                    &active_badges,
                ));
            }

            Some(
                div()
                    .w_full()
                    .px(px(RIBBON_CARD_OUTER_PAD_X))
                    .pb(px(RIBBON_CARD_OUTER_PAD_BOTTOM))
                    .bg(rgb(palette.shell_canvas))
                    .child(card_inner),
            )
        }
        (RibbonMode::Simplified, Some(tab)) => {
            let mut card_inner = h_flex()
                .id("fluent-ribbon-card-simplified")
                .w_full()
                .h(px(SIMPLIFIED_RIBBON_CARD_HEIGHT))
                .px(px(8.0))
                .items_center()
                .gap(px(4.0))
                .overflow_hidden()
                .bg(rgb(palette.card))
                .border_1()
                .border_color(rgb(palette.border))
                .rounded(px(RIBBON_CARD_RADIUS));

            let simplified_ctx = ControlRenderCtx {
                app: snapshot.app,
                density,
                simplified: true,
                show_small_labels: false,
                compact_row_height: 26.0,
                commands: &command_map,
                palette,
                callbacks,
            };

            for (idx, group) in tab.groups.iter().enumerate() {
                if idx > 0 {
                    card_inner = card_inner.child(
                        div()
                            .w(px(1.0))
                            .h(px(22.0))
                            .bg(rgb(palette.divider)),
                    );
                }
                for ctrl in &group.controls {
                    let badge = active_badges
                        .iter()
                        .find(|b| b.target_id == ctrl.command_id)
                        .map(|b| b.key.as_str());
                    card_inner = card_inner.child(render_control(ctrl, badge, &simplified_ctx));
                }
            }

            Some(
                div()
                    .w_full()
                    .px(px(RIBBON_CARD_OUTER_PAD_X))
                    .pb(px(RIBBON_CARD_OUTER_PAD_BOTTOM))
                    .bg(rgb(palette.shell_canvas))
                    .child(card_inner),
            )
        }
    };

    v_flex()
        .w_full()
        .child(tab_strip)
        .children(ribbon_card)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{AppKind, FluentPalette, gallery_preview_tiles};
    use crate::theme::contrast_ratio;

    #[test]
    fn gallery_preview_tiles_meet_wcag_aa_contrast_in_light_and_dark_modes() {
        let apps = [
            AppKind::Word,
            AppKind::Excel,
            AppKind::PowerPoint,
            AppKind::Pdf,
            AppKind::Diagram,
            AppKind::Start,
        ];
        for app in apps {
            for dark in [false, true] {
                let palette = FluentPalette::for_app(app, dark);
                let tiles = gallery_preview_tiles(app, &palette);
                assert!(!tiles.is_empty());
                for tile in tiles {
                    let sample_ratio = contrast_ratio(tile.sample_fg, tile.bg);
                    assert!(
                        sample_ratio >= 4.5,
                        "{app:?} dark={dark} tile '{}' sample contrast {sample_ratio:.2} < 4.5",
                        tile.name
                    );
                    let label_ratio = contrast_ratio(tile.label_fg, tile.bg);
                    assert!(
                        label_ratio >= 4.5,
                        "{app:?} dark={dark} tile '{}' label contrast {label_ratio:.2} < 4.5",
                        tile.name
                    );
                }
            }
        }
    }
}
