use std::sync::LazyLock;
use std::time::Duration;

use chrono::{TimeZone, Utc};
use regex::Regex;

use crate::ledger::{Chats, render};
use crate::model::{Answer, ChatEntry, ChatFlag, Choice, Session};
use crate::quoted::quote;
use crate::reply_check::check;
use crate::test_support::{load_answers, load_fixture, read};
use crate::timefmt;
use crate::validate::parse;

const USER: &str = "the user";

/// A minute-precision time that grows with seq.
fn at(seq: i64) -> String {
    format!("2026-12-21T10:{seq:02}:00+02:00")
}

fn answer(seq: i64, id: &str, action: &str) -> Answer {
    Answer {
        seq,
        at: at(seq),
        decision: id.into(),
        action: action.into(),
        author: USER.into(),
        ..Answer::default()
    }
}

fn pick(seq: i64, id: &str, option: &str) -> Answer {
    Answer {
        option: option.into(),
        ..answer(seq, id, "pick")
    }
}

/// The cascade fixture: implication, one-way pick, defer, accept, supersede, undo, handoff.
fn rich_log() -> Vec<Answer> {
    vec![
        pick(1, "D01", "A"),
        Answer {
            confirmed: true,
            note: "I accept the risk".into(),
            ..pick(2, "D04", "B")
        },
        Answer {
            owner: "the ops lead".into(),
            blocks: "D05".into(),
            ..answer(3, "D02", "defer")
        },
        Answer {
            option: "B".into(),
            implied_by: "D01".into(),
            ..answer(4, "D03", "accept_implied")
        },
        pick(5, "D01", "B"),
        answer(6, "D04", "undo"),
        Answer {
            implied_by: "D01".into(),
            ..answer(7, "D03", "reject_implied")
        },
        Answer {
            next_step: "amender".into(),
            rescan: true,
            ..answer(8, "", "handoff")
        },
    ]
}

fn chat(turn: i64, role: &str, at: &str, text: &str) -> ChatEntry {
    ChatEntry {
        turn,
        role: role.into(),
        at: at.into(),
        text: text.into(),
        ..ChatEntry::default()
    }
}

fn flag(entry: ChatEntry) -> ChatEntry {
    ChatEntry {
        flag: Some(ChatFlag {
            kind: "pick".into(),
            matched: "x".into(),
        }),
        ..entry
    }
}

fn d01(entries: Vec<ChatEntry>) -> Chats {
    Chats::from([("D01".into(), entries)])
}

fn text(s: &Session, answers: &[Answer], chats: &Chats) -> String {
    String::from_utf8(render(s, answers, chats)).unwrap()
}

fn cascade(answers: &[Answer]) -> String {
    text(&load_fixture("cascade"), answers, &Chats::new())
}

fn log_section(ledger: &str) -> &str {
    let s = &ledger[ledger.find("## Log\n").expect("no Log section")..];
    match s[1..].find("\n## ") {
        Some(j) => &s[..j + 2],
        None => s,
    }
}

fn block<'a>(ledger: &'a str, id: &str, nth: usize) -> &'a str {
    log_section(ledger)
        .split("\n### ")
        .skip(1)
        .filter(|p| p.starts_with(&format!("{id}:")))
        .nth(nth - 1)
        .unwrap_or_else(|| panic!("no block {id} #{nth}"))
}

#[track_caller]
fn contains(text: &str, wants: &[&str]) {
    for want in wants {
        assert!(text.contains(want), "no {want:?} in:\n{text}");
    }
}

static FIELD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^- (Input|Started|Ticket|Mode|Decided|Status|Answer|Verbatim|Statement|Sources|Evidence|Options considered|Reversibility|Conflict scan|Effect on queue|Supersedes|Owner|Blocks):").unwrap()
});
static BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^### (D[0-9]+):").unwrap());

/// Keeps headings, field labels, table columns, and order. It drops free text.
/// It stops at the first H2 heading that the renderer does not write.
fn skeleton(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut section = "";
    let mut in_options = false;
    for line in text.split('\n') {
        if line.starts_with("# ") {
            out.push("# Decision ledger:".into());
        } else if let Some(name) = line.strip_prefix("## ") {
            section = name;
            in_options = false;
            if !["Harvest", "Log", "Handoff"].contains(&section) {
                break;
            }
            out.push(line.into());
        } else if let Some(m) = BLOCK_RE.captures(line) {
            in_options = false;
            out.push(format!("### {}", &m[1]));
        } else if section == "Harvest" && line.starts_with('|') {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            if cells.len() == 7 && cells[0].starts_with('D') {
                let kept = [cells[0], cells[2], cells[3], cells[6]].join(" | ");
                out.push(format!("| {kept} |"));
            } else {
                out.push(line.into());
            }
        } else if let Some(m) = FIELD_RE.captures(line) {
            in_options = &m[1] == "Options considered";
            out.push(format!("- {}:", &m[1]));
        } else if in_options && line.starts_with("  - ") {
            out.push("  - option".into());
        }
    }
    out.join("\n")
}

#[test]
fn golden() {
    for name in ["phase1", "agents"] {
        let got = text(&load_fixture(name), &load_answers(name), &Chats::new());
        let real = String::from_utf8(read(&format!("ledgers/{name}.md"))).unwrap();
        assert_eq!(skeleton(&got), skeleton(&real), "{name}: skeleton");
        let want = String::from_utf8(read(&format!("golden/{name}.md"))).unwrap();
        assert_eq!(got, want, "{name}: golden");
        assert!(!got.contains("/home/"), "{name}: home path");
    }
}

#[test]
fn prefix_is_append_only() {
    for (name, answers) in [
        ("phase1", load_answers("phase1")),
        ("agents", load_answers("agents")),
        ("cascade", rich_log()),
    ] {
        let s = load_fixture(name);
        let mut prev = String::new();
        for k in 0..=answers.len() {
            let out = text(&s, &answers[..k], &Chats::new());
            let cur = log_section(&out);
            assert!(cur.starts_with(&prev), "{name}: {k} answers\n{prev}\n{cur}");
            prev = cur.into();
        }
    }
}

#[test]
fn prefix_with_chats() {
    let s = load_fixture("cascade");
    let chats = d01(vec![
        chat(1, "user", "2026-12-21T10:00:30+02:00", "What breaks?"),
        chat(1, "ai", "2026-12-21T10:00:40+02:00", "Long reply"),
        ChatEntry {
            quick: "what_if".into(),
            ..chat(2, "user", "2026-12-21T10:04:30+02:00", "What if B?")
        },
        flag(chat(2, "ai", "2026-12-21T10:04:40+02:00", "Pick B")),
    ]);
    let answers = rich_log();
    let mut prev = String::new();
    for k in 0..=answers.len() {
        let out = text(&s, &answers[..k], &chats);
        let cur = log_section(&out);
        assert!(cur.starts_with(&prev), "chats broke the prefix at {k}");
        prev = cur.into();
    }
}

#[test]
fn supersedes_and_undo() {
    let out = cascade(&rich_log());
    contains(block(&out, "D01", 1), &["- Supersedes: none\n"]);
    contains(block(&out, "D01", 2), &["- Supersedes: D01 (entry 1)\n"]);
    contains(
        block(&out, "D04", 2),
        &[
            "- Status: pending\n",
            "- Answer: none (undo)\n",
            "- Supersedes: D04 (entry 2)\n",
        ],
    );
    // The old block of the undone answer stays as it was.
    contains(
        block(&out, "D04", 1),
        &["- Status: decided\n", "- Reversibility: one-way\n"],
    );
}

#[test]
fn defer_block() {
    contains(
        block(&cascade(&rich_log()), "D02", 1),
        &[
            "- Status: deferred\n",
            "- Answer: deferred\n",
            "- Owner: the ops lead\n",
            "- Blocks: D05\n",
        ],
    );
}

#[test]
fn defer_blocks_defaults_to_dependents() {
    let a = Answer {
        owner: "the DBA".into(),
        ..answer(1, "D04", "defer")
    };
    contains(block(&cascade(&[a]), "D04", 1), &["- Blocks: D06\n"]);
}

#[test]
fn implied_accepted_at_close() {
    contains(
        block(&cascade(&rich_log()), "D03", 1),
        &[
            "- Decided: 2026-12-21 10:04 by the user (implied by D01, accepted at close)\n",
            "- Answer: B. ",
        ],
    );
}

#[test]
fn conflict_scan_line() {
    let line = "- Conflict scan: not run by the app; the agent runs it at read-back\n";
    assert_eq!(cascade(&rich_log()).matches(line).count(), 7);
}

#[test]
fn effect_on_queue() {
    let out = cascade(&rich_log());
    contains(
        block(&out, "D01", 1),
        &["- Effect on queue: D03 implied (B)\n"],
    );
    contains(block(&out, "D04", 1), &["- Effect on queue: none\n"]);
}

#[test]
fn handoff_section() {
    let out = cascade(&rich_log());
    let h = &out[out.find("\n## Handoff\n").expect("no Handoff section")..];
    contains(
        h,
        &[
            "Run the full conflict scan on this ledger before you apply it.",
            "- Next step: amender\n",
        ],
    );
    assert!(!cascade(&rich_log()[..7]).contains("## Handoff"));
    // The handoff is not a log block.
    assert!(!log_section(&out).contains("### D00"));
    assert_eq!(log_section(&out).matches("\n### ").count(), 7);
}

#[test]
fn chat_evidence_lines() {
    let chats = d01(vec![
        ChatEntry {
            ai_session: "abc".into(),
            mode: "fork".into(),
            ..chat(1, "meta", "2026-12-21T10:00:10+02:00", "")
        },
        chat(1, "user", "2026-12-21T10:00:30+02:00", "What breaks?"),
        flag(chat(
            1,
            "ai",
            "2026-12-21T10:00:40+02:00",
            "Long reply that stays in the chat file",
        )),
        chat(
            2,
            "user",
            "2026-12-21T10:30:00+02:00",
            "Asked after the answer",
        ),
    ]);
    let out = text(&load_fixture("cascade"), &[pick(1, "D01", "A")], &chats);
    let b = block(&out, "D01", 1);
    contains(
        b,
        &[
            "  - Asked AI (10:00): \"What breaks?\" (reply flagged: pick)\n",
            "  - Chat: chat/D01.jsonl\n",
        ],
    );
    assert!(
        !b.contains("Long reply") && !b.contains("Asked after"),
        "{b}"
    );
}

#[test]
fn masking() {
    let a = Answer {
        note: "see /home/someone/notes.md and password=hunter2".into(),
        ..pick(1, "D01", "A")
    };
    let chats = d01(vec![chat(
        1,
        "user",
        "2026-12-21T10:00:30+02:00",
        "Open /home/someone/x",
    )]);
    let out = text(&load_fixture("cascade"), &[a], &chats);
    assert!(
        !out.contains("/home/someone") && !out.contains("hunter2"),
        "{out}"
    );
    contains(&out, &["~/notes.md"]);
}

#[test]
fn started_is_open_without_answers() {
    let out = cascade(&[]);
    contains(&out, &["- Started: open\n", "- Ticket: none\n"]);
    assert!(!out.contains("### "));
}

// The server saves each question with the card header in front, and in UTC.
// The ledger shows the bare question and the time in the zone of the answer.
#[test]
fn chat_evidence_bare_question_and_zone() {
    let header = "Decision D01: Renewal rule\nStatement: s\nOptions:\n- A: One\n- B: Two\n";
    let chats = d01(vec![chat(
        1,
        "user",
        "2026-12-21T08:00:30Z",
        &format!("{header}Which is best?"),
    )]);
    let a = Answer {
        at: "2026-12-21T10:05:00+02:00".into(),
        ..pick(1, "D01", "A")
    };
    let out = text(&load_fixture("cascade"), &[a], &chats);
    contains(
        block(&out, "D01", 1),
        &["  - Asked AI (10:00): \"Which is best?\"\n"],
    );
}

// Eight places where the Rust standard behavior differs from the ledger format.

#[test]
fn r9_1_clip_cuts_at_200_bytes() {
    let opts = [Choice {
        key: "B".into(),
        ..Choice::default()
    }];
    // 18 bytes of text, then characters of 3 bytes: the cut falls after 2 bytes of one.
    let reply = format!("I recommend B now {}", "€".repeat(80));
    let got = check(&reply, &opts).unwrap().matched;
    let want = format!("I recommend B now {}\u{fffd}\u{fffd}", "€".repeat(60));
    assert_eq!(got, want);
}

#[test]
fn r9_2_classes_are_ascii() {
    // For the ledger, `é` is not a word character, so `\bbest\b` matches.
    let opts = [Choice {
        key: "B".into(),
        ..Choice::default()
    }];
    assert_eq!(check("B is ébest", &opts).unwrap().kind, "pick");
    // A no-break space is not `\s`, so this is not a marker.
    assert!(check("-\u{a0}fine", &opts).is_none());
}

#[test]
fn r9_3_title_limits_count_characters() {
    let input = String::from_utf8(read("minimal.json")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&input).unwrap();
    v["title"] = "é".repeat(120).into();
    assert!(parse(v.to_string().as_bytes()).is_ok());
    v["title"] = "é".repeat(121).into();
    assert!(parse(v.to_string().as_bytes()).is_err());
}

#[test]
fn r9_4_padding_counts_characters() {
    assert_eq!(format!("{:<6}|", "é€"), "é€    |");
}

#[test]
fn r9_5_quote_is_go_quote() {
    assert_eq!(quote("a\u{7}\u{a0}é"), r#""a\a\u00a0é""#);
}

#[test]
fn r9_6_times() {
    let t = Utc.with_ymd_and_hms(2026, 12, 21, 8, 0, 30).unwrap();
    assert_eq!(timefmt::rfc3339_utc(t), "2026-12-21T08:00:30Z");
    assert!(timefmt::parse("2026-12-21 08:00:30Z").is_none());
    assert!(timefmt::parse("2026-12-21T08:00:30z").is_none());
    assert!(timefmt::parse("2026-12-21T08:00:30.5+02:00").is_some());
}

#[test]
fn r9_7_fields_split_on_unicode_space() {
    let a = Answer {
        note: "\u{a0}one\u{2003}two\u{3000}".into(),
        ..pick(1, "D01", "A")
    };
    contains(&cascade(&[a]), &["- Verbatim: \"one two\"\n"]);
}

#[test]
fn r9_8_durations() {
    for (d, want) in [
        (Duration::from_secs(180), "3m0s"),
        (Duration::from_secs(3600), "1h0m0s"),
        (Duration::from_millis(1500), "1.5s"),
        (Duration::from_millis(50), "50ms"),
        (Duration::ZERO, "0s"),
    ] {
        assert_eq!(timefmt::duration(d), want);
    }
}
