//! Turns the changes of one answer into short messages (FR-032).

use forkdeck_core::cascade::{Change, State};

use super::text;

/// One line for one change. After an undo, a change back to an earlier state reads "returns to".
pub fn change_line(c: &Change, undo: bool) -> String {
    let (id, by, from, to) = (&c.id, &c.by, c.from.as_str(), c.to.as_str());
    match c.to {
        State::Moot => text::cascade::moot(id, by),
        State::Implied => text::cascade::implied(id, by),
        State::Stale => text::cascade::stale(id, by),
        State::Conflict => text::cascade::conflict(id, by),
        _ if undo || matches!(c.from, State::Moot | State::Stale | State::Conflict) => {
            text::cascade::back(id, to, from)
        }
        _ => text::cascade::other(id, from, to),
    }
}

/// The toast text for one answer. It leaves out the item that the user acted on,
/// except for the head of an undo.
pub fn toast_for(decision: &str, action: &str, changes: &[Change]) -> String {
    let undo = action == "undo";
    let others: Vec<&Change> = changes.iter().filter(|c| c.id != decision).collect();
    let head = match action {
        "undo" => text::cascade::undone(decision),
        "accept_implied" => text::cascade::accepted(decision),
        "reject_implied" => text::cascade::rejected(decision),
        _ => String::new(),
    };
    let body = if others.is_empty() {
        text::toast::NONE.to_string()
    } else {
        std::iter::once(text::cascade::count(others.len()))
            .chain(others.iter().map(|c| change_line(c, undo)))
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };
    if head.is_empty() {
        body
    } else {
        format!("{head} {body}")
    }
}
