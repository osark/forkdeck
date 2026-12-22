//! Derives the state of every decision from the session and the answer log.

use std::collections::{BTreeSet, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::model::{Answer, Session};

/// The rail state of one decision. The browser adds the "current" overlay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Pending,
    Decided,
    Verified,
    Deferred,
    Moot,
    Implied,
    Stale,
    Conflict,
}

impl State {
    /// The name in the JSON and in the ledger.
    pub fn as_str(self) -> &'static str {
        match self {
            State::Pending => "pending",
            State::Decided => "decided",
            State::Verified => "verified",
            State::Deferred => "deferred",
            State::Moot => "moot",
            State::Implied => "implied",
            State::Stale => "stale",
            State::Conflict => "conflict",
        }
    }
}

/// The derived state of one decision.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemState {
    pub id: String,
    pub state: State,
    pub answer: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub owner: String,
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
    pub level: usize,
    pub upstream: Vec<String>,
    pub downstream: Vec<String>,
}

#[derive(Clone, Default, PartialEq)]
enum Kind {
    #[default]
    None,
    Pick,
    Defer,
}

/// The active answer of one item after step 1.
#[derive(Clone, Default)]
struct Active<'a> {
    kind: Kind,
    option: &'a str,
    owner: &'a str,
    seq: i64,
    verified: bool,
}

/// A pure function: no I/O and no clock. It returns one state per decision, in input order.
pub fn derive(s: &Session, answers: &[Answer]) -> Vec<ItemState> {
    let n = s.decisions.len();
    let index: HashMap<&str, usize> = s
        .decisions
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.as_str(), i))
        .collect();

    // Step 1: the active answer of each item.
    let mut act = vec![Active::default(); n];
    // The seq of the last entry that changed the answer of each item.
    let mut last_seq = vec![0i64; n];
    for (i, d) in s.decisions.iter().enumerate() {
        if d.status == "decided" && !d.preset_answer.is_empty() {
            act[i].kind = Kind::Pick;
            act[i].option = &d.preset_answer;
        } else if d.status == "verified" {
            act[i].verified = true;
        }
    }
    let mut rejections: Vec<(&str, &str, i64)> = Vec::new();
    for a in answers {
        let Some(&i) = index.get(a.decision.as_str()) else {
            continue;
        };
        let next = Active {
            seq: a.seq,
            ..Active::default()
        };
        act[i] = match a.action.as_str() {
            "pick" | "accept_implied" => Active {
                kind: Kind::Pick,
                option: &a.option,
                ..next
            },
            "defer" => Active {
                kind: Kind::Defer,
                owner: &a.owner,
                ..next
            },
            "undo" => next,
            "reject_implied" => {
                rejections.push((&a.decision, &a.implied_by, a.seq));
                continue;
            }
            _ => continue,
        };
        last_seq[i] = a.seq;
    }

    // Edges and order. `up` holds the depends_on and implies sources.
    let mut up = vec![Vec::new(); n];
    let mut down = vec![Vec::new(); n];
    let mut add_edge = |from: usize, to: usize| {
        if !up[to].contains(&from) {
            up[to].push(from);
            down[from].push(to);
        }
    };
    for (i, d) in s.decisions.iter().enumerate() {
        for l in &d.depends_on {
            if let Some(&j) = index.get(l.id.as_str())
                && j != i
            {
                add_edge(j, i);
            }
        }
        for im in d.options.iter().flat_map(|o| &o.implies) {
            if let Some(&j) = index.get(im.id.as_str())
                && j != i
            {
                add_edge(i, j);
            }
        }
    }
    let order = topo_order(&up, &down);
    let mut level = vec![0usize; n];
    for &i in &order {
        for l in &s.decisions[i].depends_on {
            if let Some(&j) = index.get(l.id.as_str()) {
                level[i] = level[i].max(level[j] + 1);
            }
        }
    }

    // Step 2: walk in topological order.
    let mut out = vec![ItemState::default(); n];
    let mut is_moot = vec![false; n];
    for &i in &order {
        let d = &s.decisions[i];
        let mut st = ItemState {
            id: d.id.clone(),
            level: level[i],
            ..ItemState::default()
        };

        // 2.1 Moot check.
        let moot_by = d
            .depends_on
            .iter()
            .find(|l| {
                index.get(l.id.as_str()).is_some_and(|&j| {
                    is_moot[j]
                        || (!l.on.is_empty()
                            && act[j].kind == Kind::Pick
                            && !l.on.iter().any(|k| k == act[j].option))
                })
            })
            .map_or("", |l| l.id.as_str());
        is_moot[i] = !moot_by.is_empty();

        // 2.2 Implication collect: (source, key). The sources come in input order.
        let mut coll: Vec<(&str, &str)> = Vec::new();
        for (j, src) in s.decisions.iter().enumerate() {
            if j == i || act[j].kind != Kind::Pick || is_moot[j] {
                continue;
            }
            for o in src.options.iter().filter(|o| o.key == act[j].option) {
                for im in &o.implies {
                    let rejected = rejections
                        .iter()
                        .any(|&(item, by, seq)| item == d.id && by == src.id && seq > act[j].seq);
                    if im.id == d.id && !rejected {
                        coll.push((&src.id, &im.option));
                    }
                }
            }
        }

        // 2.3 Resolve the state.
        let a = &act[i];
        let has_answer = a.kind != Kind::None || a.verified;
        let mut stale_by = "";
        if has_answer && is_moot[i] {
            stale_by = moot_by;
        } else if has_answer
            && let Some(l) = d.depends_on.iter().find(|l| {
                index
                    .get(l.id.as_str())
                    .is_some_and(|&j| last_seq[j] > a.seq)
            })
        {
            stale_by = &l.id;
        }
        let differ = if a.option.is_empty() {
            Vec::new()
        } else {
            unique(coll.iter().filter(|p| p.1 != a.option).map(|p| p.0))
        };
        if is_moot[i] && !has_answer {
            st.state = State::Moot;
        } else if !stale_by.is_empty() {
            st.state = State::Stale;
            st.stale_by = stale_by.into();
        } else if a.kind == Kind::Pick && !differ.is_empty() {
            st.state = State::Conflict;
            st.conflict_with = differ;
        } else if a.kind == Kind::Pick {
            st.state = State::Decided;
        } else if a.verified {
            st.state = State::Verified;
        } else if a.kind == Kind::Defer {
            st.state = State::Deferred;
        } else if unique(coll.iter().map(|p| p.1)).len() >= 2 {
            st.state = State::Conflict;
            st.conflict_with = unique(coll.iter().map(|p| p.0));
        } else if let Some(&(_, key)) = coll.first() {
            st.state = State::Implied;
            st.implied_option = key.into();
            st.implied_by = unique(coll.iter().map(|p| p.0));
        }
        if is_moot[i] {
            st.moot_by = moot_by.into();
        }
        if a.kind == Kind::Pick {
            st.answer = a.option.into();
        }
        if a.kind == Kind::Defer {
            st.owner = a.owner.into();
        }
        out[i] = st;
    }

    // Upstream and downstream are transitive, in input order.
    let names = |start, edges: &[Vec<usize>]| -> Vec<String> {
        closure(start, edges)
            .into_iter()
            .map(|j| s.decisions[j].id.clone())
            .collect()
    };
    for (i, st) in out.iter_mut().enumerate() {
        st.upstream = names(i, &up);
        st.downstream = names(i, &down);
    }
    out
}

/// The values in their first order, with no repeats.
fn unique<'a>(values: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in values {
        if !out.iter().any(|x| x == v) {
            out.push(v.into());
        }
    }
    out
}

/// Kahn's algorithm. Ties go to the input order. Items in a cycle come last.
fn topo_order(up: &[Vec<usize>], down: &[Vec<usize>]) -> Vec<usize> {
    let n = up.len();
    let mut left: Vec<usize> = up.iter().map(Vec::len).collect();
    let mut done = vec![false; n];
    let mut order = Vec::with_capacity(n);
    while order.len() < n {
        if let Some(i) = (0..n).find(|&i| !done[i] && left[i] == 0) {
            done[i] = true;
            order.push(i);
            for &d in &down[i] {
                left[d] = left[d].saturating_sub(1);
            }
        } else {
            for (i, seen) in done.iter_mut().enumerate() {
                if !*seen {
                    *seen = true;
                    order.push(i);
                }
            }
        }
    }
    order
}

fn closure(start: usize, edges: &[Vec<usize>]) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        for &j in &edges[i] {
            if j != start && seen.insert(j) {
                stack.push(j);
            }
        }
    }
    seen
}

/// One item whose state differs between two derivations (FR-032).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    pub id: String,
    pub from: State,
    pub to: State,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub by: String,
}

/// One entry for each item whose state differs, in the order of `after`.
pub fn changes(before: &[ItemState], after: &[ItemState]) -> Vec<Change> {
    let old: HashMap<&str, State> = before.iter().map(|b| (b.id.as_str(), b.state)).collect();
    after
        .iter()
        .filter_map(|a| {
            let from = *old.get(a.id.as_str())?;
            (from != a.state).then(|| Change {
                id: a.id.clone(),
                from,
                to: a.state,
                by: cause_of(a),
            })
        })
        .collect()
}

fn cause_of(s: &ItemState) -> String {
    match s.state {
        State::Implied => s.implied_by.first().cloned().unwrap_or_default(),
        State::Moot => s.moot_by.clone(),
        State::Stale => s.stale_by.clone(),
        State::Conflict => s.conflict_with.first().cloned().unwrap_or_default(),
        _ => String::new(),
    }
}

/// The progress text of FR-009.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counter {
    pub done: usize,
    pub left: usize,
    pub total: usize,
}

/// Done: decided, verified, deferred, moot. Left: pending, implied, stale, conflict.
pub fn count(states: &[ItemState]) -> Counter {
    let done = states
        .iter()
        .filter(|s| {
            matches!(
                s.state,
                State::Decided | State::Verified | State::Deferred | State::Moot
            )
        })
        .count();
    Counter {
        done,
        left: states.len() - done,
        total: states.len(),
    }
}

impl fmt::Display for Counter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {} · {} left", self.done, self.total, self.left)
    }
}
