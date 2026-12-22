use super::chat::*;

const HEADER: &str =
    "Decision D01: Title\nStatement: Line one\nline two\nOptions:\n- A: Alpha\n- B: Beta\n";

fn line(turn: i64, role: &str, text: &str) -> ChatLine {
    ChatLine {
        turn,
        role: role.into(),
        text: text.into(),
        ..Default::default()
    }
}

fn meta(turn: i64, mode: &str) -> ChatLine {
    ChatLine {
        mode: mode.into(),
        ..line(turn, "meta", "")
    }
}

fn flag(matched: &str) -> Option<Flag> {
    Some(Flag {
        kind: "pick".into(),
        matched: matched.into(),
    })
}

fn start(s: &mut ChatState, decision: &str, turn: i64, mode: &str) {
    apply_event(
        s,
        "ai.start",
        &format!(r#"{{"decision":"{decision}","mode":"{mode}","turn":{turn}}}"#),
    );
}

#[test]
fn user_text_drops_the_card_header() {
    assert_eq!(user_text(&format!("{HEADER}What breaks?")), "What breaks?");
    assert_eq!(user_text(&format!("{HEADER}One\nTwo")), "One\nTwo");
    assert_eq!(user_text("Hello"), "Hello");
}

#[test]
fn from_lines_skips_meta_and_keeps_flag_and_error() {
    let lines = [
        line(1, "user", &format!("{HEADER}Explain it.")),
        meta(1, "fork"),
        line(1, "ai", "Reply one."),
        line(2, "user", &format!("{HEADER}Pick one?")),
        ChatLine {
            flag: flag("I recommend B"),
            ..line(2, "ai", "I recommend B")
        },
        line(3, "user", &format!("{HEADER}Again")),
        ChatLine {
            error: "timeout after 3m".into(),
            ..line(3, "ai", "")
        },
    ];
    let m = from_lines(&lines);
    let roles: Vec<Role> = m.iter().map(|x| x.role).collect();
    assert_eq!(roles, [Role::User, Role::Ai].repeat(3));
    assert_eq!(m[0].text, "Explain it.");
    assert_eq!(m[3].flag, flag("I recommend B"));
    assert_eq!(m[5].error, "timeout after 3m");
}

#[test]
fn builds_a_streamed_reply() {
    let mut s = ChatState::default();
    start(&mut s, "D01", 1, "fork");
    assert_eq!(
        s.active,
        Some(Active {
            decision: "D01".into(),
            turn: 1
        })
    );
    assert!(s.by_decision["D01"][0].streaming);
    assert_eq!(s.by_decision["D01"][0].text, "");
    apply_event(&mut s, "ai.delta", r#"{"text":"Hel","turn":1}"#);
    apply_event(&mut s, "ai.delta", r#"{"text":"lo","turn":1}"#);
    assert_eq!(s.by_decision["D01"][0].text, "Hello");
    apply_event(&mut s, "ai.done", r#"{"flag":null,"turn":1}"#);
    assert_eq!(s.active, None);
    assert!(!s.by_decision["D01"][0].streaming);
    assert_eq!(s.by_decision["D01"][0].flag, None);
}

#[test]
fn stores_the_flag_at_done() {
    let mut s = ChatState::default();
    start(&mut s, "D02", 1, "fork");
    apply_event(
        &mut s,
        "ai.done",
        r#"{"flag":{"kind":"pick","match":"I recommend B"},"turn":1}"#,
    );
    assert_eq!(s.by_decision["D02"][0].flag, flag("I recommend B"));
}

#[test]
fn an_error_frees_the_panel() {
    let mut s = ChatState::default();
    start(&mut s, "D01", 2, "fork");
    apply_event(&mut s, "ai.delta", r#"{"text":"part","turn":2}"#);
    apply_event(
        &mut s,
        "ai.error",
        r#"{"error":"timeout after 3m","turn":2}"#,
    );
    assert_eq!(s.active, None);
    let m = &s.by_decision["D01"][0];
    assert!(!m.streaming);
    assert_eq!(m.error, "timeout after 3m");
    assert_eq!(m.text, "part");
}

#[test]
fn ignores_a_delta_with_no_reply_and_unknown_events() {
    let mut s = ChatState::default();
    apply_event(&mut s, "ai.delta", r#"{"text":"x","turn":9}"#);
    apply_event(&mut s, "state", r#"{"seq":1}"#);
    assert_eq!(s, ChatState::default());
}

#[test]
fn add_user_puts_the_question_first_and_once() {
    let mut s = ChatState::default();
    start(&mut s, "D01", 1, "fork");
    add_user(&mut s, "D01", 1, "Explain it.", "", "");
    add_user(&mut s, "D01", 1, "Explain it.", "", "");
    let roles: Vec<Role> = s.by_decision["D01"].iter().map(|m| m.role).collect();
    assert_eq!(roles, [Role::User, Role::Ai]);
}

#[test]
fn history_keeps_the_reply_that_streams() {
    let mut s = ChatState::default();
    start(&mut s, "D01", 2, "fork");
    set_history(&mut s, "D01", from_lines(&[line(1, "ai", "Old")]));
    let turns: Vec<i64> = s.by_decision["D01"].iter().map(|m| m.turn).collect();
    assert_eq!(turns, [1, 2]);
}

#[test]
fn flag_warning_only_for_a_finished_flagged_reply() {
    let reply = Msg {
        turn: 1,
        role: Role::Ai,
        text: "x".into(),
        flag: flag("I recommend B"),
        ..Default::default()
    };
    assert!(flag_warning(&reply).unwrap().contains("I recommend B"));
    let clean = Msg {
        flag: None,
        ..reply.clone()
    };
    let streams = Msg {
        streaming: true,
        ..reply.clone()
    };
    let user = Msg {
        role: Role::User,
        ..reply
    };
    for m in [clean, streams, user] {
        assert_eq!(flag_warning(&m), None);
    }
}

#[test]
fn keeps_the_last_mode() {
    assert_eq!(
        mode_of(&[meta(1, "fork"), meta(2, "card-only")]),
        "card-only"
    );
    assert_eq!(mode_of(&[]), "");
    let mut s = ChatState::default();
    start(&mut s, "D01", 1, "card-only");
    set_mode(&mut s, "D01", "");
    assert_eq!(s.modes["D01"], "card-only");
}
