use serde::Deserialize;

use crate::model::Choice;
use crate::reply_check::check;
use crate::test_support::read;

#[derive(Deserialize)]
struct ReplyFile {
    options: Vec<Choice>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    reply: String,
    #[serde(default)]
    flag: String,
}

fn load(path: &str) -> ReplyFile {
    serde_json::from_slice(&read(path)).unwrap()
}

// SC-006: the recorded set has 20 or more replies and the check agrees with each one.
#[test]
fn check_recorded_replies() {
    let f = load("replies/cases.json");
    assert!(f.cases.len() >= 20, "have {}", f.cases.len());
    for c in f.cases {
        let got = check(&c.reply, &f.options);
        let kind = got.as_ref().map_or("none", |g| &g.kind);
        assert_eq!(kind, c.flag, "{}: {got:?}", c.name);
        assert!(got.is_none_or(|g| !g.matched.is_empty()), "{}", c.name);
    }
}

// The known misses stay misses. This test records the limit of the check (plan, Risk 1).
#[test]
fn check_known_misses() {
    let f = load("replies/known-misses/cases.json");
    assert!(!f.cases.is_empty());
    for c in f.cases {
        let got = check(&c.reply, &f.options);
        assert!(got.is_none(), "{}: move it to cases.json: {got:?}", c.name);
    }
}

#[test]
fn check_match_is_short() {
    let long = format!("I recommend option B {}.", "and more words ".repeat(100));
    let opts = [Choice {
        key: "B".into(),
        label: "Managed database".into(),
        ..Choice::default()
    }];
    let got = check(&long, &opts).unwrap();
    assert!(got.matched.len() <= 200);
}
