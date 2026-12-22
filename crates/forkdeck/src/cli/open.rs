//! `forkdeck open`.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use forkdeck_core::goquote::quote;
use forkdeck_core::ledger::{self, Chats};
use forkdeck_core::mask::mask_session;
use forkdeck_core::validate::parse;
use serde::Serialize;

use super::args::{OpenFlags, open_flags};
use super::launcher::{APP, NONE, Opened, TAB};
use super::{EXIT_INVALID, EXIT_NOT_FOUND, EXIT_OK, EXIT_SERVER, EXIT_USAGE, EXIT_WRITE};
use super::{Env, client};
use crate::store::Store;

#[derive(Serialize)]
struct Report<'a> {
    browser: &'a str,
    id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<&'a str>,
    warnings: &'a [String],
    window: &'a str,
}

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    let flags = match open_flags(args) {
        Ok(flags) => flags,
        Err(text) => {
            let _ = env.err.write_all(text.as_bytes());
            return EXIT_USAGE;
        }
    };
    if !["", APP, TAB, NONE].contains(&flags.window.as_str()) {
        let message = format!("unknown window mode {}", quote(&flags.window));
        return env.fail(EXIT_USAGE, message);
    }
    if flags.input.is_empty() == flags.resume.is_empty() {
        return env.fail(EXIT_USAGE, "give exactly one of --input or --resume");
    }
    let store = match Store::new(&env.data_dir) {
        Ok(store) => store,
        Err(e) => return env.fail(EXIT_WRITE, e),
    };
    let session = if flags.resume.is_empty() {
        create(env, &store, &flags.input)
    } else {
        resume(env, &store, &flags.resume)
    };
    let (id, warnings) = match session {
        Ok(session) => session,
        Err(code) => return code,
    };

    let url = match client::ensure_server(env).and_then(|()| client::register(&env.data_dir, &id)) {
        Ok(url) => url,
        Err(e) => return env.fail(EXIT_SERVER, e),
    };
    show_window(env, &flags, &id, warnings, &url)
}

/// Repairs the logs of an existing session.
fn resume(env: &mut Env, store: &Store, id: &str) -> Result<(String, Vec<String>), u8> {
    if store.load_session(id).is_err() {
        return Err(env.fail(EXIT_NOT_FOUND, format_args!("no session {id}")));
    }
    if let Err(e) = store.repair(id) {
        return Err(env.fail(EXIT_WRITE, e));
    }
    Ok((id.to_string(), Vec::new()))
}

/// Makes a session from the input file. It returns the ID and the mask warnings.
fn create(env: &mut Env, store: &Store, input: &str) -> Result<(String, Vec<String>), u8> {
    let data = fs::read(input)
        .map_err(|e| env.fail(EXIT_INVALID, format_args!("input: open {input}: {e}")))?;
    let mut session = match parse(&data) {
        Ok(session) => session,
        Err(errors) => {
            for message in errors {
                env.complain(format_args!("error: {message}"));
            }
            return Err(EXIT_INVALID);
        }
    };
    let home = std::env::var("HOME").unwrap_or_default();
    let warnings = mask_session(&mut session, &home);
    let (id, _) = store
        .create(&session, chrono::Local::now())
        .map_err(|e| env.fail(EXIT_WRITE, e))?;
    let dir = store.dir(&id);
    let text = ledger::render(&session, &[], &Chats::new());
    if let Err(e) = write_private(&dir.join("ledger.md"), &text) {
        // The first error is the one to report.
        let _ = fs::remove_dir_all(&dir);
        return Err(env.fail(EXIT_WRITE, e));
    }
    Ok((id, warnings))
}

fn write_private(path: &Path, data: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(data)
}

/// Opens the window and prints the result.
fn show_window(
    env: &mut Env,
    flags: &OpenFlags,
    id: &str,
    mut warnings: Vec<String>,
    url: &str,
) -> u8 {
    let mut show_url = flags.window == NONE;
    let opened = env.launcher.open(url, &flags.window, &mut warnings);
    let opened = opened.unwrap_or_else(|e| {
        env.complain(format_args!("warning: no window: {e}"));
        show_url = true; // the user can open it by hand
        Opened {
            used: NONE,
            name: "",
        }
    });
    if flags.json {
        return env.json(&Report {
            browser: opened.name,
            id,
            url: show_url.then_some(url),
            warnings: &warnings,
            window: opened.used,
        });
    }
    env.say(id);
    match opened.used {
        APP => env.say(format_args!("opened an app window: {}", opened.name)),
        TAB => env.say(format_args!("opened a browser tab: {}", opened.name)),
        _ => {}
    }
    if show_url {
        env.say(url);
    }
    for warning in &warnings {
        env.say(format_args!("warning: {}", warning.trim()));
    }
    EXIT_OK
}
