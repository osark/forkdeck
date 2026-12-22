//! Renders ledger.md as a pure function of the session, the answer log, and the chat files.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::LazyLock;

use chrono::{DateTime, FixedOffset};
use regex::Regex;

use crate::cascade::{ItemState, State, changes, derive};
use crate::mask::mask_string;
use crate::model::{Answer, ChatEntry, Choice, Decision, Session};
use crate::timefmt;

const CONFLICT_SCAN_LINE: &str = "not run by the app; the agent runs it at read-back";
const HANDOFF_SCAN_LINE: &str = "Run the full conflict scan on this ledger before you apply it.";

static HOME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:/home|/Users)/[A-Za-z0-9._-]+").unwrap());

/// The chat lines of each decision.
pub type Chats = HashMap<String, Vec<ChatEntry>>;

/// Masks home paths and secrets and folds the text onto one line.
fn clean(s: &str) -> String {
    let s = HOME_RE.replace_all(s, "~");
    let (s, _) = mask_string(&s, "");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Drops the card header that the server saves in front of each question.
fn question(raw: &str) -> &str {
    const MARKER: &str = "\nOptions:\n";
    let Some(at) = raw.find(MARKER) else {
        return raw;
    };
    if !raw.starts_with("Decision ") {
        return raw;
    }
    let mut rest = &raw[at + MARKER.len()..];
    while rest.starts_with("- ") {
        rest = rest.split_once('\n').map_or("", |p| p.1);
    }
    rest.trim()
}

fn stamp(s: &str) -> String {
    match timefmt::parse(s) {
        Some(t) => t.format("%Y-%m-%d %H:%M").to_string(),
        None => clean(s),
    }
}

fn harvest_status(st: &ItemState) -> &'static str {
    match st.state {
        State::Implied => "pending",
        State::Conflict if !st.answer.is_empty() => "decided",
        State::Conflict => "pending",
        state => state.as_str(),
    }
}

fn cell(s: &str) -> String {
    clean(s).replace('|', "\\|")
}

fn author(s: &Session, a: &Answer) -> String {
    if !a.author.is_empty() {
        clean(&a.author)
    } else if !s.author.is_empty() {
        clean(&s.author)
    } else {
        "the user".into()
    }
}

fn effect(own: &str, before: &[ItemState], after: &[ItemState]) -> String {
    let parts: Vec<String> = changes(before, after)
        .into_iter()
        .filter(|c| c.id != own)
        .map(|c| {
            if c.to == State::Implied {
                let option = after
                    .iter()
                    .rfind(|st| st.id == c.id)
                    .map_or("", |st| &st.implied_option);
                format!("{} implied ({option})", c.id)
            } else {
                format!("{} {}", c.id, c.to.as_str())
            }
        })
        .collect();
    if parts.is_empty() {
        "none".into()
    } else {
        parts.join("; ")
    }
}

/// Builds the full ledger. The same inputs always give the same bytes.
/// Each log block depends only on the entries up to its own seq, so old blocks never change.
pub fn render(s: &Session, answers: &[Answer], chats: &Chats) -> Vec<u8> {
    let mut b = String::new();
    let states = derive(s, answers);

    let started = match answers.iter().find(|a| a.action != "handoff") {
        Some(a) => {
            // Takes the first 10 bytes.
            let text = stamp(&a.at);
            String::from_utf8_lossy(&text.as_bytes()[..text.len().min(10)]).into_owned()
        }
        None => "open".into(),
    };
    let or = |value: &str, default: &str| clean(if value.is_empty() { default } else { value });

    // A write to a String cannot fail.
    let _ = write!(b, "# Decision ledger: {}\n\n", clean(&s.title));
    let _ = write!(
        b,
        "- Input: {}\n- Started: {started}\n- Ticket: {}\n- Mode: {}\n\n",
        clean(&s.input),
        or(&s.ticket, "none"),
        or(&s.mode, "triage")
    );

    b.push_str("## Harvest\n\n");
    b.push_str(
        "| ID | Title | Kind | Tier | Origin | Source | Status |\n|---|---|---|---|---|---|---|\n",
    );
    let mut by_id = HashMap::new();
    for (d, st) in s.decisions.iter().zip(&states) {
        by_id.insert(d.id.as_str(), d);
        let mut origin = d.origin.clone();
        if !d.origin_note.is_empty() {
            let _ = write!(origin, " ({})", d.origin_note);
        }
        let _ = writeln!(
            b,
            "| {} | {} | {} | {} | {} | {} | {} |",
            d.id,
            cell(&d.title),
            d.kind,
            d.tier,
            cell(&origin),
            cell(&d.sources.join("; ")),
            harvest_status(st)
        );
    }
    b.push_str(
        "\nStatus values: pending, decided, deferred, superseded, moot, stale, verified.\n\n",
    );

    b.push_str("## Log\n\n");
    // The seq of the active entry, and the time of the last entry, of each decision.
    let mut active: HashMap<&str, i64> = HashMap::new();
    let mut last_at: HashMap<&str, DateTime<FixedOffset>> = HashMap::new();
    let mut handoff = None;
    for (k, a) in answers.iter().enumerate() {
        if a.action == "handoff" {
            handoff = Some(a);
            continue;
        }
        let Some(&d) = by_id.get(a.decision.as_str()) else {
            continue;
        };
        let id = d.id.as_str();
        let block = Block {
            s,
            d,
            a,
            superseded: active.get(id).copied().unwrap_or(0),
            prev_at: last_at.get(id).copied(),
            queue: effect(id, &derive(s, &answers[..k]), &derive(s, &answers[..=k])),
            chat: chats.get(id).map_or(&[], Vec::as_slice),
        };
        block.write(&mut b);
        match a.action.as_str() {
            "pick" | "defer" | "accept_implied" => {
                active.insert(id, a.seq);
            }
            "undo" => {
                active.remove(id);
            }
            _ => {}
        }
        if let Some(t) = timefmt::parse(&a.at) {
            last_at.insert(id, t);
        }
    }

    if let Some(h) = handoff {
        b.push_str("## Handoff\n\n");
        let _ = writeln!(b, "- Recorded: {} by {}", stamp(&h.at), author(s, h));
        let _ = writeln!(b, "- Next step: {}", clean(&h.next_step));
        let rescan = if h.rescan {
            HANDOFF_SCAN_LINE
        } else {
            "not requested"
        };
        let _ = writeln!(b, "- Re-scan: {rescan}");
    }
    b.into_bytes()
}

struct Block<'a> {
    s: &'a Session,
    d: &'a Decision,
    a: &'a Answer,
    superseded: i64,
    prev_at: Option<DateTime<FixedOffset>>,
    queue: String,
    chat: &'a [ChatEntry],
}

impl Block<'_> {
    fn write(&self, b: &mut String) {
        let Block { s, d, a, .. } = *self;
        let (chosen, status) = match a.action.as_str() {
            "pick" | "accept_implied" => (a.option.as_str(), "decided"),
            "defer" => ("", "deferred"),
            _ => ("", "pending"),
        };
        let none = Choice::default();
        let opt = d.options.iter().rfind(|o| o.key == chosen).unwrap_or(&none);

        let _ = write!(b, "### {}: {}\n\n", d.id, clean(&d.title));
        let mut decided = format!("{} by {}", stamp(&a.at), author(s, a));
        if a.action == "accept_implied" {
            let by = clean(&a.implied_by);
            let _ = write!(decided, " (implied by {by}, accepted at close)");
        }
        let _ = writeln!(b, "- Decided: {decided}\n- Status: {status}");

        match a.action.as_str() {
            "pick" | "accept_implied" => {
                let _ = writeln!(b, "- Answer: {}. {}", opt.key, clean(&opt.label));
            }
            "defer" => b.push_str("- Answer: deferred\n"),
            "undo" => b.push_str("- Answer: none (undo)\n"),
            "reject_implied" => {
                let by = clean(&a.implied_by);
                let _ = writeln!(b, "- Answer: none (implied answer from {by} rejected)");
            }
            _ => {}
        }
        if a.note.is_empty() {
            b.push_str("- Verbatim: none\n");
        } else {
            let _ = writeln!(b, "- Verbatim: \"{}\"", clean(&a.note));
        }
        let _ = writeln!(b, "- Statement: \"{}\"", clean(&d.statement));
        let _ = writeln!(b, "- Sources: {}", clean(&d.sources.join("; ")));

        let mut evidence = clean(&d.evidence);
        if evidence.is_empty() {
            evidence = "none".into();
        }
        let _ = writeln!(b, "- Evidence: {evidence}");
        self.write_chat(b);

        b.push_str("- Options considered:\n");
        for o in &d.options {
            let verdict = if chosen == o.key {
                "chosen"
            } else if !chosen.is_empty() {
                "rejected"
            } else {
                "not chosen"
            };
            let _ = writeln!(
                b,
                "  - {}. {}: {verdict}. {}",
                o.key,
                clean(&o.label),
                clean(&o.summary)
            );
        }
        let rev = if chosen.is_empty() {
            "n/a"
        } else {
            &opt.reversibility
        };
        let _ = writeln!(b, "- Reversibility: {rev}");
        let _ = writeln!(b, "- Conflict scan: {CONFLICT_SCAN_LINE}");
        let _ = writeln!(b, "- Effect on queue: {}", self.queue);
        if self.superseded > 0 {
            let _ = writeln!(b, "- Supersedes: {} (entry {})", d.id, self.superseded);
        } else {
            b.push_str("- Supersedes: none\n");
        }
        if a.action == "defer" {
            let _ = writeln!(b, "- Owner: {}", clean(&a.owner));
            let mut blocks = clean(&a.blocks);
            if blocks.is_empty() {
                blocks = dependents(s, &d.id);
            }
            let _ = writeln!(b, "- Blocks: {blocks}");
        }
        b.push('\n');
    }

    /// The questions that the user asked between the last entry and this one.
    fn write_chat(&self, b: &mut String) {
        // With no answer time, each question counts as later than the answer.
        let Some(at) = timefmt::parse(&self.a.at) else {
            return;
        };
        let mut asked = false;
        for c in self.chat.iter().filter(|c| c.role == "user") {
            let Some(t) = timefmt::parse(&c.at) else {
                continue;
            };
            if t > at || self.prev_at.is_some_and(|p| t <= p) {
                continue;
            }
            // The zone of the answer, so "Decided" and "Asked AI" agree.
            let _ = write!(
                b,
                "  - Asked AI ({}): \"{}\"",
                timefmt::in_zone_of(t, at).format("%H:%M"),
                clean(question(&c.text))
            );
            for r in self.chat {
                if let Some(flag) = &r.flag
                    && r.role == "ai"
                    && r.turn == c.turn
                {
                    let _ = write!(b, " (reply flagged: {})", clean(&flag.kind));
                }
            }
            b.push('\n');
            asked = true;
        }
        if asked {
            let _ = writeln!(b, "  - Chat: chat/{}.jsonl", self.d.id);
        }
    }
}

/// The IDs that name `id` in `depends_on`, in input order.
fn dependents(s: &Session, id: &str) -> String {
    let out: Vec<&str> = s
        .decisions
        .iter()
        .filter(|d| d.depends_on.iter().any(|l| l.id == id))
        .map(|d| d.id.as_str())
        .collect();
    if out.is_empty() {
        "none".into()
    } else {
        out.join(", ")
    }
}
