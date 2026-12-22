use forkdeck_core::model::{Choice, Decision};
use tempfile::TempDir;

use super::prompt::{SYSTEM_PROMPT, question, write_card};

pub fn card() -> Decision {
    let option = |key: &str, label: &str| Choice {
        key: key.into(),
        label: label.into(),
        ..Choice::default()
    };
    Decision {
        id: "D03".into(),
        title: "Choose a store".into(),
        statement: "The log needs a home.".into(),
        options: vec![option("A", "Local file"), option("B", "Managed database")],
        ..Decision::default()
    }
}

#[test]
fn test_system_prompt_forbids_recommending() {
    for want in [
        "Do not pick, rank, or recommend an option.",
        "Do not edit files. Do not run commands.",
        "End each reply with: \"The choice is yours.\"",
        "If asked which option is best, say what each option is good for and what it costs.",
    ] {
        assert!(SYSTEM_PROMPT.contains(want), "{want}");
    }
}

#[test]
fn test_question_templates() {
    let d = card();
    for (quick, key, term, text, want) in [
        (
            "explain",
            "",
            "",
            "",
            "Explain this decision in simple words. What does each option mean?",
        ),
        ("what_if", "B", "", "", "What happens if I pick option B?"),
        (
            "what_breaks",
            "",
            "",
            "",
            "What can break with each option?",
        ),
        (
            "who_affected",
            "",
            "",
            "",
            "Who or what else is affected by this decision?",
        ),
        (
            "more_detail",
            "",
            "",
            "",
            "Give more detail on the statement and the evidence.",
        ),
        (
            "term",
            "",
            "WAL",
            "",
            "Explain the term \"WAL\" in the context of this decision.",
        ),
        ("", "", "", "Is it safe?", "Is it safe?"),
    ] {
        let q = question(&d, quick, key, term, text).unwrap();
        assert!(q.ends_with(want), "{quick}: {q}");
        for h in [
            "D03",
            "Choose a store",
            "The log needs a home.",
            "A: Local file",
            "B: Managed database",
        ] {
            assert!(q.contains(h), "{quick}: card header lacks {h}");
        }
    }
}

#[test]
fn test_question_errors() {
    for (quick, key) in [
        ("", ""),
        ("nope", ""),
        ("what_if", ""),
        ("what_if", "Z"),
        ("term", ""),
    ] {
        assert!(question(&card(), quick, key, "", "").is_err(), "{quick}");
    }
}

#[test]
fn test_write_card_has_no_home_path() {
    let dir = TempDir::new().unwrap();
    let home = std::env::var("HOME").unwrap_or_default();
    let mut d = card();
    d.statement = format!("See {home}/notes/plan.md for the log.");
    let path = write_card(dir.path(), &d).unwrap();
    assert_eq!(path, dir.path().join("ai/card-D03.md"));
    let text = std::fs::read_to_string(path).unwrap();
    assert!(home.is_empty() || !text.contains(&home), "{text}");
    for want in ["D03", "Choose a store", "A: Local file"] {
        assert!(text.contains(want), "card lacks {want}");
    }
}
