//! The state of a session, for `show` and `list`.

use std::collections::BTreeMap;

use forkdeck_core::cascade::{State, count, derive};
use forkdeck_core::model::Answer;
use serde::Serialize;

use crate::store::{self, Store};

/// The closing entry of a session.
#[derive(Debug, Serialize)]
pub struct Handoff {
    pub next_step: String,
    pub rescan: bool,
}

/// One decision in the output of `show --json`.
#[derive(Debug, Default, Serialize)]
pub struct Item {
    pub id: String,
    pub state: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub answer: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub chats: usize,
    pub flagged_replies: usize,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub implied_option: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub implied_by: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub moot_by: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub stale_by: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflict_with: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub owner: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub blocks: String,
}

/// The fields that `list --json` and `show --json` share.
#[derive(Debug, Serialize)]
pub struct Header {
    pub id: String,
    pub title: String,
    pub ledger: String,
    pub counts: BTreeMap<&'static str, usize>,
    pub done: usize,
    pub left: usize,
    pub closed: bool,
    pub handoff: Option<Handoff>,
}

/// The output of `show --json`.
#[derive(Debug, Serialize)]
pub struct Summary {
    #[serde(flatten)]
    pub header: Header,
    pub items: Vec<Item>,
}

const ALL_STATES: [State; 8] = [
    State::Decided,
    State::Verified,
    State::Deferred,
    State::Moot,
    State::Pending,
    State::Implied,
    State::Stale,
    State::Conflict,
];

/// Reads the session files. It never writes and needs no server.
pub fn summarize(store: &Store, id: &str) -> store::Result<Summary> {
    let session = store.load_session(id)?;
    let answers = store.load_answers(id)?;
    let states = derive(&session, &answers);
    let counter = count(&states);
    let handoff = answers
        .iter()
        .rfind(|a| a.action == "handoff")
        .map(|a| Handoff {
            next_step: a.next_step.clone(),
            rescan: a.rescan,
        });
    let mut header = Header {
        id: id.to_string(),
        title: session.title.clone(),
        ledger: store
            .dir(id)
            .join("ledger.md")
            .to_string_lossy()
            .into_owned(),
        counts: ALL_STATES.iter().map(|s| (s.as_str(), 0)).collect(),
        done: counter.done,
        left: counter.left,
        closed: handoff.is_some(),
        handoff,
    };
    let mut items = Vec::new();
    for (st, decision) in states.into_iter().zip(&session.decisions) {
        *header.counts.entry(st.state.as_str()).or_default() += 1;
        let mut item = Item {
            state: st.state.as_str(),
            ..Item::default()
        };
        match st.state {
            State::Decided | State::Verified => {
                item.label = decision
                    .options
                    .iter()
                    .rfind(|o| o.key == st.answer)
                    .map(|o| o.label.clone())
                    .unwrap_or_default();
                item.answer = st.answer;
                item.note = last(&answers, &st.id, &["pick", "accept_implied"])
                    .map(|a| a.note.clone())
                    .unwrap_or_default();
            }
            State::Deferred => {
                item.owner = st.owner;
                if let Some(a) = last(&answers, &st.id, &["defer"]) {
                    item.blocks = a.blocks.clone();
                    item.note = a.note.clone();
                }
            }
            State::Implied => {
                item.implied_option = st.implied_option;
                item.implied_by = st.implied_by;
            }
            State::Moot => item.moot_by = st.moot_by,
            State::Stale => item.stale_by = st.stale_by,
            State::Conflict => item.conflict_with = st.conflict_with,
            State::Pending => {}
        }
        (item.chats, item.flagged_replies) = chat_counts(store, id, &st.id);
        item.id = st.id;
        items.push(item);
    }
    Ok(Summary { header, items })
}

/// The newest answer of the decision with one of these actions.
fn last<'a>(answers: &'a [Answer], decision: &str, actions: &[&str]) -> Option<&'a Answer> {
    answers
        .iter()
        .rfind(|a| a.decision == decision && actions.contains(&a.action.as_str()))
}

/// The user questions and the flagged AI replies of one decision.
fn chat_counts(store: &Store, id: &str, decision: &str) -> (usize, usize) {
    let lines = store.load_chat(id, decision).unwrap_or_default();
    let chats = lines.iter().filter(|l| l.role == "user").count();
    let flagged = lines
        .iter()
        .filter(|l| l.role == "ai" && l.flag.is_some())
        .count();
    (chats, flagged)
}
