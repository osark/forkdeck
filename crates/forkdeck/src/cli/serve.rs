//! `forkdeck serve`. If another server already answers, it exits 0 at once.

use std::time::Duration;

use serde_json::json;
use tokio::runtime::Runtime;
use tokio::signal::unix::{SignalKind, signal};

use super::{EXIT_OK, EXIT_SERVER, EXIT_USAGE, client};
use crate::server::serve::{Options, serve};
use crate::server::sock::SOCK_NAME;
use crate::store::{self, data_dir};

const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);

pub fn run(args: &[String]) -> u8 {
    // Leave the terminal of the caller. This fails for a process group leader, which a
    // shell has put in its own job already.
    let _ = nix::unistd::setsid();
    if !args.is_empty() {
        eprintln!("usage: forkdeck serve");
        return EXIT_USAGE;
    }
    let dir = match data_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_SERVER;
        }
    };
    let options = Options {
        data_dir: dir.clone(),
        sock_path: None,
        version: env!("CARGO_PKG_VERSION").to_string(),
        idle_timeout: IDLE_TIMEOUT,
    };
    let Err(e) = start(options) else {
        return EXIT_OK;
    };
    match client::call(&dir.join(SOCK_NAME), "ping", json!({})) {
        Ok(reply) if reply["ok"] == true => EXIT_OK,
        _ => {
            eprintln!("error: {e}");
            EXIT_SERVER
        }
    }
}

/// Runs the server until SIGINT, SIGTERM, or the idle stop.
fn start(options: Options) -> store::Result<()> {
    Runtime::new()?.block_on(async {
        let mut int = signal(SignalKind::interrupt())?;
        let mut term = signal(SignalKind::terminate())?;
        serve(options, async {
            tokio::select! {
                _ = int.recv() => {}
                _ = term.recv() => {}
            }
        })
        .await
    })
}
