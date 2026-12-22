//! Chat state of the Ask AI panel. The store connects it to the event stream.

use std::collections::BTreeMap;

use forkdeck_core::api::{AiDelta, AiDone, AiError, AiStart};
pub use forkdeck_core::model::{ChatEntry as ChatLine, ChatFlag as Flag};

use super::text;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    #[default]
    User,
    Ai,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Msg {
    pub turn: i64,
    pub role: Role,
    pub text: String,
    pub quick: String,
    pub term: String,
    pub flag: Option<Flag>,
    pub error: String,
    pub streaming: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Active {
    pub decision: String,
    pub turn: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatState {
    pub by_decision: BTreeMap<String, Vec<Msg>>,
    pub active: Option<Active>,
    /// "fork" or "card-only" for each decision, from the last start event or the history.
    pub modes: BTreeMap<String, String>,
}

/// The server saves the question with the card header in front. Show only the question.
pub fn user_text(raw: &str) -> String {
    const MARK: &str = "\nOptions:\n";
    match raw.find(MARK) {
        Some(at) if raw.starts_with("Decision ") => {
            let rest: Vec<&str> = raw[at + MARK.len()..]
                .split('\n')
                .skip_while(|l| l.starts_with("- "))
                .collect();
            rest.join("\n").trim().to_string()
        }
        _ => raw.to_string(),
    }
}

pub fn from_lines(lines: &[ChatLine]) -> Vec<Msg> {
    lines
        .iter()
        .filter_map(|l| {
            let msg = Msg {
                turn: l.turn,
                ..Default::default()
            };
            match l.role.as_str() {
                "user" => Some(Msg {
                    role: Role::User,
                    text: user_text(&l.text),
                    quick: l.quick.clone(),
                    term: l.term.clone(),
                    ..msg
                }),
                "ai" => Some(Msg {
                    role: Role::Ai,
                    text: l.text.clone(),
                    flag: l.flag.clone(),
                    error: l.error.clone(),
                    ..msg
                }),
                _ => None,
            }
        })
        .collect()
}

/// The mode of the last meta line of a history, or "".
pub fn mode_of(lines: &[ChatLine]) -> &str {
    lines
        .iter()
        .rev()
        .find(|l| l.role == "meta" && !l.mode.is_empty())
        .map_or("", |l| &l.mode)
}

pub fn set_mode(s: &mut ChatState, decision: &str, mode: &str) {
    if !mode.is_empty() {
        s.modes.insert(decision.to_string(), mode.to_string());
    }
}

/// Adds a message, or replaces the message with the same turn and role.
fn put(list: &mut Vec<Msg>, m: Msg) {
    list.retain(|x| (x.turn, x.role) != (m.turn, m.role));
    list.push(m);
    list.sort_by_key(|m| (m.turn, m.role));
}

pub fn set_history(s: &mut ChatState, decision: &str, msgs: Vec<Msg>) {
    let active_turn = s
        .active
        .as_ref()
        .filter(|a| a.decision == decision)
        .map(|a| a.turn);
    let old = s
        .by_decision
        .insert(decision.to_string(), msgs)
        .unwrap_or_default();
    let list = s.by_decision.entry(decision.to_string()).or_default();
    // A reply that streams now stays. The history file does not hold it yet.
    for m in old {
        if m.streaming || active_turn == Some(m.turn) {
            put(list, m);
        }
    }
}

pub fn add_user(s: &mut ChatState, decision: &str, turn: i64, msg: &str, quick: &str, term: &str) {
    let list = s.by_decision.entry(decision.to_string()).or_default();
    if list.iter().any(|m| m.turn == turn && m.role == Role::User) {
        return;
    }
    put(
        list,
        Msg {
            turn,
            role: Role::User,
            text: msg.to_string(),
            quick: quick.to_string(),
            term: term.to_string(),
            ..Default::default()
        },
    );
}

/// Changes the reply that runs now. It returns false if `turn` is not that reply.
fn patch(s: &mut ChatState, turn: i64, f: impl FnOnce(&mut Msg)) -> bool {
    let Some(a) = s.active.as_ref().filter(|a| a.turn == turn) else {
        return false;
    };
    let reply = s
        .by_decision
        .get_mut(&a.decision)
        .and_then(|l| l.iter_mut().find(|m| m.turn == turn && m.role == Role::Ai));
    reply.map(f).is_some()
}

/// Applies one event of the stream. Other events and bad data leave the state as it is.
pub fn apply_event(s: &mut ChatState, event: &str, data: &str) {
    match event {
        "ai.start" => {
            let Ok(d) = serde_json::from_str::<AiStart>(data) else {
                return;
            };
            put(
                s.by_decision.entry(d.decision.clone()).or_default(),
                Msg {
                    turn: d.turn,
                    role: Role::Ai,
                    streaming: true,
                    ..Default::default()
                },
            );
            set_mode(s, &d.decision, &d.mode);
            s.active = Some(Active {
                decision: d.decision,
                turn: d.turn,
            });
        }
        "ai.delta" => {
            if let Ok(d) = serde_json::from_str::<AiDelta>(data) {
                patch(s, d.turn, |m| m.text.push_str(&d.text));
            }
        }
        "ai.done" => {
            if let Ok(d) = serde_json::from_str::<AiDone>(data)
                && patch(s, d.turn, |m| {
                    m.streaming = false;
                    m.flag = d.flag;
                })
            {
                s.active = None;
            }
        }
        "ai.error" => {
            if let Ok(d) = serde_json::from_str::<AiError>(data)
                && patch(s, d.turn, |m| {
                    m.streaming = false;
                    m.error = d.error;
                })
            {
                s.active = None;
            }
        }
        _ => {}
    }
}

/// The warning for a reply that may favor an option.
pub fn flag_warning(m: &Msg) -> Option<String> {
    if m.role != Role::Ai || m.streaming || !m.error.is_empty() {
        return None;
    }
    m.flag.as_ref().map(|f| text::ask::flagged(&f.matched))
}
