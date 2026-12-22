//! The Unix socket of the server: one JSON line in, one JSON line out.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

use super::Server;
use crate::store::{Error, private_dir};

pub const SOCK_NAME: &str = "forkdeck.sock";

const DEADLINE: Duration = Duration::from_secs(3);

/// Makes the directory (0700), removes a stale socket file, and listens (0600).
/// It fails if another server answers on the socket. The caller removes the file at the end.
pub fn listen(path: &Path) -> io::Result<UnixListener> {
    if let Some(dir) = path.parent() {
        private_dir(dir)?;
    }
    if path.symlink_metadata().is_ok() {
        match std::os::unix::net::UnixStream::connect(path) {
            Ok(_) => {
                return Err(io::Error::other(format!(
                    "a server already listens on {}",
                    path.display()
                )));
            }
            Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => std::fs::remove_file(path)?,
            Err(e) => return Err(e),
        }
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

#[derive(Serialize)]
pub(crate) struct Reply {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<ReplyError>,
}

#[derive(Serialize)]
struct ReplyError {
    code: &'static str,
    message: String,
}

pub(crate) fn ok(data: Value) -> Reply {
    Reply {
        ok: true,
        data: Some(data),
        error: None,
    }
}

pub(crate) fn fail(code: &'static str, message: impl Into<String>) -> Reply {
    Reply {
        ok: false,
        data: None,
        error: Some(ReplyError {
            code,
            message: message.into(),
        }),
    }
}

/// Accepts connections until the task stops.
pub async fn serve(server: Arc<Server>, listener: UnixListener) {
    let touched = server.clone();
    accept(
        listener,
        move || touched.touch(),
        move |line| dispatch(&server, line),
    )
    .await
}

/// The socket rules: one line in, one line out, the peer check, and the deadline.
pub(crate) async fn accept<T, D>(listener: UnixListener, touch: T, dispatch: D)
where
    T: Fn() + Send + Sync + 'static,
    D: Fn(&[u8]) -> Reply + Send + Sync + 'static,
{
    let hooks = Arc::new((touch, dispatch));
    while let Ok((conn, _)) = listener.accept().await {
        let hooks = hooks.clone();
        tokio::spawn(async move {
            (hooks.0)();
            // A slow or lost client has nothing to read.
            let _ = tokio::time::timeout(DEADLINE, handle(&hooks.1, conn)).await;
        });
    }
}

async fn handle(dispatch: &impl Fn(&[u8]) -> Reply, mut conn: UnixStream) -> io::Result<()> {
    if conn.peer_cred()?.uid() != nix::unistd::getuid().as_raw() {
        return Ok(());
    }
    let mut line = Vec::new();
    let read = BufReader::new(&mut conn).read_until(b'\n', &mut line).await;
    if line.is_empty() {
        return read.map(drop);
    }
    let mut out = serde_json::to_vec(&dispatch(&line))?;
    out.push(b'\n');
    conn.write_all(&out).await
}

/// A string field. A missing field and `null` give an empty string.
pub(crate) fn string<'a>(v: &'a Value, name: &str) -> Option<&'a str> {
    match v.get(name) {
        None | Some(Value::Null) => Some(""),
        Some(v) => v.as_str(),
    }
}

/// Reads the envelope. It returns the command and its arguments, or the error reply.
pub(crate) fn request(line: &[u8]) -> Result<(String, Option<Value>), Reply> {
    let request = serde_json::from_slice::<Value>(line)
        .ok()
        .filter(|r| r.is_object() || r.is_null());
    let parsed = request.as_ref().and_then(|r| {
        let v = match r.get("v") {
            None | Some(Value::Null) => 0,
            Some(v) => v.as_i64()?,
        };
        Some((v, string(r, "cmd")?, r.get("args")))
    });
    let Some((v, cmd, args)) = parsed else {
        return Err(fail("bad_request", "request is not valid JSON"));
    };
    if v != 1 {
        return Err(fail(
            "version",
            format!("protocol version {v} is not supported"),
        ));
    }
    Ok((cmd.to_string(), args.cloned()))
}

fn dispatch(server: &Server, line: &[u8]) -> Reply {
    let (cmd, args) = match request(line) {
        Ok(request) => request,
        Err(reply) => return reply,
    };
    let (cmd, args) = (cmd.as_str(), args.as_ref());
    match cmd {
        "ping" => {
            let addr = server.addr();
            let port: u16 = addr
                .rsplit_once(':')
                .and_then(|(_, p)| p.parse().ok())
                .unwrap_or_default();
            ok(json!({"pid": std::process::id(), "port": port, "version": server.version}))
        }
        "register" | "focus" => open(server, cmd, args),
        _ => fail("unknown_cmd", format!("unknown command {cmd}")),
    }
}

/// `register` and `focus`.
fn open(server: &Server, cmd: &str, args: Option<&Value>) -> Reply {
    let id = args
        .filter(|a| a.is_object())
        .and_then(|a| string(a, "id"))
        .unwrap_or_default();
    if id.is_empty() {
        return fail("bad_request", "args.id is required");
    }
    if id.contains(['/', '\\', '.']) {
        return fail("bad_request", "bad session id");
    }
    let token = match server.store.token(id) {
        Ok(token) => token,
        Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
            return fail("not_found", format!("no session {id}"));
        }
        Err(e) => return fail("bad_request", e.to_string()),
    };
    if let Err(e) = server.load(id) {
        return fail("internal", e.to_string());
    }
    let url = format!("http://{}/s/{id}#{token}", server.addr());
    if cmd == "register" {
        return ok(json!({"url": url}));
    }
    if server.hub.listening(id) {
        server.hub.publish(id, "focus", &json!({}));
        return ok(json!({"listening": true}));
    }
    ok(json!({"listening": false, "url": url}))
}
