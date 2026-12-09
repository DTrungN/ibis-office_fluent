use ibis_office_fluent::ribbon::layout::{
    RibbonDensity, RibbonMode, density_for_width, next_mode_on_collapse_toggle,
    next_mode_on_simplified_toggle,
};

#[test]
fn responsive_density_follows_three_tier_breakpoints() {
    assert_eq!(density_for_width(1280.0), RibbonDensity::Expanded);
    assert_eq!(density_for_width(960.0), RibbonDensity::Compact);
    assert_eq!(density_for_width(720.0), RibbonDensity::CollapsedToDropdown);
}

#[test]
fn ribbon_mode_transitions_for_classic_simplified_and_collapsed() {
    // Classic <-> Simplified
    assert_eq!(
        next_mode_on_simplified_toggle(RibbonMode::Classic),
        RibbonMode::Simplified
    );
    assert_eq!(
        next_mode_on_simplified_toggle(RibbonMode::Simplified),
        RibbonMode::Classic
    );
    assert_eq!(
        next_mode_on_simplified_toggle(RibbonMode::Collapsed),
        RibbonMode::Simplified
    );

    // Ctrl+F1 collapse toggle
    assert_eq!(
        next_mode_on_collapse_toggle(RibbonMode::Classic),
        RibbonMode::Collapsed
    );
    assert_eq!(
        next_mode_on_collapse_toggle(RibbonMode::Simplified),
        RibbonMode::Collapsed
    );
    assert_eq!(
        next_mode_on_collapse_toggle(RibbonMode::Collapsed),
        RibbonMode::Classic
    );
}
