//! Phase 3 TDD integration tests for MIT Fluent UI System Icons mapping and SVG integrity.

use ibis_office_fluent::theme::icons::{
    all_mappings, has_fluent_icon, resolve, resolve_multicolor,
};

#[test]
fn all_mapped_fluent_svgs_exist_and_are_valid() {
    let mappings = all_mappings();
    assert!(
        mappings.len() >= 60,
        "expected at least 60 core Office Fluent icon mappings, found {}",
        mappings.len()
    );

    for &(material_name, fluent_svg_name) in mappings {
        assert!(
            !material_name.is_empty() && !fluent_svg_name.is_empty(),
            "mapping entry must have non-empty names: ({material_name:?}, {fluent_svg_name:?})"
        );
        assert!(
            has_fluent_icon(material_name),
            "has_fluent_icon({material_name:?}) returned false"
        );

        let bytes = resolve(material_name)
            .unwrap_or_else(|| panic!("resolve({material_name:?}) returned None for {fluent_svg_name}"));
        assert!(
            !bytes.is_empty(),
            "SVG bytes for {material_name} ({fluent_svg_name}) must not be empty"
        );

        let svg = std::str::from_utf8(bytes)
            .unwrap_or_else(|e| panic!("SVG for {material_name} ({fluent_svg_name}) is not valid UTF-8: {e}"));
        assert!(
            svg.contains("<svg"),
            "SVG for {material_name} ({fluent_svg_name}) must contain <svg"
        );
        assert!(
            svg.contains("viewBox="),
            "SVG for {material_name} ({fluent_svg_name}) must define viewBox="
        );
        let has_geometry = svg.contains("<path")
            || svg.contains("<rect")
            || svg.contains("<circle")
            || svg.contains("<line")
            || svg.contains("<polygon")
            || svg.contains("<polyline");
        assert!(
            has_geometry,
            "SVG for {material_name} ({fluent_svg_name}) must contain non-trivial SVG shape geometry"
        );
    }
}

#[test]
fn unmapped_icon_names_return_none_for_clean_material_fallback() {
    assert!(resolve("nonexistent_material_icon_xyz").is_none());
    assert!(!has_fluent_icon("nonexistent_material_icon_xyz"));
    assert!(resolve("").is_none());
    assert!(resolve("ibis/nonexistent").is_none());
}

#[test]
fn key_m365_duotone_accent_and_core_office_icons_are_mapped() {
    // 5 key Microsoft 365 duotone/accent features
    let duotone_icons = [
        "content_paste",
        "format_color_text",
        "border_color",
        "ink_highlighter",
        "format_paint",
        "bar_chart",
        "insert_chart",
    ];
    for name in duotone_icons {
        let bytes = resolve(name).unwrap_or_else(|| panic!("missing key M365 duotone icon {name:?}"));
        let svg = std::str::from_utf8(bytes).expect("valid UTF-8");
        assert!(
            svg.contains("fill=\"#") || svg.contains("stroke=\"#"),
            "duotone/accent icon {name:?} should include an accent color fill or stroke"
        );
    }

    // Core Office toolbar icons
    let core_icons = [
        "save",
        "save_as",
        "folder_open",
        "print",
        "undo",
        "redo",
        "content_copy",
        "content_cut",
        "format_bold",
        "format_italic",
        "format_underlined",
        "format_strikethrough",
        "format_align_left",
        "format_align_center",
        "format_align_right",
        "format_align_justify",
        "format_list_bulleted",
        "format_list_numbered",
        "format_indent_decrease",
        "format_indent_increase",
        "format_line_spacing",
        "search",
        "table",
        "image",
        "shapes",
        "link",
        "comment",
        "zoom_in",
        "zoom_out",
        "settings",
        "info",
        "close",
        "sort",
        "filter_alt",
        "slideshow",
    ];
    for name in core_icons {
        assert!(
            resolve(name).is_some(),
            "missing core Office toolbar Fluent icon for {name:?}"
        );
    }
}

#[test]
fn fluent_svgs_avoid_low_contrast_light_only_blue() {
    for &(material_name, fluent_svg_name) in all_mappings() {
        let bytes = resolve(material_name).expect("mapped icon must resolve");
        let svg = std::str::from_utf8(bytes).expect("valid UTF-8");
        assert!(
            !svg.to_ascii_uppercase().contains("#185ABD"),
            "icon {material_name} ({fluent_svg_name}) should not hardcode light-only #185ABD"
        );
    }
}

#[test]
fn multicolor_duotone_icons_resolve_for_full_rgba_rendering() {
    for name in [
        "content_paste",
        "format_paint",
        "format_color_fill",
        "format_color_text",
        "rule",
        "bar_chart",
        "insert_chart",
        "picture_as_pdf",
        "style",
    ] {
        assert!(
            resolve_multicolor(name).is_some(),
            "expected multi-color/duotone icon {name:?} to use full RGBA rendering"
        );
    }

    for mono in ["save", "format_bold", "format_align_left"] {
        assert!(
            resolve_multicolor(mono).is_none(),
            "expected monochrome icon {mono:?} to use tinted alpha-mask svg()"
        );
    }
}
