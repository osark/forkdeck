use forkdeck_core::validate::parse;
use serde_json::Value;

use super::rig_test::Rig;
use super::{EXIT_USAGE, skill};

fn output(args: &[&str]) -> String {
    let mut r = Rig::new();
    assert_eq!(r.run(skill::run, args), 0, "{}", r.errb());
    r.out()
}

#[test]
fn test_skill_text_covers_the_flow() {
    let text = output(&[]);
    for want in [
        "forkdeck skill --schema",
        "forkdeck open --input",
        "forkdeck show <id> --json",
        "handoff.rescan",
        "conflict scan",
        "done",
    ] {
        assert!(text.contains(want), "skill text lacks {want}");
    }
}

#[test]
fn test_skill_text_has_no_home_path() {
    let home = std::env::var("HOME").unwrap();
    let text = output(&[]) + &output(&["--schema"]);
    for path in ["/home/", "/Users/", &home] {
        assert!(!text.contains(path), "skill text holds a home path");
    }
}

#[test]
fn test_skill_example_is_valid() {
    let text = output(&[]);
    let (_, rest) = text.split_once("```json\n").expect("no JSON example");
    let (example, _) = rest.split_once("```").unwrap();
    parse(example.as_bytes()).expect("the example fails the check");
}

#[test]
fn test_skill_schema_matches_repo_schema() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/session.schema.json");
    let want = std::fs::read_to_string(path).unwrap();
    let got = output(&["--schema"]);
    assert_eq!(got, want);
    serde_json::from_str::<Value>(&got).unwrap();
}

#[test]
fn test_skill_usage() {
    let mut r = Rig::new();
    assert_eq!(r.run(skill::run, &["x"]), EXIT_USAGE);
}

#[test]
fn test_skill_wrapper_runs_forkdeck_skill_and_holds_no_home_path() {
    let wrapper = include_str!("../../../../packaging/SKILL.md");
    assert!(wrapper.contains("!`forkdeck skill`"));
    assert!(!wrapper.contains("/home/"));
}
