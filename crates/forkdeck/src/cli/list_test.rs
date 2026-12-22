use forkdeck_core::model::Answer;
use serde_json::Value;

use super::rig_test::{Rig, fixed_time, session};
use super::{EXIT_USAGE, list};

#[test]
fn test_list_empty() {
    let mut r = Rig::new();
    assert_eq!(r.run(list::run, &[]), 0);
    assert_eq!(r.out(), "");
    assert_eq!(r.run(list::run, &["--json"]), 0);
    assert_eq!(r.out().trim(), "[]");
}

#[test]
fn test_list_newest_first() {
    let mut r = Rig::new();
    let store = r.store();
    let ids: Vec<String> = ["minimal", "phase1"]
        .iter()
        .zip(0..)
        .map(|(name, i)| store.create(&session(name), fixed_time(i)).unwrap().0)
        .collect();
    r.answer(
        &ids[0],
        Answer {
            action: "handoff".into(),
            next_step: "apply".into(),
            ..Answer::default()
        },
    );
    assert_eq!(r.run(list::run, &[]), 0, "{}", r.errb());
    let out = r.out();
    let lines: Vec<&str> = out.trim().lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with(&ids[1]) && lines[1].starts_with(&ids[0]));
    assert!(lines[0].ends_with("open") && lines[1].ends_with("closed"));
    r.run(list::run, &["--json"]);
    let heads: Vec<Value> = serde_json::from_str(&r.out()).unwrap();
    assert_eq!(heads.len(), 2);
    assert!(heads[0].get("items").is_none());
    assert_eq!(heads[0]["id"], ids[1].as_str());
    assert_eq!(heads[1]["closed"], true);
}

#[test]
fn test_list_usage() {
    let mut r = Rig::new();
    assert_eq!(r.run(list::run, &["extra"]), EXIT_USAGE);
}
