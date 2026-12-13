// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) ibis inc.
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.
//! The ribbon: the strip under the tabs of the menu bar that shows the commands of the chosen tab, in groups with
//! their names under them, as Microsoft Office does. For the Home tab (`menu.edit`), it hosts Clipboard actions and
//! the editor's live toolbar controls grouped like Office; for other tabs, it lays out the tab's menu entries.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::chrome::{icon, listener, menu_item_base_label, tool_item, MenuEntry, MenuItem, ToolItem, BORDER, TEXT, TEXT_SECONDARY, TOOLBAR_BG};
use crate::editor::BaseEditor;
use crate::palette::rgb;

/// The height of the ribbon.
pub(crate) const RIBBON_HEIGHT: f32 = 86.;

struct Group {
    label: Option<SharedString>,
    items: Vec<MenuItem>,
}

fn collect(entries: &[MenuEntry], label: Option<SharedString>, out: &mut Vec<Group>) {
    let mut current = Group { label: label.clone(), items: Vec::new() };
    let flush = |current: &mut Group, out: &mut Vec<Group>| {
        if !current.items.is_empty() {
            out.push(Group { label: current.label.clone(), items: std::mem::take(&mut current.items) });
        }
    };
    for entry in entries {
        match entry {
            MenuEntry::Item(item) => current.items.push(item.clone()),
            MenuEntry::Tiles(items) => current.items.extend(items.iter().cloned()),
            MenuEntry::Separator => flush(&mut current, out),
            MenuEntry::Palette(_) => {}
            MenuEntry::Submenu(sub) => {
                flush(&mut current, out);
                collect(&sub.items, Some(crate::i18n::text(&sub.label)), out);
            }
        }
    }
    flush(&mut current, out);
}

fn find_item_by_id<'a>(entries: &'a [MenuEntry], id: &str) -> Option<&'a MenuItem> {
    for entry in entries {
        match entry {
            MenuEntry::Item(item) if item.id == id => return Some(item),
            MenuEntry::Submenu(sub) => {
                if let Some(found) = find_item_by_id(&sub.items, id) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn infer_toolbar_group_label(items: &[ToolItem]) -> &'static str {
    for item in items {
        let id = match item {
            ToolItem::Button(b) => b.id,
            ToolItem::Select { id, .. } => id,
            ToolItem::FontSize { .. } => "font-size",
            ToolItem::Separator => "",
        };
        if id.contains("font") || id.contains("bold") || id.contains("italic") || id.contains("underline") {
            return "Font";
        }
        if id.contains("number") || id.contains("currency") || id.contains("percent") || id.contains("decimal") {
            return "Number";
        }
        if id.contains("align") || id.contains("wrap") || id.contains("merge") || id.contains("indent") || id.contains("line-spacing") || id.contains("bullet") || id.contains("list") {
            return "Alignment";
        }
        if id.contains("style") {
            return "Styles";
        }
        if id.contains("find") || id.contains("search") || id.contains("sum") {
            return "Editing";
        }
        if id.contains("insert") || id.contains("link") || id.contains("image") || id.contains("chart") {
            return "Insert";
        }
    }
    "Format"
}

fn render_ribbon_button(
    id: SharedString,
    item: &MenuItem,
    editor: &WeakEntity<BaseEditor>,
    accent: u32,
) -> AnyElement {
    let label = menu_item_base_label(item);
    let color: Hsla = if item.disabled {
        Hsla::from(rgb(TEXT_SECONDARY)).opacity(0.45)
    } else {
        rgb(TEXT).into()
    };
    let mut button = v_flex()
        .id(id)
        .min_w(px(50.))
        .h(px(56.))
        .items_center()
        .justify_center()
        .gap(px(3.))
        .px(px(6.))
        .py(px(3.))
        .rounded(px(3.))
        .text_color(color)
        .when(item.checked, |d| d.bg(Hsla::from(rgb(accent)).opacity(0.14)))
        .child(match item.icon {
            Some(name) => icon(name, 22., color).into_any_element(),
            None => div().size(px(22.)).into_any_element(),
        })
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(13.))
                .whitespace_nowrap()
                .child(label),
        );
    if let (false, Some(handler)) = (item.disabled, item.handler.as_ref()) {
        button = button
            .cursor_pointer()
            .hover(|s| s.bg(crate::palette::shade(0.27, 0.08)))
            .on_click(listener(editor, handler));
    }
    button.into_any_element()
}

impl BaseEditor {
    /// The ribbon of the chosen tab (`None` when no tab is chosen).
    pub(crate) fn render_ribbon(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let key = self.ribbon_tab?;
        let (_, entries) = self.bar_items().into_iter().find(|(menu, _)| menu.key() == key)?;
        let editor = cx.entity().downgrade();
        let accent = crate::palette::accent();
        let mut row = h_flex().items_stretch().h_full().px(px(8.)).py(px(4.)).gap(px(4.));

        if key == "menu.edit" {
            // Home tab: Clipboard group (Paste, Cut, Copy) + live toolbar groups (Font, Alignment, Number, Styles, Editing).
            let mut clip_items = Vec::new();
            for cmd_id in ["edit.paste", "edit.cut", "edit.copy"] {
                if let Some(item) = find_item_by_id(&entries, cmd_id) {
                    clip_items.push(item.clone());
                }
            }
            if !clip_items.is_empty() {
                let mut btns = h_flex().flex_1().items_center().gap(px(2.));
                for (i, item) in clip_items.iter().enumerate() {
                    btns = btns.child(render_ribbon_button(SharedString::from(format!("ribbon-home-clip-{i}")), item, &editor, accent));
                }
                row = row.child(
                    v_flex()
                        .h_full()
                        .pr(px(6.))
                        .border_r_1()
                        .border_color(rgb(BORDER))
                        .child(btns)
                        .child(div().w_full().text_center().text_size(px(10.5)).text_color(rgb(TEXT_SECONDARY)).child("Clipboard")),
                );
            }

            let mut raw_items = self.toolbar_items();
            raw_items.retain(|item| !matches!(item, ToolItem::Button(b) if b.hidden));
            let mut tool_groups: Vec<Vec<ToolItem>> = Vec::new();
            let mut current: Vec<ToolItem> = Vec::new();
            for item in raw_items {
                match item {
                    ToolItem::Separator => {
                        if !current.is_empty() {
                            tool_groups.push(std::mem::take(&mut current));
                        }
                    }
                    other => current.push(other),
                }
            }
            if !current.is_empty() {
                tool_groups.push(current);
            }
            let mut idx = 0usize;
            for grp in tool_groups {
                let grp_label = infer_toolbar_group_label(&grp);
                let mut controls = h_flex().flex_1().items_center().gap(px(3.));
                for item in &grp {
                    controls = controls.child(tool_item(item, idx, &editor));
                    idx += 1;
                }
                row = row.child(
                    v_flex()
                        .h_full()
                        .px(px(6.))
                        .border_r_1()
                        .border_color(rgb(BORDER))
                        .child(controls)
                        .child(div().w_full().text_center().text_size(px(10.5)).text_color(rgb(TEXT_SECONDARY)).child(grp_label)),
                );
            }
        } else {
            let mut groups = Vec::new();
            collect(&entries, None, &mut groups);
            for (g, group) in groups.into_iter().enumerate() {
                let mut buttons = h_flex().flex_1().items_center().gap(px(2.));
                for (i, item) in group.items.iter().enumerate() {
                    buttons = buttons.child(render_ribbon_button(
                        SharedString::from(format!("ribbon-{key}-{g}-{i}")),
                        item,
                        &editor,
                        accent,
                    ));
                }
                row = row.child(
                    v_flex()
                        .h_full()
                        .px(px(6.))
                        .border_r_1()
                        .border_color(rgb(BORDER))
                        .child(buttons)
                        .child(div().w_full().text_center().text_size(px(10.5)).text_color(rgb(TEXT_SECONDARY)).child(group.label.unwrap_or_default())),
                );
            }
        }

        let collapse = div()
            .id("ribbon-collapse")
            .h_full()
            .px(px(6.))
            .flex()
            .items_end()
            .pb(px(4.))
            .cursor_pointer()
            .hover(|s| s.bg(crate::palette::shade(0.27, 0.08)))
            .child(icon("keyboard_arrow_up", 16., rgb(TEXT_SECONDARY).into()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.ribbon_tab = None;
                cx.notify();
            }));

        Some(
            h_flex()
                .id("ribbon")
                .flex_shrink_0()
                .h(px(RIBBON_HEIGHT))
                .w_full()
                .bg(rgb(TOOLBAR_BG))
                .border_b_1()
                .border_color(rgb(BORDER))
                .child(div().id("ribbon-scroll").flex_1().h_full().overflow_x_scroll().child(row))
                .child(collapse)
                .into_any_element(),
        )
    }
}
