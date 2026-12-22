//! The socket of a session window: `raise` and `load`. The rules are those of the
//! server socket.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};
use tokio::net::UnixListener;

use crate::server::sock::{Reply, accept, fail, ok, request, string};

/// What the socket can do with the window. Tests use a fake.
pub trait Window: Send + Sync + 'static {
    /// Restores, shows, and focuses the window.
    fn raise(&self) -> Result<(), String>;
    /// Loads a URL that passed `url_port`.
    fn load(&self, url: &str) -> Result<(), String>;
}

pub fn path(data_dir: &Path, id: &str) -> PathBuf {
    data_dir.join(format!("window-{id}.sock"))
}

/// The port of `url`, if the host is `127.0.0.1` and the path is `/s/<id>`.
pub fn url_port(url: &str, id: &str) -> Option<u16> {
    let rest = url.strip_prefix("http://127.0.0.1:")?;
    let (port, rest) = rest.split_once('/')?;
    let tail = rest.strip_prefix("s/")?.strip_prefix(id)?;
    if !(tail.is_empty() || tail.starts_with(['#', '?'])) {
        return None;
    }
    if !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    port.parse().ok()
}

/// Accepts connections until the task stops.
pub async fn serve(window: Arc<dyn Window>, id: String, listener: UnixListener) {
    accept(listener, || {}, move |line| dispatch(&*window, &id, line)).await
}

fn dispatch(window: &dyn Window, id: &str, line: &[u8]) -> Reply {
    let (cmd, args) = match request(line) {
        Ok(request) => request,
        Err(reply) => return reply,
    };
    let done = match cmd.as_str() {
        "raise" => window.raise(),
        "load" => {
            let url = args
                .as_ref()
                .filter(|a: &&Value| a.is_object())
                .and_then(|a| string(a, "url"))
                .unwrap_or_default();
            if url_port(url, id).is_none() {
                return fail("bad_request", "bad url");
            }
            window.load(url).and_then(|()| window.raise())
        }
        _ => return fail("unknown_cmd", format!("unknown command {cmd}")),
    };
    match done {
        Ok(()) => ok(json!({})),
        Err(e) => fail("internal", e),
    }
}
