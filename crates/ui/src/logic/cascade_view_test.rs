use forkdeck_core::cascade::{Change, State};

use super::cascade_view::*;

fn ch(id: &str, from: State, to: State, by: &str) -> Change {
    Change {
        id: id.into(),
        from,
        to,
        by: by.into(),
    }
}

use State::{Conflict, Decided, Implied, Moot, Pending, Stale};

#[test]
fn names_the_item_and_the_cause() {
    let line = |c| change_line(&c, false);
    assert_eq!(
        line(ch("D03", Pending, Moot, "D01")),
        "D03 is moot because of D01."
    );
    assert_eq!(
        line(ch("D04", Pending, Implied, "D01")),
        "D04 is implied by D01. Accept or reject it."
    );
    assert_eq!(
        line(ch("D05", Decided, Stale, "D01")),
        "D05 is stale because D01 changed."
    );
    assert_eq!(
        line(ch("D06", Decided, Conflict, "D02")),
        "D06 conflicts with D02."
    );
    assert_eq!(line(ch("D03", Pending, Moot, "")), "D03 is moot.");
    assert_eq!(
        line(ch("D06", Decided, Conflict, "")),
        "D06 has a conflict."
    );
}

#[test]
fn says_that_an_item_returns() {
    assert_eq!(
        change_line(&ch("D03", Moot, Pending, "D01"), true),
        "D03 returns to pending (was moot)."
    );
    assert_eq!(
        change_line(&ch("D05", Stale, Decided, ""), true),
        "D05 returns to decided (was stale)."
    );
}

#[test]
fn toast_skips_the_acted_item_and_counts() {
    let m = toast_for(
        "D01",
        "pick",
        &[
            ch("D01", Pending, Decided, ""),
            ch("D03", Pending, Moot, "D01"),
        ],
    );
    assert_eq!(m, "D03 is moot because of D01.");
    let m = toast_for(
        "D01",
        "pick",
        &[
            ch("D03", Pending, Moot, "D01"),
            ch("D05", Decided, Stale, "D01"),
        ],
    );
    assert_eq!(
        m,
        "2 items changed. D03 is moot because of D01. D05 is stale because D01 changed."
    );
    assert_eq!(
        toast_for("D01", "pick", &[ch("D01", Pending, Decided, "")]),
        "No other item changed."
    );
}

#[test]
fn toast_names_the_item_after_undo_accept_and_reject() {
    let m = toast_for(
        "D01",
        "undo",
        &[
            ch("D01", Decided, Pending, ""),
            ch("D03", Moot, Pending, "D01"),
            ch("D05", Stale, Decided, ""),
        ],
    );
    assert_eq!(
        m,
        "D01 is open again. 2 items changed. D03 returns to pending (was moot). D05 returns to decided (was stale)."
    );
    assert_eq!(
        toast_for("D01", "undo", &[ch("D01", Decided, Pending, "")]),
        "D01 is open again. No other item changed."
    );
    assert_eq!(
        toast_for("D04", "accept_implied", &[ch("D04", Implied, Decided, "")]),
        "D04 accepted. No other item changed."
    );
    assert_eq!(
        toast_for("D04", "reject_implied", &[ch("D04", Implied, Pending, "")]),
        "D04 rejected. No other item changed."
    );
}
