//! The CLI side: starts the window process and waits for `ready`.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// How long the window has to print `ready`.
pub const LIMIT: Duration = Duration::from_secs(5);

/// The line that the window prints after the first page load.
pub const READY: &str = "ready";

/// Starts `command` and waits for `ready` on its stdout. It does not wait for the
/// process to end. A process that is not ready in `limit` is killed.
pub fn start(mut command: Command, limit: Duration) -> Result<(), String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or("the window process has no pipe")?;
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let read = BufReader::new(stdout).read_line(&mut line);
        // The receiver is gone after the limit.
        let _ = send.send(read.is_ok() && line.trim_end() == READY);
    });
    let reason = match receive.recv_timeout(limit) {
        Ok(true) => return Ok(()),
        Err(RecvTimeoutError::Timeout) => {
            format!("the window was not ready in {} seconds", limit.as_secs())
        }
        Ok(false) | Err(RecvTimeoutError::Disconnected) => {
            "the window process ended before it was ready".to_string()
        }
    };
    // The process can be gone already.
    let _ = child.kill();
    let _ = child.wait();
    Err(reason)
}
