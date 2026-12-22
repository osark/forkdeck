//! `forkdeck app`: the desktop icon. It opens the newest session.

use super::launcher::{APP, TAB};
use super::summary::summarize;
use super::{EXIT_NOT_FOUND, EXIT_SERVER, EXIT_USAGE, EXIT_WRITE, Env, client, open};
use crate::store::Store;

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    if !args.is_empty() {
        env.complain("usage: forkdeck app");
        return EXIT_USAGE;
    }
    let listed = Store::new(&env.data_dir).and_then(|store| Ok((store.ids()?, store)));
    let (ids, store) = match listed {
        Ok(listed) => listed,
        Err(e) => return env.fail(EXIT_WRITE, e),
    };
    // The newest session that `list` shows. A closed session counts.
    for id in ids {
        match summarize(&store, &id) {
            Ok(_) => return open::run(env, &["--resume".to_string(), id]),
            Err(e) => env.complain(format_args!("warning: skip {id}: {e}")),
        }
    }
    empty(env)
}

/// Opens the page that says that no session exists.
fn empty(env: &mut Env) -> u8 {
    env.complain("error: no session exists");
    let port = client::ensure_server(env).and_then(|()| client::port(&env.data_dir));
    let url = match port {
        Ok(port) => format!("http://127.0.0.1:{port}/empty"),
        Err(e) => return env.fail(EXIT_SERVER, e),
    };
    let mut warnings = Vec::new();
    match env.launcher.open(&url, "", &mut warnings) {
        Ok(o) if o.used == APP => env.say(format_args!("opened an app window: {}", o.name)),
        Ok(o) if o.used == TAB => env.say(format_args!("opened a browser tab: {}", o.name)),
        Ok(_) => env.say(&url),
        Err(e) => {
            env.complain(format_args!("warning: no window: {e}"));
            env.say(&url);
        }
    }
    for warning in &warnings {
        env.say(format_args!("warning: {}", warning.trim()));
    }
    EXIT_NOT_FOUND
}
