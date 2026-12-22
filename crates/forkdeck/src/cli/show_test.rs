use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use forkdeck_core::model::Answer;
use serde_json::Value;

use super::rig_test::Rig;
use super::{EXIT_NOT_FOUND, EXIT_USAGE, show};

fn pick(decision: &str, option: &str) -> Answer {
    Answer {
        decision: decision.into(),
        action: "pick".into(),
        option: option.into(),
        ..Answer::default()
    }
}

fn defer(decision: &str, owner: &str, blocks: &str) -> Answer {
    Answer {
        decision: decision.into(),
        action: "defer".into(),
        owner: owner.into(),
        blocks: blocks.into(),
        ..Answer::default()
    }
}

#[test]
fn test_show_json_two_answers() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    let mut first = pick("D01", "A");
    first.author = "the owner".into();
    r.answer(&id, first);
    r.answer(&id, defer("D03", "Sam", "D06"));
    assert_eq!(r.run(show::run, &[&id, "--json"]), 0, "{}", r.errb());
    let sum: Value = serde_json::from_str(&r.out()).unwrap();
    assert_eq!(sum["id"], id.as_str());
    assert_eq!(sum["closed"], false);
    assert!(sum["handoff"].is_null());
    assert_eq!(sum["counts"]["decided"], 1);
    assert_eq!(sum["counts"]["deferred"], 1);
    let items = sum["items"].as_array().unwrap();
    let (done, left) = (sum["done"].as_u64().unwrap(), sum["left"].as_u64().unwrap());
    assert!(done + left == items.len() as u64 && left > 0);
    let item = |id: &str| items.iter().find(|i| i["id"] == id).unwrap();
    assert_eq!(item("D01")["state"], "decided");
    assert_eq!(item("D01")["answer"], "A");
    assert!(!item("D01")["label"].as_str().unwrap().is_empty());
    assert_eq!(item("D03")["state"], "deferred");
    assert_eq!(item("D03")["owner"], "Sam");
    assert_eq!(item("D03")["blocks"], "D06");
    assert!(items.iter().any(|i| i["state"] == "pending"));
    assert!(sum["ledger"].as_str().unwrap().ends_with("/ledger.md"));
}

#[test]
fn test_show_readable() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    r.answer(&id, pick("D01", "A"));
    assert_eq!(r.run(show::run, &[&id]), 0, "{}", r.errb());
    let out = r.out();
    let lines: Vec<&str> = out.trim().lines().collect();
    assert!(lines[0].contains(" of ") && lines[0].contains(" left"));
    assert!(lines[1].starts_with("D01") && lines[1].contains("decided"));
}

#[test]
fn test_show_handoff() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    r.answer(
        &id,
        Answer {
            action: "handoff".into(),
            next_step: "apply".into(),
            rescan: true,
            ..Answer::default()
        },
    );
    r.run(show::run, &[&id, "--json"]);
    let sum: Value = serde_json::from_str(&r.out()).unwrap();
    assert_eq!(sum["closed"], true);
    assert_eq!(sum["handoff"]["next_step"], "apply");
    assert_eq!(sum["handoff"]["rescan"], true);
    r.run(show::run, &[&id]);
    let want = "handoff: run the full conflict scan, then apply (next step: apply)";
    assert!(r.out().starts_with(want), "{}", r.out());
}

#[test]
fn test_show_exit_codes() {
    let mut r = Rig::new();
    let missing = r.run(show::run, &["20200101-0000-aaaa"]);
    assert_eq!(missing, EXIT_NOT_FOUND);
    assert_eq!(r.run(show::run, &["../x"]), EXIT_NOT_FOUND);
    assert_eq!(r.run(show::run, &[]), EXIT_USAGE);
    assert_eq!(r.run(show::run, &["--bogus", "x"]), EXIT_USAGE);
}

/// Every file of the sessions with its content.
fn snapshot(dir: &Path, into: &mut Vec<(String, Vec<u8>)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            snapshot(&path, into);
        } else {
            into.push((path.display().to_string(), fs::read(&path).unwrap()));
        }
    }
    into.sort();
}

#[test]
fn test_show_while_server_runs() {
    let mut r = Rig::new();
    let id = r.opened("phase1"); // the fake spawn started a server
    assert_eq!(r.spawns.get(), 1);
    let sessions = r.dir.path().join("sessions");
    let mut before = Vec::new();
    snapshot(&sessions, &mut before);
    assert_eq!(r.run(show::run, &[&id, "--json"]), 0, "{}", r.errb());
    let mut after = Vec::new();
    snapshot(&sessions, &mut after);
    assert_eq!(before, after, "show changed files");
    assert!(
        !r.out().contains("\"closed\":true"),
        "show closed the session"
    );
}

#[test]
fn test_show_speed() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    r.answer(&id, pick("D01", "A"));
    r.answer(&id, defer("D03", "Sam", ""));
    let start = Instant::now();
    assert_eq!(r.run(show::run, &[&id, "--json"]), 0);
    assert!(start.elapsed() < Duration::from_secs(2));
}
