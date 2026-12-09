//! Phase 2 TDD (Red -> Green): Pure-Rust Alt KeyTips state machine tests.

use ibis_office_fluent::contract::AppKind;
use ibis_office_fluent::keymap::keytips::{KeyTipsEngine, KeyTipsOutcome, KeyTipsState};

#[test]
fn alt_alone_transitions_idle_to_root_and_exposes_excel_tab_badges() {
    let mut engine = KeyTipsEngine::new(AppKind::Excel);
    assert_eq!(engine.state(), &KeyTipsState::Idle);
    assert!(engine.active_badges().is_empty());

    // Press Alt, then release Alt with no intervening key.
    engine.on_alt_changed(true);
    assert_eq!(engine.state(), &KeyTipsState::Idle);
    engine.on_alt_changed(false);

    assert_eq!(engine.state(), &KeyTipsState::Root);
    let badge_keys: Vec<String> = engine.active_badges().into_iter().map(|b| b.key).collect();
    for expected in ["F", "H", "N", "P", "M", "A", "R", "W"] {
        assert!(
            badge_keys.iter().any(|k| k == expected),
            "Excel Root KeyTips missing badge `{expected}`; got {badge_keys:?}"
        );
    }
}

#[test]
fn excel_sequence_alt_h_v_v_executes_paste_values_and_resets_to_idle() {
    let mut engine = KeyTipsEngine::new(AppKind::Excel);

    // Alt press + release -> Root
    engine.on_alt_changed(true);
    engine.on_alt_changed(false);
    assert_eq!(engine.state(), &KeyTipsState::Root);

    // H -> InTab("home")
    assert_eq!(
        engine.on_key_down("h", false, false, false),
        KeyTipsOutcome::Consumed
    );
    assert_eq!(engine.state(), &KeyTipsState::InTab("home".to_string()));
    assert!(!engine.active_badges().is_empty());

    // V -> InSubMenu { tab: "home", prefix: "V" }
    assert_eq!(
        engine.on_key_down("v", false, false, false),
        KeyTipsOutcome::Consumed
    );
    assert_eq!(
        engine.state(),
        &KeyTipsState::InSubMenu {
            tab: "home".to_string(),
            prefix: "V".to_string()
        }
    );

    // V -> Execute("xlsx.paste-values") and reset to Idle
    assert_eq!(
        engine.on_key_down("v", false, false, false),
        KeyTipsOutcome::Execute("xlsx.paste-values".to_string())
    );
    assert_eq!(engine.state(), &KeyTipsState::Idle);
}

#[test]
fn word_and_powerpoint_multi_key_sequences_work() {
    // Word: Alt -> H -> V -> T => edit.paste-plain
    let mut word = KeyTipsEngine::new(AppKind::Word);
    word.on_alt_changed(true);
    word.on_alt_changed(false);
    assert_eq!(word.on_key_down("H", false, false, false), KeyTipsOutcome::Consumed);
    assert_eq!(word.state(), &KeyTipsState::InTab("home".to_string()));
    assert_eq!(word.on_key_down("V", false, false, false), KeyTipsOutcome::Consumed);
    assert_eq!(
        word.on_key_down("T", false, false, false),
        KeyTipsOutcome::Execute("edit.paste-plain".to_string())
    );
    assert_eq!(word.state(), &KeyTipsState::Idle);

    // PowerPoint: Alt -> H -> I -> (or H -> N / H -> I for New Slide) -> let's test Alt -> H -> I => pptx.new-slide
    let mut ppt = KeyTipsEngine::new(AppKind::PowerPoint);
    ppt.on_alt_changed(true);
    ppt.on_alt_changed(false);
    let ppt_root: Vec<String> = ppt.active_badges().into_iter().map(|b| b.key).collect();
    for expected in ["F", "H", "N", "G", "K", "A", "S", "R", "W"] {
        assert!(
            ppt_root.iter().any(|k| k == expected),
            "PowerPoint Root KeyTips missing `{expected}`; got {ppt_root:?}"
        );
    }
    assert_eq!(ppt.on_key_down("H", false, false, false), KeyTipsOutcome::Consumed);
    assert_eq!(ppt.on_key_down("V", false, false, false), KeyTipsOutcome::Consumed);
    assert_eq!(
        ppt.on_key_down("T", false, false, false),
        KeyTipsOutcome::Execute("edit.paste-plain".to_string())
    );
    assert_eq!(ppt.state(), &KeyTipsState::Idle);
}

#[test]
fn escape_backs_up_one_level_at_a_time() {
    let mut engine = KeyTipsEngine::new(AppKind::Excel);
    engine.on_alt_changed(true);
    engine.on_alt_changed(false);
    assert_eq!(engine.on_key_down("h", false, false, false), KeyTipsOutcome::Consumed);
    assert_eq!(engine.on_key_down("v", false, false, false), KeyTipsOutcome::Consumed);
    assert!(matches!(engine.state(), KeyTipsState::InSubMenu { .. }));

    // Esc in SubMenu -> InTab("home")
    assert_eq!(
        engine.on_key_down("escape", false, false, false),
        KeyTipsOutcome::Consumed
    );
    assert_eq!(engine.state(), &KeyTipsState::InTab("home".to_string()));

    // Esc in InTab -> Root
    assert_eq!(
        engine.on_key_down("escape", false, false, false),
        KeyTipsOutcome::Consumed
    );
    assert_eq!(engine.state(), &KeyTipsState::Root);

    // Esc in Root -> Idle
    assert_eq!(
        engine.on_key_down("escape", false, false, false),
        KeyTipsOutcome::Consumed
    );
    assert_eq!(engine.state(), &KeyTipsState::Idle);
}

#[test]
fn alt_tab_or_alt_combo_does_not_activate_root_on_alt_release() {
    let mut engine = KeyTipsEngine::new(AppKind::Word);

    engine.on_alt_changed(true);
    // Alt+Tab pressed while Alt is held
    assert_eq!(
        engine.on_key_down("tab", true, false, false),
        KeyTipsOutcome::Ignored
    );
    // Alt released after combo -> must stay Idle
    engine.on_alt_changed(false);
    assert_eq!(engine.state(), &KeyTipsState::Idle);

    // Also test Alt+Q (Tell Me)
    engine.on_alt_changed(true);
    assert_eq!(
        engine.on_key_down("q", true, false, false),
        KeyTipsOutcome::Ignored
    );
    engine.on_alt_changed(false);
    assert_eq!(engine.state(), &KeyTipsState::Idle);
}

#[test]
fn mouse_click_or_blur_cancel_immediately_resets_to_idle() {
    let mut engine = KeyTipsEngine::new(AppKind::Excel);
    engine.on_alt_changed(true);
    engine.on_alt_changed(false);
    assert_eq!(engine.on_key_down("h", false, false, false), KeyTipsOutcome::Consumed);
    assert_eq!(engine.state(), &KeyTipsState::InTab("home".to_string()));

    engine.cancel();
    assert_eq!(engine.state(), &KeyTipsState::Idle);
    assert!(engine.active_badges().is_empty());
}
