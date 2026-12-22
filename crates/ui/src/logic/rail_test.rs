use super::rail::*;

fn item(id: &str, state: State) -> Item {
    Item {
        id: id.into(),
        state,
        ..Default::default()
    }
}

fn many(n: usize, level_of: impl Fn(usize) -> usize) -> Vec<Item> {
    (0..n)
        .map(|i| Item {
            level: level_of(i),
            ..item(&format!("D{:02}", i + 1), State::Pending)
        })
        .collect()
}

fn groups(items: &[Item], current: &str) -> Vec<Group> {
    match build_rail(items, current) {
        Rail::Groups(g) => g,
        Rail::Items(_) => panic!("mode"),
    }
}

fn segments(items: &[Item], current: &str) -> Vec<Segment> {
    match build_rail(items, current) {
        Rail::Items(s) => s,
        Rail::Groups(_) => panic!("mode"),
    }
}

#[test]
fn every_state_has_a_unique_shape_and_a_label() {
    let shapes: std::collections::BTreeSet<_> = STATES.into_iter().map(state_shape).collect();
    assert_eq!(shapes.len(), STATES.len());
    for s in STATES {
        assert!(!state_label(s, "", "").is_empty());
    }
}

#[test]
fn labels_hold_the_owner_and_the_option() {
    assert_eq!(state_label(State::Deferred, "Sam", ""), "Deferred: Sam");
    assert_eq!(state_label(State::Implied, "", "B"), "Implied: B, accept?");
}

#[test]
fn counter_reads_done_of_total_and_left() {
    let states = [
        State::Decided,
        State::Verified,
        State::Deferred,
        State::Moot,
        State::Pending,
        State::Implied,
        State::Stale,
        State::Conflict,
        State::Pending,
        State::Pending,
        State::Pending,
    ];
    let items: Vec<Item> = states.into_iter().map(|s| item("D", s)).collect();
    assert_eq!(counter(&items), "4 of 11 · 7 left");
}

#[test]
fn aria_labels() {
    let implied = Item {
        implied_option: "B".into(),
        implied_by: vec!["D03".into()],
        ..item("D05", State::Implied)
    };
    assert_eq!(aria_label(&implied, false), "D05, implied B by D03");
    let decided = Item {
        answer: "A".into(),
        ..item("D01", State::Decided)
    };
    assert_eq!(aria_label(&decided, false), "D01, decided A");
    let moot = Item {
        moot_by: "D01".into(),
        ..item("D02", State::Moot)
    };
    assert_eq!(aria_label(&moot, false), "D02, moot by D01");
    let stale = Item {
        stale_by: "D01".into(),
        answer: "A".into(),
        ..item("D03", State::Stale)
    };
    assert_eq!(aria_label(&stale, false), "D03, stale A, changed by D01");
    let conflict = Item {
        conflict_with: vec!["D01".into(), "D02".into()],
        ..item("D04", State::Conflict)
    };
    assert_eq!(aria_label(&conflict, false), "D04, conflict with D01, D02");
    assert_eq!(
        aria_label(&item("D06", State::Pending), true),
        "D06, pending, current"
    );
}

#[test]
fn one_segment_for_each_item_up_to_24_items() {
    let s = segments(&many(24, |_| 0), "D03");
    assert_eq!(s.len(), 24);
    assert!(s[2].current);
    assert_eq!(s.iter().filter(|s| s.current).count(), 1);
}

#[test]
fn segments_keep_the_input_order() {
    let items = ["D09", "D01", "D05"].map(|id| item(id, State::Pending));
    let ids: Vec<String> = segments(&items, "")
        .into_iter()
        .map(|s| s.item.id)
        .collect();
    assert_eq!(ids, ["D09", "D01", "D05"]);
}

#[test]
fn groups_by_level_above_24_items() {
    let g = groups(&many(25, |i| usize::from(i >= 10)), "D01");
    let labels: Vec<&str> = g.iter().map(|g| g.label.as_str()).collect();
    assert_eq!(labels, ["L0", "L1", "L1"]);
    let sizes: Vec<usize> = g.iter().map(|g| g.items.len()).collect();
    assert_eq!(sizes, [10, 12, 3]);
}

#[test]
fn splits_a_level_into_chunks_of_12() {
    let g = groups(&many(30, |_| 0), "D01");
    let sizes: Vec<usize> = g.iter().map(|g| g.items.len()).collect();
    assert_eq!(sizes, [12, 12, 6]);
    assert!(g.iter().all(|g| g.level == 0));
}

#[test]
fn counts_the_items_of_each_state_in_a_group() {
    let mut items = many(25, |_| 0);
    items[0].state = State::Decided;
    items[1].state = State::Decided;
    items[2].state = State::Conflict;
    let g = groups(&items, "D20");
    assert_eq!(g[0].counts["decided"], 2);
    assert_eq!(g[0].counts["conflict"], 1);
    assert_eq!(g[0].counts["pending"], 9);
}

#[test]
fn expands_only_the_group_of_the_current_item() {
    let g = groups(&many(30, |_| 0), "D14");
    let open: Vec<bool> = g.iter().map(|g| g.expanded).collect();
    assert_eq!(open, [false, true, false]);
}

#[test]
fn next_open_id_wraps_and_skips_the_current_item() {
    let list = [
        item("D01", State::Decided),
        item("D02", State::Pending),
        item("D03", State::Decided),
        item("D04", State::Stale),
    ];
    assert_eq!(next_open_id(&list, "D01"), "D02");
    assert_eq!(next_open_id(&list, "D02"), "D04");
    assert_eq!(next_open_id(&list, "D04"), "D02");
    let done = [item("D01", State::Decided), item("D02", State::Deferred)];
    assert_eq!(next_open_id(&done, "D01"), "");
}

#[test]
fn group_target_is_the_first_open_item() {
    let group = |items: Vec<Item>| Group {
        label: "L0".into(),
        level: 0,
        items,
        counts: Default::default(),
        expanded: false,
    };
    let g = group(vec![
        item("D01", State::Decided),
        item("D02", State::Pending),
        item("D03", State::Pending),
    ]);
    assert_eq!(group_target(&g), "D02");
    let g = group(vec![item("D01", State::Decided), item("D02", State::Moot)]);
    assert_eq!(group_target(&g), "D01");
    assert_eq!(group_target(&group(vec![])), "");
}
