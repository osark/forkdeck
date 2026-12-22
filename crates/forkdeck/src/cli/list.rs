//! `forkdeck list`. It reads files only. Newest session first.

use super::summary::summarize;
use super::{EXIT_OK, EXIT_USAGE, EXIT_WRITE, Env, args};
use crate::store::Store;

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    let Some((true, json)) = args::split(args).map(|(w, j)| (w.is_empty(), j)) else {
        env.complain("usage: forkdeck list [--json]");
        return EXIT_USAGE;
    };
    let listed = Store::new(&env.data_dir).and_then(|store| Ok((store.ids()?, store)));
    let (ids, store) = match listed {
        Ok(listed) => listed,
        Err(e) => return env.fail(EXIT_WRITE, e),
    };
    let mut heads = Vec::new();
    for id in ids {
        match summarize(&store, &id) {
            Ok(summary) => heads.push(summary.header),
            Err(e) => env.complain(format_args!("warning: skip {id}: {e}")),
        }
    }
    if json {
        return env.json(&heads);
    }
    for h in &heads {
        let state = if h.closed { "closed" } else { "open" };
        env.say(format_args!(
            "{}  {:<28} {} of {} · {} left  {state}",
            h.id,
            h.title,
            h.done,
            h.done + h.left,
            h.left
        ));
    }
    EXIT_OK
}
