//! The socket client: blocking `std` sockets, one request and one reply.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::Env;
use crate::server::sock::SOCK_NAME;

/// Sends one request and returns the reply.
pub fn call(sock: &Path, cmd: &str, args: Value) -> io::Result<Value> {
    let mut conn = UnixStream::connect(sock)?;
    conn.set_read_timeout(Some(Duration::from_secs(3)))?;
    conn.set_write_timeout(Some(Duration::from_secs(3)))?;
    let mut line = serde_json::to_vec(&json!({"v": 1, "cmd": cmd, "args": args}))?;
    line.push(b'\n');
    conn.write_all(&line)?;
    let mut reply = String::new();
    BufReader::new(conn).read_line(&mut reply)?;
    Ok(serde_json::from_str(&reply)?)
}

/// Starts `forkdeck serve` as a detached process. `serve` leaves the terminal itself.
pub fn spawn_self(data_dir: &Path) -> io::Result<()> {
    let mut command = Command::new(crate::appimage::program()?);
    crate::appimage::clean(&mut command);
    command
        .arg("serve")
        .env("FORKDECK_DATA_DIR", data_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

fn ping(sock: &Path) -> bool {
    call(sock, "ping", json!({})).is_ok_and(|reply| reply["ok"] == true)
}

/// Pings the socket. If nobody answers, it starts a server and waits.
pub fn ensure_server(env: &Env) -> Result<(), String> {
    let sock = env.data_dir.join(SOCK_NAME);
    if ping(&sock) {
        return Ok(());
    }
    (env.spawn)().map_err(|e| format!("cannot start the server: {e}"))?;
    let deadline = Instant::now() + env.wait;
    while Instant::now() < deadline {
        if ping(&sock) {
            return Ok(());
        }
        sleep(Duration::from_millis(25));
    }
    Err("the server did not answer in time".to_string())
}

/// Asks the server for its port.
pub fn port(data_dir: &Path) -> Result<u16, String> {
    let reply = call(&data_dir.join(SOCK_NAME), "ping", json!({})).map_err(|e| e.to_string())?;
    reply["data"]["port"]
        .as_u64()
        .and_then(|port| u16::try_from(port).ok())
        .filter(|port| *port != 0)
        .ok_or_else(|| "the server sent no port".to_string())
}

/// Asks the server for the URL of a session.
pub fn register(data_dir: &Path, id: &str) -> Result<String, String> {
    let reply = call(&data_dir.join(SOCK_NAME), "register", json!({"id": id}))
        .map_err(|e| e.to_string())?;
    if reply["ok"] != true {
        return Err(match reply["error"]["code"].as_str() {
            Some("version") => {
                "the running server is another version: run pkill -f \"forkdeck serve\"".to_string()
            }
            _ => reply["error"]["message"]
                .as_str()
                .unwrap_or("register failed")
                .to_string(),
        });
    }
    match reply["data"]["url"].as_str() {
        Some(url) if !url.is_empty() => Ok(url.to_string()),
        _ => Err("the server sent no URL".to_string()),
    }
}
