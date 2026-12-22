use super::keys::*;

fn plain(key: &str) -> Option<Action> {
    action_for(key, KeyContext::default())
}

#[test]
fn no_key_has_two_actions() {
    let keys: std::collections::BTreeSet<_> = KEY_MAP.iter().map(|k| k.key).collect();
    assert_eq!(keys.len(), KEY_MAP.len());
}

#[test]
fn has_every_key_of_the_contract() {
    let want = [
        "1",
        "9",
        "d",
        "u",
        "ArrowLeft",
        "ArrowRight",
        "n",
        "g",
        "a",
        "r",
        "q",
        "e",
        "w",
        "b",
        "o",
        "m",
        "t",
        "c",
        "T",
        "Escape",
        "?",
    ];
    for k in want {
        assert!(
            KEY_MAP.iter().any(|m| m.key == k || m.keys.contains(&k)),
            "{k}"
        );
    }
}

#[test]
fn has_a_help_text_for_each_entry() {
    assert!(KEY_MAP.iter().all(|k| !k.help.is_empty()));
}

#[test]
fn maps_1_to_9_to_option_a_to_i() {
    assert_eq!(plain("1"), Some(Action::Pick("A")));
    assert_eq!(plain("9"), Some(Action::Pick("I")));
    assert_eq!(option_key(3), "C");
    assert_eq!(plain("0"), None);
}

#[test]
fn maps_single_keys() {
    let want = [
        ("d", Action::Defer),
        ("u", Action::Undo),
        ("ArrowLeft", Action::Prev),
        ("ArrowRight", Action::Next),
        ("n", Action::NextOpen),
        ("g", Action::Goto),
        ("a", Action::Accept),
        ("r", Action::Reject),
        ("q", Action::AskFocus),
        ("t", Action::Term),
        ("c", Action::Close),
        ("T", Action::Theme),
        ("?", Action::Help),
        ("Escape", Action::Escape),
        ("e", Action::Quick(Quick::Explain)),
        ("w", Action::Quick(Quick::WhatIf)),
        ("b", Action::Quick(Quick::WhatBreaks)),
        ("o", Action::Quick(Quick::WhoAffected)),
        ("m", Action::Quick(Quick::MoreDetail)),
    ];
    for (key, action) in want {
        assert_eq!(plain(key), Some(action), "{key}");
    }
    assert_eq!(plain("z"), None);
}

#[test]
fn does_nothing_in_a_text_field_except_esc() {
    let ctx = KeyContext {
        in_text_field: true,
        ..Default::default()
    };
    assert_eq!(action_for("d", ctx), None);
    assert_eq!(action_for("1", ctx), None);
    assert_eq!(action_for("Escape", ctx), Some(Action::Escape));
}

#[test]
fn does_nothing_with_a_modifier_key() {
    let ctrl = KeyContext {
        ctrl: true,
        ..Default::default()
    };
    let meta = KeyContext {
        meta: true,
        ..Default::default()
    };
    assert_eq!(action_for("d", ctrl), None);
    assert_eq!(action_for("c", meta), None);
}

#[test]
fn goto_chord_collects_the_id() {
    let start = Goto {
        active: true,
        ..Default::default()
    };
    let (s, _) = goto_step(&start, "d");
    let (s, _) = goto_step(&s, "1");
    let (s, _) = goto_step(&s, "Shift");
    let (s, _) = goto_step(&s, "2");
    let (s, _) = goto_step(&s, "Backspace");
    assert_eq!(goto_step(&s, "Enter"), (Goto::default(), Some("D1".into())));
    assert_eq!(goto_step(&s, "Escape"), (Goto::default(), None));
}
