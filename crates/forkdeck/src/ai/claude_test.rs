use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use forkdeck_core::model::Source;
use tempfile::TempDir;

use super::claude::{ClaudeBackend, ENV_CMD};
use super::prompt::SYSTEM_PROMPT;
use super::prompt_test::card;
use super::{Backend, Event, Request};

/// Writes a fake claude. It records the working directory and the arguments in `<dir>/args`.
fn script(body: &str) -> (PathBuf, TempDir) {
    let dir = TempDir::new().unwrap();
    let cmd = dir.path().join("fake-claude");
    let args = dir.path().join("args");
    let source = format!(
        "#!/bin/sh\n{{ pwd; for a in \"$@\"; do echo \"$a\"; done; }} > {}\n{body}",
        args.display()
    );
    // A shell writes the file, so no child of another test holds it open for writing.
    let mut sh = Command::new("sh")
        .args(["-c", "cat > \"$0\" && chmod 755 \"$0\""])
        .arg(&cmd)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    sh.stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    assert!(sh.wait().unwrap().success());
    (cmd, dir)
}

fn stream(name: &str) -> String {
    format!(
        "{}/../../testdata/streams/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn replay() -> String {
    format!("cat '{}'\n", stream("ok.jsonl"))
}

/// Fails on the flag, then replays the good stream.
fn fails_on(flag: &str) -> String {
    format!(
        "case \"$*\" in *{flag}*) cat '{}'; exit 1;; esac\n{}",
        stream("noconv.jsonl"),
        replay()
    )
}

/// A request and its session directory.
fn req(source: Option<&str>, resume: &str) -> (Request, TempDir) {
    let dir = TempDir::new().unwrap();
    let source = source.map(|id| Source {
        claude_session_id: id.into(),
        cwd: dir.path().to_string_lossy().into_owned(),
    });
    let req = Request {
        session_dir: dir.path().join("session"),
        decision: card(),
        question: "Q?".into(),
        resume_id: resume.into(),
        source,
    };
    fs::create_dir(&req.session_dir).unwrap();
    (req, dir)
}

async fn collect(backend: &ClaudeBackend, req: Request) -> Vec<Event> {
    let mut rx = backend.ask(req).unwrap();
    let mut events = Vec::new();
    let all = async {
        while let Some(e) = rx.recv().await {
            events.push(e);
        }
    };
    tokio::time::timeout(Duration::from_secs(10), all)
        .await
        .expect("no end of stream");
    events
}

fn start(mode: &str) -> Event {
    Event::Start {
        session_id: "fork-1111".into(),
        mode: mode.into(),
    }
}

fn args(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join("args")).unwrap()
}

const REPLY: &str = "Option A keeps files on each host. The choice is yours.";

#[tokio::test]
async fn test_fork_command_line() {
    let (cmd, dir) = script(&replay());
    let (r, tmp) = req(Some("src-1"), "");
    let events = collect(&ClaudeBackend::with_cmd(&cmd), r).await;
    assert_eq!(
        events,
        [
            start("fork"),
            Event::Delta("Option A keeps ".into()),
            Event::Delta("files on each host. The choice is yours.".into()),
            Event::Done(REPLY.into()),
        ]
    );
    let text = args(&dir);
    let (cwd, rest) = text.split_once('\n').unwrap();
    assert_eq!(Path::new(cwd), tmp.path());
    for want in [
        "-p\n",
        "--verbose\n",
        "stream-json\n",
        "--include-partial-messages\n",
        "--resume\nsrc-1\n--fork-session\n",
        "--tools\nRead,Grep,Glob\n",
        "--allowed-tools\nRead,Grep,Glob\n",
        "--permission-mode\ndontAsk\n",
        "--permission-prompts\nnone\n",
        "--strict-mcp-config\n",
        "--disable-slash-commands\n",
        "--restricted\n",
        &format!("--append-system-prompt\n{SYSTEM_PROMPT}\n"),
    ] {
        assert!(rest.contains(want), "args lack {want}");
    }
    assert!(!rest.contains("dangerously-skip-permissions"));
    assert!(rest.ends_with("\nQ?\n"), "{rest}");
}

#[tokio::test]
async fn test_later_turn_resumes_without_fork() {
    let (cmd, dir) = script(&replay());
    let (r, _tmp) = req(Some("src-1"), "fork-1111");
    collect(&ClaudeBackend::with_cmd(&cmd), r).await;
    let text = args(&dir);
    assert!(text.contains("--resume\nfork-1111\n"), "{text}");
    assert!(
        !text.contains("--fork-session") && !text.contains("src-1"),
        "{text}"
    );
}

#[tokio::test]
async fn test_card_only_when_no_source() {
    let (cmd, dir) = script(&replay());
    let (r, _tmp) = req(None, "");
    let ai_dir = r.session_dir.join("ai");
    let events = collect(&ClaudeBackend::with_cmd(&cmd), r).await;
    assert_eq!(events[0], start("card-only"));
    let text = args(&dir);
    assert!(
        text.starts_with(&format!("{}\n", ai_dir.display())),
        "{text}"
    );
    assert!(text.contains("--session-id\n"), "{text}");
    assert!(
        !text.contains("--fork-session") && !text.contains("--resume"),
        "{text}"
    );
    assert!(ai_dir.join("card-D03.md").exists());
}

#[tokio::test]
async fn test_missing_source_falls_back_to_card_only() {
    let (cmd, dir) = script(&fails_on("--fork-session"));
    let (r, _tmp) = req(Some("gone"), "");
    let ai_dir = r.session_dir.join("ai");
    let events = collect(&ClaudeBackend::with_cmd(&cmd), r).await;
    assert_eq!(events[0], start("card-only"));
    assert_eq!(events.last(), Some(&Event::Done(REPLY.into())));
    assert!(!events.iter().any(|e| matches!(e, Event::Error(_))));
    assert!(args(&dir).starts_with(&format!("{}\n", ai_dir.display())));
}

/// differences.md, Ask AI.
#[tokio::test]
async fn lost_card_only_conversation_starts_a_new_one() {
    let (cmd, dir) = script(&fails_on("--resume"));
    let (r, _tmp) = req(None, "old-id");
    let events = collect(&ClaudeBackend::with_cmd(&cmd), r).await;
    assert_eq!(events[0], start("card-only"));
    assert_eq!(events.last(), Some(&Event::Done(REPLY.into())));
    let text = args(&dir);
    assert!(
        text.contains("--session-id\n") && !text.contains("old-id"),
        "{text}"
    );
}

async fn last_event(body: &str, resume: &str) -> Event {
    let (cmd, _dir) = script(body);
    let (r, _tmp) = req(None, resume);
    collect(&ClaudeBackend::with_cmd(&cmd), r)
        .await
        .pop()
        .unwrap()
}

#[tokio::test]
async fn test_backend_failure_gives_error() {
    let last = last_event("echo 'boom: rate limit' >&2\nexit 3\n", "").await;
    assert_eq!(last, Event::Error("boom: rate limit".into()));
    let last = last_event("exit 3\n", "").await;
    assert_eq!(last, Event::Error("exit status 3".into()));
    let last = last_event("exit 0\n", "").await;
    assert_eq!(last, Event::Error("the AI ended with no result".into()));
}

#[tokio::test]
async fn test_result_error_gives_error() {
    let body = "echo '{\"type\":\"result\",\"is_error\":true,\"result\":\"model overloaded\"}'\n";
    let last = last_event(body, "x").await;
    assert_eq!(last, Event::Error("model overloaded".into()));
}

#[tokio::test]
async fn test_missing_command() {
    let backend = ClaudeBackend::with_cmd("/nonexistent/claude-xyz");
    let (r, _tmp) = req(None, "");
    assert_eq!(backend.ask(r).unwrap_err(), "claude-xyz not found");
    assert!(backend.available().is_err());
}

#[tokio::test]
async fn test_env_override_and_stdin() {
    // The script fails if stdin is not at end of file. The CLI must get /dev/null.
    let (cmd, _dir) = script(&format!("if read x; then exit 9; fi\n{}", replay()));
    let backend = ClaudeBackend::from_env(|name| (name == ENV_CMD).then(|| cmd.clone().into()));
    let (r, _tmp) = req(None, "");
    let events = collect(&backend, r).await;
    assert_eq!(events.last(), Some(&Event::Done(REPLY.into())));
}

#[tokio::test]
async fn test_cancel_kills_process_group() {
    let pid_dir = TempDir::new().unwrap();
    let pid_file = pid_dir.path().join("pid");
    let body = format!("sleep 30 &\necho $! > {}\nwait\n", pid_file.display());
    let (cmd, _dir) = script(&body);
    let (r, _tmp) = req(None, "");
    let rx = ClaudeBackend::with_cmd(&cmd).ask(r).unwrap();
    let pid = until(|| {
        fs::read_to_string(&pid_file)
            .ok()?
            .trim()
            .parse::<u32>()
            .ok()
    })
    .await;
    drop(rx);
    // A killed process is gone, or it waits for its parent as a zombie.
    until(|| {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        (stat.is_empty() || stat.contains(") Z ")).then_some(())
    })
    .await;
}

async fn until<T>(get: impl Fn() -> Option<T>) -> T {
    for _ in 0..250 {
        if let Some(v) = get() {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the condition did not come true");
}
