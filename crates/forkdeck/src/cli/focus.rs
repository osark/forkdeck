//! `forkdeck focus`. It starts the server if needed. If no page listens, it opens the
//! window again.

use serde_json::json;

use super::launcher::NONE;
use super::show::not_found;
use super::{EXIT_NOT_FOUND, EXIT_OK, EXIT_SERVER, EXIT_USAGE, EXIT_WRITE};
use super::{Env, args, client};
use crate::server::sock::SOCK_NAME;
use crate::store::Store;
use crate::window;

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    let Some(&[id]) = args::split(args).as_ref().map(|(w, _)| &w[..]) else {
        env.complain("usage: forkdeck focus <id>");
        return EXIT_USAGE;
    };
    let store = match Store::new(&env.data_dir) {
        Ok(store) => store,
        Err(e) => return env.fail(EXIT_WRITE, e),
    };
    match store.load_session(id) {
        Ok(_) => {}
        Err(e) if not_found(&e) => {
            return env.fail(EXIT_NOT_FOUND, format_args!("no session {id}"));
        }
        Err(e) => return env.fail(EXIT_WRITE, e),
    }
    if let Err(e) = client::ensure_server(env) {
        return env.fail(EXIT_SERVER, e);
    }
    let sock = env.data_dir.join(SOCK_NAME);
    let reply = match client::call(&sock, "focus", json!({"id": id})) {
        Ok(reply) => reply,
        Err(e) => return env.fail(EXIT_SERVER, e),
    };
    if reply["ok"] != true {
        let code = match reply["error"]["code"].as_str() {
            Some("not_found") => EXIT_NOT_FOUND,
            _ => EXIT_SERVER,
        };
        let message = reply["error"]["message"].as_str();
        return env.fail(code, message.unwrap_or("focus failed"));
    }
    let data = &reply["data"];
    if data["listening"] == true {
        // With no window on the socket, a browser tab holds the page.
        let window = window::sock::path(&env.data_dir, id);
        let _ = client::call(&window, "raise", json!({}));
        env.say(format_args!("focused {id}"));
        return EXIT_OK;
    }
    let Some(url) = data["url"].as_str() else {
        return env.fail(EXIT_SERVER, "bad reply from the server");
    };
    let mut warnings = Vec::new();
    let opened = env.launcher.open(url, "", &mut warnings);
    for warning in warnings {
        env.say(format_args!("warning: {warning}"));
    }
    match opened {
        Err(e) => env.fail(EXIT_SERVER, format_args!("no window: {e}")),
        Ok(opened) if opened.used == NONE => {
            env.say(url);
            EXIT_OK
        }
        Ok(opened) => {
            env.say(format_args!("opened a window again: {}", opened.name));
            EXIT_OK
        }
    }
}
