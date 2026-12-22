//! Rail logic: states, labels, counter, and grouping.

use std::collections::{BTreeMap, BTreeSet};

pub use forkdeck_core::cascade::{ItemState as Item, State};

use super::text;

pub const STATES: [State; 8] = [
    State::Pending,
    State::Decided,
    State::Verified,
    State::Deferred,
    State::Moot,
    State::Implied,
    State::Stale,
    State::Conflict,
];

pub const GROUP_THRESHOLD: usize = 24;
pub const CHUNK_SIZE: usize = 12;

pub fn state_shape(s: State) -> &'static str {
    match s {
        State::Pending => "hollow-circle",
        State::Decided => "filled-circle",
        State::Verified => "filled-check",
        State::Deferred => "hatched-person",
        State::Moot => "struck-dim",
        State::Implied => "dotted-circle",
        State::Stale => "filled-clock",
        State::Conflict => "triangle",
    }
}

/// The label of a state. An empty `owner` or `option` means none.
pub fn state_label(s: State, owner: &str, option: &str) -> String {
    let label = match s {
        State::Deferred if !owner.is_empty() => return format!("Deferred: {owner}"),
        State::Implied if !option.is_empty() => return format!("Implied: {option}, accept?"),
        State::Implied => "Implied, accept?",
        State::Pending => "Pending",
        State::Decided => "Decided",
        State::Verified => "Verified",
        State::Deferred => "Deferred",
        State::Moot => "Moot",
        State::Stale => "Stale",
        State::Conflict => "Conflict",
    };
    label.to_string()
}

fn is_open(s: State) -> bool {
    matches!(
        s,
        State::Pending | State::Implied | State::Stale | State::Conflict
    )
}

pub fn counter(items: &[Item]) -> String {
    let left = items.iter().filter(|i| is_open(i.state)).count();
    text::counter(items.len() - left, items.len(), left)
}

pub fn aria_label(i: &Item, current: bool) -> String {
    let id = &i.id;
    let after = |prefix: &str, v: &str| {
        if v.is_empty() {
            String::new()
        } else {
            format!("{prefix}{v}")
        }
    };
    let mut label = match i.state {
        State::Implied => format!(
            "{id}, implied {} by {}",
            i.implied_option,
            i.implied_by.join(", ")
        ),
        State::Decided | State::Verified => {
            format!("{id}, {}{}", i.state.as_str(), after(" ", &i.answer))
        }
        State::Moot => format!("{id}, moot{}", after(" by ", &i.moot_by)),
        State::Stale => format!(
            "{id}, stale{}{}",
            after(" ", &i.answer),
            after(", changed by ", &i.stale_by)
        ),
        State::Conflict => format!(
            "{id}, conflict{}",
            after(" with ", &i.conflict_with.join(", "))
        ),
        _ => format!("{id}, {}", i.state.as_str()),
    };
    if current {
        label.push_str(", current");
    }
    label
}

#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub item: Item,
    pub current: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub label: String,
    pub level: usize,
    pub items: Vec<Item>,
    /// The number of items for each state name. A state with no item has no entry.
    pub counts: BTreeMap<&'static str, usize>,
    pub expanded: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Rail {
    Items(Vec<Segment>),
    Groups(Vec<Group>),
}

pub fn build_rail(items: &[Item], current_id: &str) -> Rail {
    if items.len() <= GROUP_THRESHOLD {
        return Rail::Items(
            items
                .iter()
                .map(|item| Segment {
                    item: item.clone(),
                    current: item.id == current_id,
                })
                .collect(),
        );
    }
    let levels: BTreeSet<usize> = items.iter().map(|i| i.level).collect();
    let mut groups = Vec::new();
    for level in levels {
        let at: Vec<&Item> = items.iter().filter(|i| i.level == level).collect();
        for chunk in at.chunks(CHUNK_SIZE) {
            let mut counts = BTreeMap::new();
            for i in chunk {
                *counts.entry(i.state.as_str()).or_insert(0) += 1;
            }
            groups.push(Group {
                label: format!("L{level}"),
                level,
                items: chunk.iter().map(|&i| i.clone()).collect(),
                counts,
                expanded: chunk.iter().any(|i| i.id == current_id),
            });
        }
    }
    Rail::Groups(groups)
}

#[allow(dead_code)] // The Svelte app has it too, and also does not call it.
/// The ids to highlight on hover or focus: the upstream and the downstream of an item.
pub fn related(i: &Item) -> (&[String], &[String]) {
    (&i.upstream, &i.downstream)
}

/// The full label of an item. The server reads the owner from the answer log.
pub fn item_label(i: &Item) -> String {
    state_label(i.state, &i.owner, &i.implied_option)
}

/// The next item after `from` (wrapping) that needs an answer. Empty when none.
pub fn next_open_id(list: &[Item], from: &str) -> String {
    let order: Vec<&Item> = match list.iter().position(|i| i.id == from) {
        Some(at) => list[at + 1..].iter().chain(&list[..at]).collect(),
        None => list.iter().collect(),
    };
    order
        .iter()
        .find(|i| is_open(i.state))
        .map(|i| i.id.clone())
        .unwrap_or_default()
}

/// Where the group picker sends the user: the first open item, else the first item.
pub fn group_target(g: &Group) -> String {
    g.items
        .iter()
        .find(|i| is_open(i.state))
        .or_else(|| g.items.first())
        .map(|i| i.id.clone())
        .unwrap_or_default()
}
