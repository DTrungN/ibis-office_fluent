//! MIT Fluent UI System Icons registry and Material-to-Fluent icon resolver.
//!
//! Every mapped Material Symbols name resolves to an embedded 20x20 Fluent 2 SVG
//! byte slice. Unmapped names return `None` so `ibis-office-shell` falls back
//! seamlessly to its bundled Material Symbols SVGs.

/// `(material_name, fluent_svg_name, svg_bytes)` table embedded at compile time.
const FLUENT_ICONS: &[(&str, &str, &[u8])] = &[
    // File & Document
    ("save", "save_20_regular", include_bytes!("../../assets/icons/fluent/save_20_regular.svg")),
    ("save_as", "save_edit_20_regular", include_bytes!("../../assets/icons/fluent/save_edit_20_regular.svg")),
    ("folder_open", "folder_open_20_regular", include_bytes!("../../assets/icons/fluent/folder_open_20_regular.svg")),
    ("note_add", "document_add_20_regular", include_bytes!("../../assets/icons/fluent/document_add_20_regular.svg")),
    ("description", "document_20_regular", include_bytes!("../../assets/icons/fluent/document_20_regular.svg")),
    ("print", "print_20_regular", include_bytes!("../../assets/icons/fluent/print_20_regular.svg")),
    ("download", "arrow_download_20_regular", include_bytes!("../../assets/icons/fluent/arrow_download_20_regular.svg")),
    ("picture_as_pdf", "document_pdf_20_regular", include_bytes!("../../assets/icons/fluent/document_pdf_20_regular.svg")),
    // History & Clipboard
    ("undo", "arrow_undo_20_regular", include_bytes!("../../assets/icons/fluent/arrow_undo_20_regular.svg")),
    ("redo", "arrow_redo_20_regular", include_bytes!("../../assets/icons/fluent/arrow_redo_20_regular.svg")),
    ("content_cut", "cut_20_regular", include_bytes!("../../assets/icons/fluent/cut_20_regular.svg")),
    ("content_copy", "copy_20_regular", include_bytes!("../../assets/icons/fluent/copy_20_regular.svg")),
    ("content_paste", "clipboard_paste_20_duotone", include_bytes!("../../assets/icons/fluent/clipboard_paste_20_duotone.svg")),
    ("format_paint", "paint_brush_20_duotone", include_bytes!("../../assets/icons/fluent/paint_brush_20_duotone.svg")),
    // Font & Character Formatting
    ("format_bold", "text_bold_20_regular", include_bytes!("../../assets/icons/fluent/text_bold_20_regular.svg")),
    ("format_italic", "text_italic_20_regular", include_bytes!("../../assets/icons/fluent/text_italic_20_regular.svg")),
    ("format_underlined", "text_underline_20_regular", include_bytes!("../../assets/icons/fluent/text_underline_20_regular.svg")),
    ("format_strikethrough", "text_strikethrough_20_regular", include_bytes!("../../assets/icons/fluent/text_strikethrough_20_regular.svg")),
    ("subscript", "text_subscript_20_regular", include_bytes!("../../assets/icons/fluent/text_subscript_20_regular.svg")),
    ("superscript", "text_superscript_20_regular", include_bytes!("../../assets/icons/fluent/text_superscript_20_regular.svg")),
    ("format_color_text", "text_color_20_duotone", include_bytes!("../../assets/icons/fluent/text_color_20_duotone.svg")),
    ("ink_highlighter", "highlight_20_duotone", include_bytes!("../../assets/icons/fluent/highlight_20_duotone.svg")),
    ("border_color", "highlight_accent_20_duotone", include_bytes!("../../assets/icons/fluent/highlight_accent_20_duotone.svg")),
    ("format_clear", "text_clear_formatting_20_regular", include_bytes!("../../assets/icons/fluent/text_clear_formatting_20_regular.svg")),
    ("text_increase", "text_font_size_increase_20_regular", include_bytes!("../../assets/icons/fluent/text_font_size_increase_20_regular.svg")),
    ("text_decrease", "text_font_size_decrease_20_regular", include_bytes!("../../assets/icons/fluent/text_font_size_decrease_20_regular.svg")),
    ("style", "text_effects_20_regular", include_bytes!("../../assets/icons/fluent/text_effects_20_regular.svg")),
    // Paragraph & Alignment
    ("format_align_left", "text_align_left_20_regular", include_bytes!("../../assets/icons/fluent/text_align_left_20_regular.svg")),
    ("format_align_center", "text_align_center_20_regular", include_bytes!("../../assets/icons/fluent/text_align_center_20_regular.svg")),
    ("format_align_right", "text_align_right_20_regular", include_bytes!("../../assets/icons/fluent/text_align_right_20_regular.svg")),
    ("format_align_justify", "text_align_justify_20_regular", include_bytes!("../../assets/icons/fluent/text_align_justify_20_regular.svg")),
    ("format_list_bulleted", "text_bullet_list_20_regular", include_bytes!("../../assets/icons/fluent/text_bullet_list_20_regular.svg")),
    ("format_list_numbered", "text_number_list_20_regular", include_bytes!("../../assets/icons/fluent/text_number_list_20_regular.svg")),
    ("format_indent_decrease", "text_indent_decrease_20_regular", include_bytes!("../../assets/icons/fluent/text_indent_decrease_20_regular.svg")),
    ("format_indent_increase", "text_indent_increase_20_regular", include_bytes!("../../assets/icons/fluent/text_indent_increase_20_regular.svg")),
    ("format_line_spacing", "line_horizontal_3_spacing_20_regular", include_bytes!("../../assets/icons/fluent/line_horizontal_3_spacing_20_regular.svg")),
    // Cells, Borders & Tables
    ("border_all", "border_all_20_regular", include_bytes!("../../assets/icons/fluent/border_all_20_regular.svg")),
    ("border_outer", "border_outside_20_regular", include_bytes!("../../assets/icons/fluent/border_outside_20_regular.svg")),
    ("border_clear", "border_none_20_regular", include_bytes!("../../assets/icons/fluent/border_none_20_regular.svg")),
    ("format_color_fill", "paint_bucket_20_duotone", include_bytes!("../../assets/icons/fluent/paint_bucket_20_duotone.svg")),
    ("cell_merge", "table_cells_merge_20_regular", include_bytes!("../../assets/icons/fluent/table_cells_merge_20_regular.svg")),
    ("wrap_text", "text_wrap_20_regular", include_bytes!("../../assets/icons/fluent/text_wrap_20_regular.svg")),
    ("table", "table_20_regular", include_bytes!("../../assets/icons/fluent/table_20_regular.svg")),
    ("table_chart", "table_simple_20_regular", include_bytes!("../../assets/icons/fluent/table_simple_20_regular.svg")),
    ("functions", "math_formula_20_regular", include_bytes!("../../assets/icons/fluent/math_formula_20_regular.svg")),
    ("sort", "arrow_sort_20_regular", include_bytes!("../../assets/icons/fluent/arrow_sort_20_regular.svg")),
    ("filter_alt", "filter_20_regular", include_bytes!("../../assets/icons/fluent/filter_20_regular.svg")),
    ("grid_on", "grid_20_regular", include_bytes!("../../assets/icons/fluent/grid_20_regular.svg")),
    ("rule", "conditional_formatting_20_duotone", include_bytes!("../../assets/icons/fluent/conditional_formatting_20_duotone.svg")),
    // Insert & Media
    ("image", "image_20_regular", include_bytes!("../../assets/icons/fluent/image_20_regular.svg")),
    ("shapes", "shapes_20_regular", include_bytes!("../../assets/icons/fluent/shapes_20_regular.svg")),
    ("bar_chart", "data_bar_vertical_20_duotone", include_bytes!("../../assets/icons/fluent/data_bar_vertical_20_duotone.svg")),
    ("insert_chart", "chart_multiple_20_duotone", include_bytes!("../../assets/icons/fluent/chart_multiple_20_duotone.svg")),
    ("pie_chart", "data_pie_20_regular", include_bytes!("../../assets/icons/fluent/data_pie_20_regular.svg")),
    ("link", "link_20_regular", include_bytes!("../../assets/icons/fluent/link_20_regular.svg")),
    ("comment", "comment_20_regular", include_bytes!("../../assets/icons/fluent/comment_20_regular.svg")),
    ("add_comment", "comment_add_20_regular", include_bytes!("../../assets/icons/fluent/comment_add_20_regular.svg")),
    ("insert_page_break", "document_page_break_20_regular", include_bytes!("../../assets/icons/fluent/document_page_break_20_regular.svg")),
    ("text_fields", "textbox_20_regular", include_bytes!("../../assets/icons/fluent/textbox_20_regular.svg")),
    // Presentation / Slideshow
    ("slideshow", "slide_play_20_regular", include_bytes!("../../assets/icons/fluent/slide_play_20_regular.svg")),
    ("add_to_photos", "slide_add_20_regular", include_bytes!("../../assets/icons/fluent/slide_add_20_regular.svg")),
    ("transition_slide", "slide_transition_20_regular", include_bytes!("../../assets/icons/fluent/slide_transition_20_regular.svg")),
    // Search, Navigation, View & Chrome
    ("search", "search_20_regular", include_bytes!("../../assets/icons/fluent/search_20_regular.svg")),
    ("find_replace", "text_replace_20_regular", include_bytes!("../../assets/icons/fluent/text_replace_20_regular.svg")),
    ("zoom_in", "zoom_in_20_regular", include_bytes!("../../assets/icons/fluent/zoom_in_20_regular.svg")),
    ("zoom_out", "zoom_out_20_regular", include_bytes!("../../assets/icons/fluent/zoom_out_20_regular.svg")),
    ("settings", "settings_20_regular", include_bytes!("../../assets/icons/fluent/settings_20_regular.svg")),
    ("info", "info_20_regular", include_bytes!("../../assets/icons/fluent/info_20_regular.svg")),
    ("close", "dismiss_20_regular", include_bytes!("../../assets/icons/fluent/dismiss_20_regular.svg")),
    ("chevron_left", "chevron_left_20_regular", include_bytes!("../../assets/icons/fluent/chevron_left_20_regular.svg")),
    ("chevron_right", "chevron_right_20_regular", include_bytes!("../../assets/icons/fluent/chevron_right_20_regular.svg")),
    ("expand_more", "chevron_down_20_regular", include_bytes!("../../assets/icons/fluent/chevron_down_20_regular.svg")),
    ("expand_less", "chevron_up_20_regular", include_bytes!("../../assets/icons/fluent/chevron_up_20_regular.svg")),
    ("spellcheck", "text_proofing_tools_20_regular", include_bytes!("../../assets/icons/fluent/text_proofing_tools_20_regular.svg")),
    ("dark_mode", "weather_moon_20_regular", include_bytes!("../../assets/icons/fluent/weather_moon_20_regular.svg")),
    ("wb_sunny", "weather_sunny_20_regular", include_bytes!("../../assets/icons/fluent/weather_sunny_20_regular.svg")),
    // Excel 365 Alignment, Number Formatting, Freeze & Protect
    ("vertical_align_top", "align_top_20_regular", include_bytes!("../../assets/icons/fluent/align_top_20_regular.svg")),
    ("vertical_align_center", "align_center_vertical_20_regular", include_bytes!("../../assets/icons/fluent/align_center_vertical_20_regular.svg")),
    ("vertical_align_bottom", "align_bottom_20_regular", include_bytes!("../../assets/icons/fluent/align_bottom_20_regular.svg")),
    ("attach_money", "currency_dollar_euro_20_regular", include_bytes!("../../assets/icons/fluent/currency_dollar_euro_20_regular.svg")),
    ("percent", "percent_20_regular", include_bytes!("../../assets/icons/fluent/percent_20_regular.svg")),
    ("comma", "comma_20_regular", include_bytes!("../../assets/icons/fluent/comma_20_regular.svg")),
    ("decimal_increase", "decimal_arrow_left_20_regular", include_bytes!("../../assets/icons/fluent/decimal_arrow_left_20_regular.svg")),
    ("decimal_decrease", "decimal_arrow_right_20_regular", include_bytes!("../../assets/icons/fluent/decimal_arrow_right_20_regular.svg")),
    ("freeze_panes", "table_freeze_row_20_regular", include_bytes!("../../assets/icons/fluent/table_freeze_row_20_regular.svg")),
    ("lock", "lock_closed_20_regular", include_bytes!("../../assets/icons/fluent/lock_closed_20_regular.svg")),
];

/// Static `(material_name, fluent_svg_name)` mapping table for inspection and tests.
const MAPPINGS: &[(&str, &str)] = &[
    ("save", "save_20_regular"),
    ("save_as", "save_edit_20_regular"),
    ("folder_open", "folder_open_20_regular"),
    ("note_add", "document_add_20_regular"),
    ("description", "document_20_regular"),
    ("print", "print_20_regular"),
    ("download", "arrow_download_20_regular"),
    ("picture_as_pdf", "document_pdf_20_regular"),
    ("undo", "arrow_undo_20_regular"),
    ("redo", "arrow_redo_20_regular"),
    ("content_cut", "cut_20_regular"),
    ("content_copy", "copy_20_regular"),
    ("content_paste", "clipboard_paste_20_duotone"),
    ("format_paint", "paint_brush_20_duotone"),
    ("format_bold", "text_bold_20_regular"),
    ("format_italic", "text_italic_20_regular"),
    ("format_underlined", "text_underline_20_regular"),
    ("format_strikethrough", "text_strikethrough_20_regular"),
    ("subscript", "text_subscript_20_regular"),
    ("superscript", "text_superscript_20_regular"),
    ("format_color_text", "text_color_20_duotone"),
    ("ink_highlighter", "highlight_20_duotone"),
    ("border_color", "highlight_accent_20_duotone"),
    ("format_clear", "text_clear_formatting_20_regular"),
    ("text_increase", "text_font_size_increase_20_regular"),
    ("text_decrease", "text_font_size_decrease_20_regular"),
    ("style", "text_effects_20_regular"),
    ("format_align_left", "text_align_left_20_regular"),
    ("format_align_center", "text_align_center_20_regular"),
    ("format_align_right", "text_align_right_20_regular"),
    ("format_align_justify", "text_align_justify_20_regular"),
    ("format_list_bulleted", "text_bullet_list_20_regular"),
    ("format_list_numbered", "text_number_list_20_regular"),
    ("format_indent_decrease", "text_indent_decrease_20_regular"),
    ("format_indent_increase", "text_indent_increase_20_regular"),
    ("format_line_spacing", "line_horizontal_3_spacing_20_regular"),
    ("border_all", "border_all_20_regular"),
    ("border_outer", "border_outside_20_regular"),
    ("border_clear", "border_none_20_regular"),
    ("format_color_fill", "paint_bucket_20_duotone"),
    ("cell_merge", "table_cells_merge_20_regular"),
    ("wrap_text", "text_wrap_20_regular"),
    ("table", "table_20_regular"),
    ("table_chart", "table_simple_20_regular"),
    ("functions", "math_formula_20_regular"),
    ("sort", "arrow_sort_20_regular"),
    ("filter_alt", "filter_20_regular"),
    ("grid_on", "grid_20_regular"),
    ("rule", "conditional_formatting_20_duotone"),
    ("image", "image_20_regular"),
    ("shapes", "shapes_20_regular"),
    ("bar_chart", "data_bar_vertical_20_duotone"),
    ("insert_chart", "chart_multiple_20_duotone"),
    ("pie_chart", "data_pie_20_regular"),
    ("link", "link_20_regular"),
    ("comment", "comment_20_regular"),
    ("add_comment", "comment_add_20_regular"),
    ("insert_page_break", "document_page_break_20_regular"),
    ("text_fields", "textbox_20_regular"),
    ("slideshow", "slide_play_20_regular"),
    ("add_to_photos", "slide_add_20_regular"),
    ("transition_slide", "slide_transition_20_regular"),
    ("search", "search_20_regular"),
    ("find_replace", "text_replace_20_regular"),
    ("zoom_in", "zoom_in_20_regular"),
    ("zoom_out", "zoom_out_20_regular"),
    ("settings", "settings_20_regular"),
    ("info", "info_20_regular"),
    ("close", "dismiss_20_regular"),
    ("chevron_left", "chevron_left_20_regular"),
    ("chevron_right", "chevron_right_20_regular"),
    ("expand_more", "chevron_down_20_regular"),
    ("expand_less", "chevron_up_20_regular"),
    ("spellcheck", "text_proofing_tools_20_regular"),
    ("dark_mode", "weather_moon_20_regular"),
    ("wb_sunny", "weather_sunny_20_regular"),
    ("vertical_align_top", "align_top_20_regular"),
    ("vertical_align_center", "align_center_vertical_20_regular"),
    ("vertical_align_bottom", "align_bottom_20_regular"),
    ("attach_money", "currency_dollar_euro_20_regular"),
    ("percent", "percent_20_regular"),
    ("comma", "comma_20_regular"),
    ("decimal_increase", "decimal_arrow_left_20_regular"),
    ("decimal_decrease", "decimal_arrow_right_20_regular"),
    ("freeze_panes", "table_freeze_row_20_regular"),
    ("lock", "lock_closed_20_regular"),
];

/// Returns all `(material_name, fluent_svg_name)` icon mappings.
pub const fn all_mappings() -> &'static [(&'static str, &'static str)] {
    MAPPINGS
}

/// Resolves a Material icon name (e.g. `"format_bold"`) to its embedded Fluent SVG bytes.
/// Returns `None` if no Fluent override exists, allowing clean fallback to Material Symbols.
pub fn resolve(material_name: &str) -> Option<&'static [u8]> {
    FLUENT_ICONS
        .iter()
        .find(|(mat, _, _)| *mat == material_name)
        .map(|(_, _, bytes)| *bytes)
}

/// Returns `true` if `material_name` has a mapped Fluent SVG icon.
pub fn has_fluent_icon(material_name: &str) -> bool {
    resolve(material_name).is_some()
}

/// Returns the embedded SVG bytes if `material_name` maps to a multi-color/duotone Fluent icon
/// that should be rasterized in full RGBA (`img()`) rather than a monochrome alpha mask (`svg()`).
pub fn resolve_multicolor(material_name: &str) -> Option<&'static [u8]> {
    FLUENT_ICONS
        .iter()
        .find(|(mat, fluent_name, _)| {
            *mat == material_name
                && (fluent_name.contains("_duotone") || matches!(*mat, "picture_as_pdf" | "style"))
        })
        .map(|(_, _, bytes)| *bytes)
}
