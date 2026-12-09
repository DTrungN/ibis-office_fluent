use ibis_office_fluent::ribbon::layout::{
    BACKSTAGE_ATTRIBUTION_TEXT, BACKSTAGE_ATTRIBUTION_URL, CLASSIC_RIBBON_CARD_HEIGHT,
    RIBBON_CARD_BORDER, RIBBON_CARD_RADIUS, RibbonMode, STATUS_BAR_BORDER_TOP, STATUS_BAR_HEIGHT,
    TAB_ACTIVE_UNDERLINE_HEIGHT, TAB_STRIP_HEIGHT, TELL_ME_RADIUS, TITLEBAR_HEIGHT,
    backstage_about_metadata, compute_chrome_geometry,
};

#[test]
fn locked_m365_windows11_geometry_constants_match_spec() {
    assert_eq!(TITLEBAR_HEIGHT, 40.0);
    assert_eq!(TELL_ME_RADIUS, 4.0);
    assert_eq!(TAB_STRIP_HEIGHT, 32.0);
    assert_eq!(TAB_ACTIVE_UNDERLINE_HEIGHT, 2.5);
    assert!(
        (92.0..=96.0).contains(&CLASSIC_RIBBON_CARD_HEIGHT),
        "Classic Floating Ribbon Card height must be in 92..=96px, got {CLASSIC_RIBBON_CARD_HEIGHT}"
    );
    assert_eq!(RIBBON_CARD_RADIUS, 8.0);
    assert_eq!(RIBBON_CARD_BORDER, 1.0);
    assert_eq!(STATUS_BAR_HEIGHT, 24.0);
    assert_eq!(STATUS_BAR_BORDER_TOP, 1.0);
}

#[test]
fn chrome_layout_has_zero_overlaps_at_1280x800_and_800x600() {
    for (w, h) in [(1280.0_f32, 800.0_f32), (800.0_f32, 600.0_f32)] {
        let geom = compute_chrome_geometry(w, h, RibbonMode::Classic);

        assert_eq!(geom.titlebar.y, 0.0);
        assert_eq!(geom.titlebar.height, 40.0);
        assert_eq!(geom.tell_me_radius, 4.0);

        assert!(
            geom.tab_strip.y >= geom.titlebar.bottom(),
            "Tab strip overlaps titlebar at {w}x{h}"
        );
        assert_eq!(geom.tab_strip.height, 32.0);
        assert_eq!(geom.tab_underline_height, 2.5);

        let card = geom
            .ribbon_card
            .expect("Classic mode must include Floating Ribbon Card");
        assert!(
            card.y >= geom.tab_strip.bottom(),
            "Floating Ribbon Card overlaps tab strip at {w}x{h}"
        );
        assert!((92.0..=96.0).contains(&card.height));
        assert_eq!(geom.ribbon_card_radius, 8.0);
        assert_eq!(geom.ribbon_card_border, 1.0);

        assert!(
            geom.document_viewport.y >= card.bottom(),
            "Document viewport overlaps Floating Ribbon Card at {w}x{h}"
        );
        assert!(
            geom.document_viewport.height > 0.0,
            "Document viewport must have positive height at {w}x{h}"
        );

        assert!(
            geom.status_bar.y >= geom.document_viewport.bottom(),
            "Status bar overlaps document viewport at {w}x{h}"
        );
        assert_eq!(geom.status_bar.height, 24.0);
        assert_eq!(geom.status_bar_border_top, 1.0);
        assert!(
            (geom.status_bar.bottom() - h).abs() < 0.01,
            "Status bar must align flush with window bottom at {w}x{h}"
        );
    }
}

#[test]
fn collapsed_ribbon_gives_full_height_to_document_viewport() {
    let classic = compute_chrome_geometry(1280.0, 800.0, RibbonMode::Classic);
    let collapsed = compute_chrome_geometry(1280.0, 800.0, RibbonMode::Collapsed);
    assert!(collapsed.ribbon_card.is_none());
    assert!(
        collapsed.document_viewport.height > classic.document_viewport.height,
        "Collapsed ribbon must expand document viewport height"
    );
}

#[test]
fn backstage_about_preserves_required_agpl_attribution() {
    let (text, url) = backstage_about_metadata();
    assert_eq!(text, BACKSTAGE_ATTRIBUTION_TEXT);
    assert_eq!(url, BACKSTAGE_ATTRIBUTION_URL);
    assert_eq!(text, "Powered by ibisOffice");
    assert_eq!(url, "https://github.com/ibisjp/ibis-office");
}
