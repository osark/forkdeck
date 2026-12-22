use std::fs;
use std::path::PathBuf;

use crate::cascade::{Change, ItemState, State, changes, count, derive};
use crate::model::{Answer, Choice, Decision, Implication, Link, SCHEMA_VERSION, Session};
use crate::test_support::{load_answers, load_fixture, testdata};

#[derive(Default)]
struct Spec {
    id: &'static str,
    deps: Vec<Link>,
    implies: Vec<(&'static str, Implication)>,
    status: &'static str,
    preset: &'static str,
}

fn item(id: &'static str) -> Spec {
    Spec {
        id,
        ..Spec::default()
    }
}

impl Spec {
    fn dep(mut self, id: &str, on: &[&str]) -> Self {
        let on = on.iter().map(|s| (*s).into()).collect();
        self.deps.push(Link { id: id.into(), on });
        self
    }
    fn imp(mut self, key: &'static str, id: &str, option: &str) -> Self {
        let im = Implication {
            id: id.into(),
            option: option.into(),
        };
        self.implies.push((key, im));
        self
    }
    fn preset(mut self, status: &'static str, preset: &'static str) -> Self {
        (self.status, self.preset) = (status, preset);
        self
    }
}

fn build(specs: Vec<Spec>) -> Session {
    let decisions = specs
        .into_iter()
        .map(|sp| Decision {
            id: sp.id.into(),
            title: sp.id.into(),
            status: sp.status.into(),
            preset_answer: sp.preset.into(),
            options: ["A", "B"]
                .iter()
                .map(|k| Choice {
                    key: (*k).into(),
                    implies: sp
                        .implies
                        .iter()
                        .filter(|p| p.0 == *k)
                        .map(|p| p.1.clone())
                        .collect(),
                    ..Choice::default()
                })
                .collect(),
            depends_on: sp.deps,
            ..Decision::default()
        })
        .collect();
    Session {
        schema: SCHEMA_VERSION.into(),
        title: "t".into(),
        input: "i".into(),
        decisions,
        ..Session::default()
    }
}

#[derive(Default)]
struct Log(Vec<Answer>);

impl Log {
    fn add(mut self, id: &str, action: &str, set: impl FnOnce(&mut Answer)) -> Self {
        let mut a = Answer {
            seq: self.0.len() as i64 + 1,
            decision: id.into(),
            action: action.into(),
            ..Answer::default()
        };
        set(&mut a);
        self.0.push(a);
        self
    }
    fn pick(self, id: &str, key: &str) -> Self {
        self.add(id, "pick", |a| a.option = key.into())
    }
    fn accept(self, id: &str, key: &str, by: &str) -> Self {
        self.add(id, "accept_implied", |a| {
            a.option = key.into();
            a.implied_by = by.into();
        })
    }
    fn reject(self, id: &str, by: &str) -> Self {
        self.add(id, "reject_implied", |a| a.implied_by = by.into())
    }
    fn undo(self, id: &str) -> Self {
        self.add(id, "undo", |_| {})
    }
    fn defer(self, id: &str, owner: &str) -> Self {
        self.add(id, "defer", |a| a.owner = owner.into())
    }
}

fn log() -> Log {
    Log::default()
}

fn get(st: &[ItemState], id: &str) -> ItemState {
    st.iter().find(|s| s.id == id).expect(id).clone()
}

#[track_caller]
fn want(st: &[ItemState], id: &str, state: State) -> ItemState {
    let s = get(st, id);
    assert_eq!(s.state, state, "{id}: {s:?}");
    s
}

#[test]
fn rule10_pending() {
    want(
        &derive(&build(vec![item("D01")]), &[]),
        "D01",
        State::Pending,
    );
}

#[test]
fn rule5_decided() {
    let st = derive(&build(vec![item("D01")]), &log().pick("D01", "B").0);
    assert_eq!(want(&st, "D01", State::Decided).answer, "B");
}

#[test]
fn preset_decided() {
    let st = derive(&build(vec![item("D01").preset("decided", "A")]), &[]);
    assert_eq!(want(&st, "D01", State::Decided).answer, "A");
}

#[test]
fn rule6_verified() {
    let st = derive(&build(vec![item("D01").preset("verified", "")]), &[]);
    want(&st, "D01", State::Verified);
}

#[test]
fn verified_overridden_by_pick() {
    let s = build(vec![item("D01").preset("verified", "")]);
    want(
        &derive(&s, &log().pick("D01", "A").0),
        "D01",
        State::Decided,
    );
}

#[test]
fn rule7_deferred() {
    let st = derive(&build(vec![item("D01")]), &log().defer("D01", "Sam").0);
    let s = want(&st, "D01", State::Deferred);
    assert_eq!((s.owner.as_str(), s.answer.as_str()), ("Sam", ""));
}

#[test]
fn rule1_moot() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &["A"])]);
    let st = derive(&s, &log().pick("D01", "B").0);
    assert_eq!(want(&st, "D02", State::Moot).moot_by, "D01");
}

#[test]
fn moot_needs_on() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &[])]);
    want(
        &derive(&s, &log().pick("D01", "B").0),
        "D02",
        State::Pending,
    );
}

#[test]
fn pending_or_deferred_upstream_is_not_moot() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &["A"])]);
    want(&derive(&s, &[]), "D02", State::Pending);
    want(
        &derive(&s, &log().defer("D01", "x").0),
        "D02",
        State::Pending,
    );
}

#[test]
fn moot_matching_option_is_not_moot() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &["A"])]);
    want(
        &derive(&s, &log().pick("D01", "A").0),
        "D02",
        State::Pending,
    );
}

#[test]
fn moot_spreads_down() {
    let s = build(vec![
        item("D01"),
        item("D02").dep("D01", &["A"]),
        item("D03").dep("D02", &["A"]),
    ]);
    let st = derive(&s, &log().pick("D01", "B").0);
    want(&st, "D02", State::Moot);
    assert_eq!(want(&st, "D03", State::Moot).moot_by, "D02");
}

#[test]
fn rule2_moot_with_answer_is_stale() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &["A"])]);
    let st = derive(&s, &log().pick("D02", "A").pick("D01", "B").0);
    let d = want(&st, "D02", State::Stale);
    assert_eq!((d.stale_by.as_str(), d.answer.as_str()), ("D01", "A"));
}

#[test]
fn rule3_stale_after_upstream_change() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &[])]);
    let l = log().pick("D01", "A").pick("D02", "A");
    want(&derive(&s, &l.0), "D02", State::Decided);
    let d = want(&derive(&s, &l.pick("D01", "B").0), "D02", State::Stale);
    assert_eq!((d.stale_by.as_str(), d.answer.as_str()), ("D01", "A"));
}

#[test]
fn stale_clears_when_reanswered() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &[])]);
    let l = log()
        .pick("D01", "A")
        .pick("D02", "A")
        .pick("D01", "B")
        .pick("D02", "B");
    want(&derive(&s, &l.0), "D02", State::Decided);
}

fn implied_pair() -> Session {
    build(vec![item("D01").imp("A", "D02", "B"), item("D02")])
}

#[test]
fn rule9_implied() {
    let st = derive(&implied_pair(), &log().pick("D01", "A").0);
    let d = want(&st, "D02", State::Implied);
    assert_eq!(d.implied_option, "B");
    assert_eq!(d.implied_by, ["D01"]);
}

#[test]
fn implied_needs_matching_option() {
    want(
        &derive(&implied_pair(), &log().pick("D01", "B").0),
        "D02",
        State::Pending,
    );
}

#[test]
fn accept_implied_becomes_decided() {
    let l = log().pick("D01", "A").accept("D02", "B", "D01");
    let st = derive(&implied_pair(), &l.0);
    assert_eq!(want(&st, "D02", State::Decided).answer, "B");
}

#[test]
fn reject_implied_returns_to_pending() {
    let l = log().pick("D01", "A").reject("D02", "D01");
    want(&derive(&implied_pair(), &l.0), "D02", State::Pending);
}

#[test]
fn reject_before_source_answer_is_ignored() {
    let l = log()
        .pick("D01", "A")
        .reject("D02", "D01")
        .pick("D01", "B")
        .pick("D01", "A");
    want(&derive(&implied_pair(), &l.0), "D02", State::Implied);
}

#[test]
fn implication_from_moot_source_is_skipped() {
    let s = build(vec![
        item("D01"),
        item("D02").dep("D01", &["A"]).imp("A", "D03", "B"),
        item("D03"),
    ]);
    let st = derive(&s, &log().pick("D02", "A").pick("D01", "B").0);
    want(&st, "D02", State::Stale);
    want(&st, "D03", State::Pending);
}

#[test]
fn rule8_conflict_two_implications() {
    let s = build(vec![
        item("D01").imp("A", "D03", "A"),
        item("D02").imp("A", "D03", "B"),
        item("D03"),
    ]);
    let st = derive(&s, &log().pick("D01", "A").pick("D02", "A").0);
    assert_eq!(
        want(&st, "D03", State::Conflict).conflict_with,
        ["D01", "D02"]
    );
}

#[test]
fn two_implications_same_key_is_implied() {
    let s = build(vec![
        item("D01").imp("A", "D03", "B"),
        item("D02").imp("A", "D03", "B"),
        item("D03"),
    ]);
    let st = derive(&s, &log().pick("D01", "A").pick("D02", "A").0);
    assert_eq!(want(&st, "D03", State::Implied).implied_by, ["D01", "D02"]);
}

#[test]
fn rule4_conflict_with_active_pick() {
    let st = derive(&implied_pair(), &log().pick("D02", "A").pick("D01", "A").0);
    let d = want(&st, "D02", State::Conflict);
    assert_eq!(d.answer, "A");
    assert_eq!(d.conflict_with, ["D01"]);
}

#[test]
fn pick_matching_implication_is_decided() {
    let l = log().pick("D02", "B").pick("D01", "A");
    want(&derive(&implied_pair(), &l.0), "D02", State::Decided);
}

#[test]
fn stale_beats_conflict() {
    let s = build(vec![
        item("D01").imp("A", "D02", "B"),
        item("D02").dep("D01", &[]),
    ]);
    let st = derive(&s, &log().pick("D02", "A").pick("D01", "A").0);
    want(&st, "D02", State::Stale);
}

#[test]
fn cascade_never_removes_answer() {
    let s = build(vec![
        item("D01").imp("A", "D02", "B"),
        item("D02").dep("D01", &["B"]),
        item("D03").dep("D01", &[]),
    ]);
    let l = log().pick("D02", "A").pick("D03", "B").pick("D01", "A");
    let st = derive(&s, &l.0);
    for id in ["D02", "D03"] {
        assert!(!get(&st, id).answer.is_empty(), "{id} lost its answer");
    }
}

#[test]
fn undo_replay() {
    let s = build(vec![
        item("D01").imp("A", "D02", "B"),
        item("D02"),
        item("D03").dep("D01", &["A"]),
    ]);
    want(&derive(&s, &log().pick("D01", "B").0), "D03", State::Moot);
    let l = log().pick("D01", "A");
    let st = derive(&s, &l.0);
    want(&st, "D02", State::Implied);
    want(&st, "D03", State::Pending);
    let st = derive(&s, &l.undo("D01").0);
    for id in ["D01", "D02", "D03"] {
        want(&st, id, State::Pending);
    }
}

#[test]
fn undo_on_moot() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &["A"])]);
    let l = log().pick("D01", "B");
    want(&derive(&s, &l.0), "D02", State::Moot);
    want(&derive(&s, &l.undo("D01").0), "D02", State::Pending);
}

#[test]
fn undo_removes_preset() {
    let s = build(vec![item("D01").preset("decided", "A")]);
    want(&derive(&s, &log().undo("D01").0), "D01", State::Pending);
}

#[test]
fn new_pick_after_undo_makes_downstream_stale() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &[])]);
    let l = log()
        .pick("D01", "A")
        .pick("D02", "A")
        .undo("D01")
        .pick("D01", "A");
    want(&derive(&s, &l.0), "D02", State::Stale);
}

#[test]
fn derive_is_pure() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &["A"])]);
    let l = log().pick("D01", "B");
    let before = (s.clone(), l.0.clone());
    assert_eq!(derive(&s, &l.0), derive(&s, &l.0));
    assert_eq!((s, l.0), before);
}

#[test]
fn input_order_kept() {
    // D02 is first but depends on D01.
    let s = build(vec![item("D02").dep("D01", &["A"]), item("D01")]);
    let st = derive(&s, &log().pick("D01", "B").0);
    assert_eq!((st[0].id.as_str(), st[1].id.as_str()), ("D02", "D01"));
    want(&st, "D02", State::Moot);
}

#[test]
fn level_upstream_downstream() {
    let s = build(vec![
        item("D01"),
        item("D02").dep("D01", &[]),
        item("D03").dep("D02", &[]),
        item("D04").dep("D01", &[]).dep("D03", &[]),
        item("D05"),
    ]);
    let st = derive(&s, &[]);
    for (id, level) in [("D01", 0), ("D02", 1), ("D03", 2), ("D04", 3), ("D05", 0)] {
        assert_eq!(get(&st, id).level, level, "{id}");
    }
    assert_eq!(get(&st, "D04").upstream, ["D01", "D02", "D03"]);
    assert_eq!(get(&st, "D01").downstream, ["D02", "D03", "D04"]);
    let d = get(&st, "D05");
    assert!(d.upstream.is_empty() && d.downstream.is_empty());
}

#[test]
fn implies_edges_count_for_upstream() {
    let d = get(&derive(&implied_pair(), &[]), "D02");
    assert_eq!(d.upstream, ["D01"]);
    assert_eq!(d.level, 0, "implies edges do not set the level");
}

fn change(id: &str, from: State, to: State, by: &str) -> Change {
    Change {
        id: id.into(),
        from,
        to,
        by: by.into(),
    }
}

#[test]
fn test_changes() {
    let s = build(vec![
        item("D01").imp("A", "D02", "B"),
        item("D02"),
        item("D03").dep("D01", &["B"]),
        item("D04"),
    ]);
    let before = derive(&s, &[]);
    let after = derive(&s, &log().pick("D01", "A").0);
    assert_eq!(
        changes(&before, &after),
        [
            change("D01", State::Pending, State::Decided, ""),
            change("D02", State::Pending, State::Implied, "D01"),
            change("D03", State::Pending, State::Moot, "D01"),
        ]
    );
    assert!(changes(&after, &after).is_empty());
}

#[test]
fn changes_stale() {
    let s = build(vec![item("D01"), item("D02").dep("D01", &[])]);
    let l = log().pick("D01", "A").pick("D02", "A");
    let before = derive(&s, &l.0);
    let after = derive(&s, &l.pick("D01", "B").0);
    assert_eq!(
        changes(&before, &after),
        [change("D02", State::Decided, State::Stale, "D01")]
    );
}

#[test]
fn counter() {
    use State::*;
    let st: Vec<ItemState> = [
        Pending, Decided, Verified, Deferred, Moot, Implied, Stale, Conflict,
    ]
    .into_iter()
    .map(|state| ItemState {
        state,
        ..ItemState::default()
    })
    .collect();
    let c = count(&st);
    assert_eq!((c.done, c.left, c.total), (4, 4, 8));
    assert_eq!(c.to_string(), "4 of 8 · 4 left");
}

#[test]
fn fixtures_validate() {
    for (name, n) in [
        ("phase1", 10),
        ("agents", 6),
        ("cascade", 6),
        ("thirty", 30),
    ] {
        assert_eq!(load_fixture(name).decisions.len(), n, "{name}");
    }
}

#[test]
fn fixture_answers_match_ledgers() {
    // The expected answers come from the log of each sample ledger.
    let cases: [(&str, &[(&str, &str)]); 2] = [
        ("phase1", &[("D01", "A")]),
        (
            "agents",
            &[
                ("D05", "B"),
                ("D01", "A"),
                ("D02", "A"),
                ("D03", "A"),
                ("D04", "B"),
                ("D06", "A"),
            ],
        ),
    ];
    for (name, expected) in cases {
        for st in derive(&load_fixture(name), &load_answers(name)) {
            match expected.iter().find(|e| e.0 == st.id) {
                Some(e) => assert_eq!(
                    (st.state, st.answer.as_str()),
                    (State::Decided, e.1),
                    "{name} {}",
                    st.id
                ),
                None => assert_eq!(st.state, State::Pending, "{name} {}", st.id),
            }
        }
    }
}

#[test]
fn fixtures_have_no_home_path() {
    let mut dirs: Vec<PathBuf> = vec![testdata()];
    while let Some(dir) = dirs.pop() {
        for f in fs::read_dir(dir).unwrap() {
            let p = f.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
                continue;
            }
            let text = String::from_utf8_lossy(&fs::read(&p).unwrap()).into_owned();
            assert!(
                !text.contains("/home/") && !text.contains("$HOME"),
                "{} has a home path",
                p.display()
            );
        }
    }
}

#[test]
fn thirty_has_four_levels() {
    let top = derive(&load_fixture("thirty"), &[])
        .iter()
        .map(|s| s.level)
        .max();
    assert_eq!(top, Some(3));
}
