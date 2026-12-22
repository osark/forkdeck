//! All UI strings. Simple English. One place for review (FR-041).

pub fn counter(done: usize, total: usize, left: usize) -> String {
    format!("{done} of {total} · {left} left")
}
pub mod errors {
    pub const LEDGER_WRITE: &str =
        "The ledger did not save. Your pick is not saved. Fix the problem, then reload.";
    pub const DISK_FULL: &str =
        "The disk is full. Your pick is not saved. Free some space, then reload.";
    pub const NETWORK: &str = "The app cannot reach the server. Check that forkdeck runs.";
    pub const FORBIDDEN: &str =
        "The server refused this page. Open the session again with forkdeck open.";
}
pub mod card {
    pub fn overline(id: &str, kind: &str, tier: &str) -> String {
        let mut c = kind.chars();
        let first: String = c
            .next()
            .map(|f| f.to_uppercase().collect())
            .unwrap_or_default();
        format!("{id} · {first}{} · {tier}", c.as_str())
    }
    pub const WHY_EXISTS: &str = "Why this exists";
    pub const MEASURED: &str = "measured";
    pub const ESTIMATED: &str = "estimated";
    pub const STATEMENT: &str = "Statement";
    pub const SOURCE: &str = "Source";
    pub const WHY: &str = "Why it matters";
    pub const EVIDENCE: &str = "Evidence";
    pub const AGAINST: &str = "Strongest argument against";
    pub fn reversibility(key: &str) -> Option<&'static str> {
        match key {
            "two-way" => Some("Two-way: you can change it later"),
            "one-way" => Some("One-way: you cannot undo it"),
            _ => None,
        }
    }
}
pub mod actions {
    pub const DEFER: &str = "Defer";
    pub const UNDO: &str = "Undo";
    pub const ACCEPT: &str = "Accept";
    pub const REJECT: &str = "Reject";
    pub const CLOSE: &str = "Close session";
    pub const FINISH: &str = "Finish";
    pub const FINISH_LABEL: &str = "Finish and close the session";
}
pub mod defer {
    pub const OWNER: &str = "Owner (required)";
    pub const BLOCKS: &str = "Blocks";
    pub const OWNER_MISSING: &str = "Name an owner to defer.";
    pub const SUBMIT: &str = "Defer this item";
}
pub mod confirm {
    pub const TITLE: &str = "This choice is one-way.";
    pub fn prompt(key: &str) -> String {
        format!("Type {key} and press Enter to confirm. Press Esc to cancel.")
    }
}
pub mod toast {
    pub fn changed(n: usize) -> String {
        if n == 1 {
            "1 item changed.".to_string()
        } else {
            format!("{n} items changed.")
        }
    }
    pub const NONE: &str = "No other item changed.";
}
pub mod cascade {
    pub fn moot(id: &str, by: &str) -> String {
        if by.is_empty() {
            format!("{id} is moot.")
        } else {
            format!("{id} is moot because of {by}.")
        }
    }
    pub fn implied(id: &str, by: &str) -> String {
        if by.is_empty() {
            format!("{id} is implied. Accept or reject it.")
        } else {
            format!("{id} is implied by {by}. Accept or reject it.")
        }
    }
    pub fn stale(id: &str, by: &str) -> String {
        if by.is_empty() {
            format!("{id} is stale.")
        } else {
            format!("{id} is stale because {by} changed.")
        }
    }
    pub fn conflict(id: &str, by: &str) -> String {
        if by.is_empty() {
            format!("{id} has a conflict.")
        } else {
            format!("{id} conflicts with {by}.")
        }
    }
    pub fn other(id: &str, from: &str, to: &str) -> String {
        format!("{id} changed from {from} to {to}.")
    }
    pub fn back(id: &str, to: &str, from: &str) -> String {
        format!("{id} returns to {to} (was {from}).")
    }
    pub fn undone(id: &str) -> String {
        format!("{id} is open again.")
    }
    pub fn accepted(id: &str) -> String {
        format!("{id} accepted.")
    }
    pub fn rejected(id: &str) -> String {
        format!("{id} rejected.")
    }
    pub fn count(n: usize) -> String {
        if n == 1 {
            String::new()
        } else {
            format!("{n} items changed.")
        }
    }
    pub mod list_title {
        pub const STALE: &str = "Changed upstream";
        pub const CONFLICT: &str = "In conflict with";
        pub const DOWNSTREAM: &str = "Items that depend on this one";
    }
}
pub mod help {
    pub const TITLE: &str = "Keys";
    pub const HINT: &str = "Press ? to show this list.";
}
pub mod close {
    pub const TITLE: &str = "Close the session";
    pub const RECAP: &str = "Recap";
    pub const DEFERRED: &str = "Deferred items";
    pub const NEXT_STEP: &str = "Next step";
    pub fn steps(key: &str) -> Option<&'static str> {
        match key {
            "apply" => Some("Apply the decisions"),
            "amender" => Some("Amend the spec"),
            "ledger-only" => Some("Keep the ledger only"),
            _ => None,
        }
    }
    pub const RESCAN: &str = "Re-scan: write a handoff note for the agent";
    pub const ACCEPT_ALL: &str = "Accept all implied answers";
    pub const ATTENTION: &str = "Needs your attention";
    pub const REVIEW: &str = "Review";
    pub const CONFLICTS: &str = "These items have a conflict. Pick an answer for each.";
}
pub mod ai {
    pub const CHECKING: &str = "AI output, checking…";
    pub const UNAVAILABLE: &str = "AI is not available. You can still answer.";
    pub const BUSY: &str = "A question is running. Wait for the reply.";
}
pub mod ask {
    pub const TITLE: &str = "Ask AI";
    pub const LABEL: &str = "AI explains. You decide.";
    pub const OPEN: &str = "Ask AI";
    pub const COLLAPSE: &str = "Collapse the Ask AI panel";
    pub const CLOSE: &str = "Close the Ask AI panel";
    pub const INPUT: &str = "Ask a question about this decision";
    pub const PLACEHOLDER: &str = "Ask about this decision";
    pub const SEND: &str = "Send";
    pub const CHIPS: &str = "Quick questions";
    pub fn quick(key: &str) -> Option<&'static str> {
        match key {
            "explain" => Some("Explain"),
            "what_if" => Some("What if"),
            "what_breaks" => Some("What breaks"),
            "who_affected" => Some("Who is affected"),
            "more_detail" => Some("More detail"),
            _ => None,
        }
    }
    pub const WHAT_IF_PICK: &str = "What if I pick…";
    pub const EMPTY: &str =
        "Ask for an explanation, a term, or a trade-off. The AI does not pick for you.";
    pub const YOU: &str = "You";
    pub const AI: &str = "AI output";
    pub const THINKING: &str = "AI is writing…";
    pub const FAILED: &str = "The AI did not answer.";
    pub const RETRY: &str = "Ask again";
    pub fn flagged(m: &str) -> String {
        format!(
            "This reply can favor an option (\"{m}\"). Read it as a view, not as advice. The choice is yours."
        )
    }
    pub const FLAG_TITLE: &str = "Warning";
    pub const CARD_ONLY: &str = "The AI sees the card only, not the source session.";
    pub const UNAVAILABLE: &str = "AI is not available. You can still answer.";
    pub const BUSY: &str = "A question is running. Wait for the reply.";
    pub const TERM_ASK: &str = "Ask AI";
    pub fn term_title(t: &str) -> String {
        format!("Glossary: {t}")
    }
    pub const TERM_HINT: &str = "Glossary term. Press Enter for the definition.";
    pub const TERM_CLOSE: &str = "Close";
    pub const HISTORY: &str = "Chat history";
}
pub mod rail {
    pub const TITLE: &str = "Decisions";
    pub const LEGEND: &str = "Legend";
    pub fn group(label: &str, n: usize) -> String {
        format!("{label}, {n} items")
    }
    pub const JUMP: &str = "Jump to a group";
    pub fn open_count(n: usize) -> String {
        if n == 0 {
            "done".to_string()
        } else {
            format!("{n} open")
        }
    }
    pub const UPSTREAM: &str = "Depends on";
    pub const DOWNSTREAM: &str = "Affects";
    pub const NONE: &str = "none";
}
pub mod table {
    pub const SUMMARY: &str = "Summary";
    pub const REVERSIBILITY: &str = "Reversibility";
    pub const AGAINST: &str = "Strongest argument against";
    pub const RECOMMENDED: &str = "Recommended";
    pub const CHOSEN: &str = "Your answer";
    pub const PICK: &str = "Pick";
    pub fn tags(key: &str) -> Option<&'static str> {
        match key {
            "estimated" => Some("estimated"),
            "verified" => Some("verified"),
            "unknown" => Some("unknown"),
            _ => None,
        }
    }
    pub fn reversible(key: &str) -> Option<&'static str> {
        match key {
            "easy" => Some("Easy to change"),
            "costly" => Some("Costly to change"),
            "one-way" => Some("One-way: cannot be undone"),
            _ => None,
        }
    }
}
pub mod notice {
    pub fn implied(key: &str, by: &str) -> String {
        format!("{by} implies option {key}. Accept it or reject it.")
    }
    pub fn stale(by: &str) -> String {
        format!("Your answer can be out of date. {by} changed after you answered.")
    }
    pub fn moot(by: &str) -> String {
        format!("Not needed. {by} makes this item moot.")
    }
    pub fn conflict(with: &str) -> String {
        format!("Conflict with {with}. Pick an answer to resolve it.")
    }
    pub fn deferred(owner: &str) -> String {
        format!("Deferred. Owner: {owner}.")
    }
    pub const VERIFIED: &str = "Verified before this session. You do not need to answer.";
}
pub mod confirm_dialog {
    pub const CANCEL: &str = "Cancel";
    pub const IRREVERSIBLE: &str = "This cannot be undone:";
    pub const INPUT: &str = "Option key";
}
pub mod options {
    pub const CARDS: &str = "Cards";
    pub const TABLE: &str = "Table";
    pub const VIEW: &str = "Option view";
    pub fn more(n: usize) -> String {
        format!("{n} more")
    }
    pub const LESS: &str = "Less";
    pub const PICK: &str = "Pick";
    pub const CHOSEN: &str = "Your answer";
    pub const RECOMMENDED: &str = "Recommended";
    pub fn rev(key: &str) -> Option<&'static str> {
        match key {
            "easy" => Some("Easy to change"),
            "costly" => Some("Costly to change"),
            "one-way" => Some("One-way"),
            _ => None,
        }
    }
    pub fn rows_for(label: &str) -> String {
        format!("Effects of {label}")
    }
}
pub mod stats {
    pub const DECIDED: &str = "Decided";
    pub const DEFERRED: &str = "Deferred";
    pub const OTHER: &str = "Moot or implied";
    pub const OPEN: &str = "Still open";
}
pub mod groups {
    pub const DECIDED: &str = "Decided";
    pub const DEFERRED: &str = "Deferred";
    pub const OTHER: &str = "Moot or implied";
    pub const OPEN: &str = "Still open";
}
pub mod ledger {
    pub const LABEL: &str = "Ledger file";
    pub const COPY: &str = "Copy the ledger path";
    pub const COPIED: &str = "Path copied.";
}
pub mod state {
    pub const LOADING: &str = "Loading the session";
    pub mod empty {
        pub const TITLE: &str = "No decisions in this session";
        pub const BODY: &str =
            "The session file has no items. Open another file with forkdeck open.";
    }
    pub mod errors {
        pub mod auth {
            pub const TITLE: &str = "The server refused this page";
            pub const BODY: &str =
                "The link is old, or its token is wrong. Open the session again from a terminal.";
        }
        pub mod missing {
            pub const TITLE: &str = "The server does not know this session";
            pub const BODY: &str =
                "The session is gone, or the server restarted. Open it again from a terminal.";
        }
        pub mod network {
            pub const TITLE: &str = "The app cannot reach the server";
            pub const BODY: &str = "The server stopped, or this page lost the connection. Start it again from a terminal.";
        }
        pub mod server {
            pub const TITLE: &str = "The server hit an error";
            pub const BODY: &str = "Your saved answers are safe.";
        }
    }
    pub const RUN_THIS: &str = "Run this command in a terminal";
    pub const RELOAD: &str = "Reload";
    pub const SAVED: &str = "Your saved answers are safe.";
    pub const CLOSED_CHIP: &str = "This session is closed";
    pub const CLOSED_BODY: &str = "Read only. You can read every answer. You cannot change one.";
}
pub mod nav {
    pub const PREV: &str = "Previous";
    pub const NEXT: &str = "Next";
    pub const NEXT_OPEN: &str = "Next open item";
    pub const NEXT_OPEN_SHORT: &str = "Next open";
    pub const SKIP: &str = "Skip to the decision";
}
pub mod goto {
    pub const PROMPT: &str = "Go to item";
    pub fn unknown(id: &str) -> String {
        format!("No item named {id}.")
    }
}
pub const TOAST_CLOSE: &str = "Dismiss";
pub mod appbar {
    pub const OF: &str = "of";
    pub const LEFT: &str = "left";
    pub fn theme(t: &str) -> String {
        if t == "dark" {
            "Switch to light theme".to_string()
        } else {
            "Switch to dark theme".to_string()
        }
    }
}
pub const FATAL: &str = "Stopped";
pub mod close_screen {
    pub const ANSWER: &str = "Answer";
    pub const STATUS: &str = "Status";
    pub const ITEM: &str = "Item";
    pub const BLOCKS: &str = "Blocks";
    pub const CLOSE: &str = "Close the session";
    pub const BACK: &str = "Back to the items";
    pub const CLOSED: &str = "Session closed. The ledger is final.";
    pub const NONE: &str = "No deferred items.";
    pub const NO_ANSWER: &str = "no answer";
}
pub mod theme {
    pub const DARK: &str = "Dark";
    pub const LIGHT: &str = "Light";
}
