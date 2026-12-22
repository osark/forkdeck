//! `forkdeck show`. It reads files only. It needs no server and changes nothing.

use std::io;

use super::summary::{Item, summarize};
use super::{EXIT_NOT_FOUND, EXIT_OK, EXIT_USAGE, EXIT_WRITE, Env, args};
use crate::store::{Error, Store};

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    let Some((&[id], json)) = args::split(args).as_ref().map(|(w, j)| (&w[..], *j)) else {
        env.complain("usage: forkdeck show <id> [--json]");
        return EXIT_USAGE;
    };
    let store = match Store::new(&env.data_dir) {
        Ok(store) => store,
        Err(e) => return env.fail(EXIT_WRITE, e),
    };
    let summary = match summarize(&store, id) {
        Ok(summary) => summary,
        Err(e) if not_found(&e) => {
            return env.fail(EXIT_NOT_FOUND, format_args!("no session {id}"));
        }
        Err(e) => return env.fail(EXIT_WRITE, e),
    };
    if json {
        return env.json(&summary);
    }
    let head = &summary.header;
    if let Some(h) = &head.handoff {
        let step = format!("next step: {}", h.next_step);
        if h.rescan {
            env.say(format_args!(
                "handoff: run the full conflict scan, then apply ({step})"
            ));
        } else {
            env.say(format_args!("handoff: {step}"));
        }
    }
    env.say(format_args!(
        "{} of {} · {} left",
        head.done,
        summary.items.len(),
        head.left
    ));
    for item in &summary.items {
        env.say(format_args!(
            "{:<4} {:<9} {}",
            item.id,
            item.state,
            text(item)
        ));
    }
    EXIT_OK
}

/// The session does not exist, or the ID cannot name one.
pub fn not_found(e: &Error) -> bool {
    match e {
        Error::Io(e) => e.kind() == io::ErrorKind::NotFound,
        Error::Other(e) => e.contains("bad session id"),
    }
}

fn text(item: &Item) -> String {
    let text = match item.state {
        "decided" | "verified" if item.label.is_empty() => item.answer.clone(),
        "decided" | "verified" => format!("{}. {}", item.answer, item.label),
        "implied" => format!(
            "{} (by {}), accept?",
            item.implied_option,
            item.implied_by.join(", ")
        ),
        "deferred" if item.blocks.is_empty() => format!("owner: {}", item.owner),
        "deferred" => format!("owner: {}, blocks: {}", item.owner, item.blocks),
        "moot" => format!("(by {})", item.moot_by),
        "stale" => format!("(changed by {})", item.stale_by),
        "conflict" => format!("(with {})", item.conflict_with.join(", ")),
        _ => String::new(),
    };
    text.trim().to_string()
}
