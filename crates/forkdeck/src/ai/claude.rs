//! Runs the `claude` CLI with read tools only (R10).

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use super::backend::{Backend, Event, Request};
use super::prompt::{SYSTEM_PROMPT, write_card};

/// Names the variable that overrides the path of the claude binary.
pub const ENV_CMD: &str = "FORKDECK_AI_CMD";

/// The read-only flag set of R10, with `--restricted` from the gate.
const RO_FLAGS: &[&str] = &[
    "--tools",
    "Read,Grep,Glob",
    "--allowed-tools",
    "Read,Grep,Glob",
    "--permission-mode",
    "dontAsk",
    "--permission-prompts",
    "none",
    "--strict-mcp-config",
    "--disable-slash-commands",
    "--restricted",
];

const OUT_FLAGS: &[&str] = &[
    "-p",
    "--verbose",
    "--output-format",
    "stream-json",
    "--include-partial-messages",
];

const MAX_LINE: u64 = 16 * 1024 * 1024;
const NO_CONVERSATION: &str = "No conversation found";

pub struct ClaudeBackend {
    cmd: OsString,
}

impl ClaudeBackend {
    pub fn new() -> ClaudeBackend {
        ClaudeBackend::from_env(|name| std::env::var_os(name))
    }

    pub(crate) fn from_env(var: impl Fn(&str) -> Option<OsString>) -> ClaudeBackend {
        let cmd = var(ENV_CMD).filter(|v| !v.is_empty());
        ClaudeBackend {
            cmd: cmd.unwrap_or_else(|| "claude".into()),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_cmd(cmd: impl Into<OsString>) -> ClaudeBackend {
        ClaudeBackend { cmd: cmd.into() }
    }

    /// The binary, found on `PATH`.
    fn path(&self) -> Result<PathBuf, String> {
        let cmd = Path::new(&self.cmd);
        let executable = |p: &Path| {
            p.metadata()
                .is_ok_and(|m| !m.is_dir() && m.permissions().mode() & 0o111 != 0)
        };
        let found = if self.cmd.as_encoded_bytes().contains(&b'/') {
            executable(cmd).then(|| cmd.to_path_buf())
        } else {
            let path = std::env::var_os("PATH").unwrap_or_default();
            std::env::split_paths(&path)
                .map(|dir| dir.join(cmd))
                .find(|p| executable(p))
                // Refuse a match in a relative directory.
                .filter(|p| p.is_absolute())
        };
        found.ok_or_else(|| {
            let name = cmd.file_name().unwrap_or(&self.cmd);
            format!("{} not found", name.to_string_lossy())
        })
    }
}

struct Attempt {
    dir: PathBuf,
    args: Vec<String>,
    mode: &'static str,
}

fn attempt(dir: PathBuf, mode: &'static str, session: &[&str], question: &str) -> Attempt {
    let args = [
        OUT_FLAGS,
        session,
        RO_FLAGS,
        &["--append-system-prompt", SYSTEM_PROMPT, question],
    ];
    Attempt {
        dir,
        mode,
        args: args.concat().into_iter().map(String::from).collect(),
    }
}

fn new_uuid() -> Result<String, String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let hex: String = b.iter().map(|b| format!("{b:02x}")).collect();
    Ok([
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-"))
}

/// The command lines for claude: the first try, and the fallback.
fn plan(req: &Request) -> Result<(Attempt, Option<Attempt>), String> {
    let ai_dir = req.session_dir.join("ai");
    let card = || write_card(&req.session_dir, &req.decision).map_err(|e| e.to_string());
    let card_only = |session: &[&str]| attempt(ai_dir.clone(), "card-only", session, &req.question);
    let new_card = || Ok::<_, String>(card_only(&["--session-id", &new_uuid()?]));
    let Some(source) = &req.source else {
        card()?;
        if req.resume_id.is_empty() {
            return Ok((new_card()?, None));
        }
        // `claude` can lose the conversation when the session directory moves (R14).
        let first = card_only(&["--resume", &req.resume_id]);
        return Ok((first, Some(new_card()?)));
    };
    let session: &[&str] = if req.resume_id.is_empty() {
        &["--resume", &source.claude_session_id, "--fork-session"]
    } else {
        &["--resume", &req.resume_id]
    };
    let cwd = PathBuf::from(&source.cwd);
    let first = attempt(cwd, "fork", session, &req.question);
    if !req.resume_id.is_empty() {
        return Ok((first, None));
    }
    card()?;
    Ok((first, Some(new_card()?)))
}

impl Backend for ClaudeBackend {
    fn available(&self) -> Result<(), String> {
        self.path().map(drop)
    }

    fn ask(&self, req: Request) -> Result<mpsc::Receiver<Event>, String> {
        let bin = self.path()?;
        let (first, fallback) = plan(&req)?;
        let (tx, rx) = mpsc::channel(16);
        tokio::spawn(async move {
            let replies = async {
                let mut last = run(&bin, &first, &tx, fallback.is_some()).await;
                if let (None, Some(fallback)) = (&last, &fallback) {
                    last = run(&bin, fallback, &tx, false).await;
                }
                if let Some(last) = last {
                    // A closed channel means that nobody reads the reply.
                    let _ = tx.send(last).await;
                }
            };
            // A drop of `replies` drops the process group guard.
            tokio::select! {
                () = tx.closed() => {}
                () = replies => {}
            }
        });
        Ok(rx)
    }
}

/// Kills the process group on a drop, until the process is waited for.
struct Group(Option<Pid>);

impl Drop for Group {
    fn drop(&mut self) {
        if let Some(pid) = self.0 {
            // The group can be gone already.
            let _ = killpg(pid, Signal::SIGKILL);
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Line {
    r#type: Option<String>,
    subtype: Option<String>,
    session_id: Option<String>,
    result: Option<String>,
    is_error: Option<bool>,
    event: Option<StreamEvent>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct StreamEvent {
    r#type: Option<String>,
    delta: Option<Delta>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Delta {
    r#type: Option<String>,
    text: Option<String>,
}

/// The last 4 KiB of a stream.
async fn tail(mut from: impl AsyncReadExt + Unpin, to: Arc<Mutex<Vec<u8>>>) {
    let mut chunk = [0; 4096];
    while let Ok(n @ 1..) = from.read(&mut chunk).await {
        let mut to = to.lock().unwrap_or_else(|e| e.into_inner());
        to.extend_from_slice(&chunk[..n]);
        let over = to.len().saturating_sub(4096);
        to.drain(..over);
    }
}

/// The text for a failed process.
fn exit_text(status: ExitStatus) -> String {
    if let Some(code) = status.code() {
        return format!("exit status {code}");
    }
    let n = status.signal().unwrap_or_default();
    let name = match Signal::try_from(n) {
        Ok(Signal::SIGHUP) => "hangup",
        Ok(Signal::SIGINT) => "interrupt",
        Ok(Signal::SIGABRT) => "aborted",
        Ok(Signal::SIGKILL) => "killed",
        Ok(Signal::SIGSEGV) => "segmentation fault",
        Ok(Signal::SIGPIPE) => "broken pipe",
        Ok(Signal::SIGTERM) => "terminated",
        _ => return format!("signal: signal {n}"),
    };
    format!("signal: {name}")
}

/// Starts one process and sends its events. Returns the last event, or `None` when the
/// conversation does not exist and a fallback must run. With `can_fallback`, it holds back
/// `Start` until the first delta, so a missing source session leaves no trace.
async fn run(
    bin: &Path,
    a: &Attempt,
    out: &mpsc::Sender<Event>,
    mut can_fallback: bool,
) -> Option<Event> {
    let mut command = Command::new(bin);
    crate::appimage::clean(command.as_std_mut());
    let spawned = command
        .args(&a.args)
        .current_dir(&a.dir)
        // claude waits 3 seconds on an open stdin.
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("CLAUDECODE")
        .process_group(0)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => return Some(Event::Error(e.to_string())),
    };
    let mut group = Group(child.id().map(|id| Pid::from_raw(id as i32)));
    let stderr = Arc::new(Mutex::new(Vec::new()));
    let reader = tokio::spawn(tail(child.stderr.take()?, stderr.clone()));
    let mut stdout = BufReader::new(child.stdout.take()?);

    let mut pending = None;
    let mut result = None;
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match (&mut stdout)
            .take(MAX_LINE)
            .read_until(b'\n', &mut buf)
            .await
        {
            Ok(0) | Err(_) => break,
            Ok(n) if n as u64 == MAX_LINE && buf.last() != Some(&b'\n') => break,
            Ok(_) => {}
        }
        let Ok(line) = serde_json::from_str::<Line>(&String::from_utf8_lossy(&buf)) else {
            continue;
        };
        match line.r#type.as_deref() {
            Some("system") if line.subtype.as_deref() == Some("init") => {
                let start = Event::Start {
                    session_id: line.session_id.unwrap_or_default(),
                    mode: a.mode.into(),
                };
                if can_fallback {
                    pending = Some(start);
                } else {
                    let _ = out.send(start).await;
                }
            }
            Some("stream_event") => {
                let Some(event) = line.event else { continue };
                if event.r#type.as_deref() != Some("content_block_delta") {
                    continue;
                }
                let Some(delta) = event.delta else { continue };
                if delta.r#type.as_deref() != Some("text_delta") {
                    continue;
                }
                if let Some(start) = pending.take() {
                    let _ = out.send(start).await;
                    can_fallback = false;
                }
                let _ = out.send(Event::Delta(delta.text.unwrap_or_default())).await;
            }
            Some("result") => {
                result = Some((
                    line.is_error.unwrap_or_default(),
                    line.result.unwrap_or_default(),
                ));
            }
            _ => {}
        }
    }
    drop(stdout);
    let status = child.wait().await;
    group.0 = None;
    // A process that the child left behind can hold stderr open.
    let _ = tokio::time::timeout(Duration::from_secs(2), reader).await;

    let message = match result {
        Some((false, text)) => {
            if let Some(start) = pending {
                let _ = out.send(start).await;
            }
            return Some(Event::Done(text));
        }
        Some((true, text)) => text,
        None => {
            let stderr = stderr.lock().unwrap_or_else(|e| e.into_inner());
            let text = String::from_utf8_lossy(&stderr).trim().to_string();
            match status {
                _ if !text.is_empty() => text,
                Ok(status) if !status.success() => exit_text(status),
                Ok(_) => "the AI ended with no result".into(),
                Err(e) => e.to_string(),
            }
        }
    };
    if can_fallback && message.contains(NO_CONVERSATION) {
        return None;
    }
    Some(Event::Error(message))
}
