use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;

use forkdeck_core::api::{AnswerResp, Seq, StateView};
use forkdeck_core::cascade::{ItemState, State};
use forkdeck_core::model::ChatEntry;
use serde_json::{Value, json};

use super::auth::CSP;
use super::helper_test::{Env, env, serve_store};
use crate::store::Store;

impl Env {
    async fn get(&self, path: &str) -> (u16, String) {
        let (code, _, body) = self.call("GET", path, &self.headers("GET"), "").await;
        (code, body)
    }

    async fn post(&self, path: &str, body: Value) -> (u16, String) {
        let headers = self.headers("POST");
        let (code, _, body) = self.call("POST", path, &headers, &body.to_string()).await;
        (code, body)
    }

    async fn state(&self) -> StateView {
        let (code, body) = self.get(&self.api("/state")).await;
        assert_eq!(code, 200, "state: {body}");
        serde_json::from_str(&body).unwrap()
    }

    async fn answer(&self, body: Value) -> (u16, AnswerResp, String) {
        let (code, raw) = self.post(&self.api("/answers"), body).await;
        let resp = serde_json::from_str(&raw).unwrap_or_default();
        (code, resp, raw)
    }

    fn session_dir(&self) -> std::path::PathBuf {
        self.server.store.dir(&self.id)
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.session_dir().join(name)).unwrap()
    }

    fn entries(&self) -> usize {
        self.read("answers.jsonl").lines().count()
    }

    fn chat(&self, decision: &str, turn: i64, role: &str, text: &str, at: &str) {
        let entry = ChatEntry {
            turn,
            role: role.into(),
            text: text.into(),
            at: at.into(),
            ..ChatEntry::default()
        };
        self.server
            .store
            .append_chat(&self.id, decision, &entry)
            .unwrap();
    }
}

fn item(s: &StateView, id: &str) -> ItemState {
    s.items
        .iter()
        .find(|i| i.id == id)
        .cloned()
        .unwrap_or_default()
}

fn pick(decision: &str, option: &str) -> Value {
    json!({"decision": decision, "action": "pick", "option": option})
}

fn act(decision: &str, action: &str) -> Value {
    json!({"decision": decision, "action": action})
}

#[tokio::test]
async fn test_get_state() {
    let e = env("cascade").await;
    let s = e.state().await;
    assert_eq!((s.items.len(), s.decisions.len()), (6, 6));
    assert_eq!((s.done, s.left, s.counts["pending"]), (0, 6, 6));
    assert_eq!(s.session.id, e.id);
    assert_eq!(s.session.source_mode, "card-only");
    assert!(!s.session.mode.is_empty() && !s.closed);
    assert_eq!(item(&s, "D02").upstream[0], "D01");
    assert!(s.session.ledger_path.ends_with("/ledger.md"));
}

#[tokio::test]
async fn test_csp_header() {
    let e = env("minimal").await;
    let (_, head, _) = e.call("GET", &e.api("/state"), &e.headers("GET"), "").await;
    assert!(CSP.contains("script-src 'self' 'wasm-unsafe-eval';"));
    let want = format!("content-security-policy: {CSP}").to_ascii_lowercase();
    assert!(head.contains(&want), "{head}");
}

#[tokio::test]
async fn test_pick_writes_ledger_before_reply() {
    let e = env("cascade").await;
    let (code, r, raw) = e.answer(pick("D01", "A")).await;
    assert_eq!(code, 200, "{raw}");
    assert_eq!((r.seq, r.state.done), (1, 1), "{raw}");
    assert_eq!(item(&r.state, "D01").answer, "A");
    let change = r.changes.iter().find(|c| c.id == "D03").expect("no change");
    assert_eq!((change.from, change.to), (State::Pending, State::Implied));
    assert_eq!(change.by, "D01");
    // The files already hold the entry when the reply arrives.
    assert_eq!(e.entries(), 1);
    assert!(e.read("ledger.md").contains("### D01"));
    let ledger = e.session_dir().join("ledger.md");
    let mode = ledger.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[tokio::test]
async fn test_bad_requests() {
    let e = env("cascade").await;
    for body in [
        json!({"decision": "D99", "action": "pick", "option": "A"}),
        json!({"decision": "D01", "action": "pick", "option": "Z"}),
        json!({"decision": "D01", "action": "pick"}),
        json!({"decision": "D01", "action": "fly"}),
        json!({"decision": "D01", "action": "defer"}),
        json!({"action": "pick", "option": "A"}),
        json!(["D01", "pick", "A"]),
    ] {
        let (code, _, raw) = e.answer(body.clone()).await;
        assert!(
            code == 400 && raw.contains("\"error\""),
            "{body}: {code} {raw}"
        );
    }
    assert_eq!(
        e.read("answers.jsonl"),
        "",
        "a bad request wrote to the log"
    );
}

#[tokio::test]
async fn test_body_too_large() {
    let e = env("cascade").await;
    let (code, raw) = e
        .post(&e.api("/answers"), json!({"note": "x".repeat(70_000)}))
        .await;
    assert_eq!(
        (code, raw.as_str()),
        (413, "{\"error\":\"body too large\"}\n")
    );
}

#[tokio::test]
async fn test_one_way_needs_confirm() {
    let e = env("cascade").await;
    let (code, _, raw) = e.answer(pick("D04", "B")).await;
    assert!(code == 409 && raw.contains("\"irreversible\""), "{raw}");
    let mut body = pick("D04", "B");
    body["confirm"] = "A".into();
    assert_eq!(e.answer(body.clone()).await.0, 409, "wrong confirm");
    assert_eq!(e.read("answers.jsonl"), "");
    body["confirm"] = "B".into();
    let (code, r, raw) = e.answer(body).await;
    assert_eq!(code, 200, "{raw}");
    assert_eq!(item(&r.state, "D04").answer, "B");
    let answers = e.server.store.load_answers(&e.id).unwrap();
    assert!(answers.len() == 1 && answers[0].confirmed, "{answers:?}");
    // A two-way pick needs no confirm.
    assert_eq!(e.answer(pick("D04", "A")).await.0, 200);
}

#[tokio::test]
async fn test_defer_and_undo() {
    let e = env("cascade").await;
    assert_eq!(e.answer(act("D03", "undo")).await.0, 409);
    let (code, r, raw) = e
        .answer(json!({"decision": "D03", "action": "defer", "owner": "Sam", "blocks": "D05"}))
        .await;
    let d3 = item(&r.state, "D03");
    assert_eq!(code, 200, "{raw}");
    assert_eq!((d3.state, d3.owner.as_str()), (State::Deferred, "Sam"));
    let (code, r, raw) = e.answer(act("D03", "undo")).await;
    assert_eq!(code, 200, "{raw}");
    assert_eq!(item(&r.state, "D03").state, State::Pending);
    assert_eq!(e.entries(), 2);
}

#[tokio::test]
async fn test_accept_and_reject_implied() {
    let e = env("cascade").await;
    assert_eq!(e.answer(act("D03", "accept_implied")).await.0, 409);
    e.answer(pick("D01", "A")).await;
    let (code, r, raw) = e.answer(act("D03", "reject_implied")).await;
    assert_eq!(code, 200, "{raw}");
    assert_eq!(item(&r.state, "D03").state, State::Pending);
    let e = env("cascade").await;
    e.answer(pick("D01", "A")).await;
    let (code, r, raw) = e.answer(act("D03", "accept_implied")).await;
    let d3 = item(&r.state, "D03");
    assert_eq!(code, 200, "{raw}");
    assert_eq!((d3.state, d3.answer.as_str()), (State::Decided, "B"));
}

#[tokio::test]
async fn test_accept_all() {
    let e = env("cascade").await;
    e.answer(pick("D01", "A")).await; // implies D03 B
    e.answer(pick("D02", "B")).await; // D02 option B implies nothing
    let all = e.api("/implied/accept-all");
    let (code, raw) = e.post(&all, json!({})).await;
    assert_eq!(code, 200, "{raw}");
    let r: AnswerResp = serde_json::from_str(&raw).unwrap();
    let d3 = item(&r.state, "D03");
    assert_eq!((d3.state, d3.answer.as_str()), (State::Decided, "B"));
    assert_eq!((r.seq, e.entries()), (3, 3));
    // A second call has nothing to accept and writes nothing.
    assert_eq!(e.post(&all, json!({})).await.0, 200);
    assert_eq!(e.entries(), 3);
}

#[tokio::test]
async fn test_close() {
    let e = env("cascade").await;
    e.answer(pick("D01", "A")).await;
    let close = e.api("/close");
    assert_eq!(e.post(&close, json!({"next_step": "fly"})).await.0, 400);
    let (code, raw) = e
        .post(&close, json!({"next_step": "apply", "rescan": true}))
        .await;
    assert_eq!(code, 200, "{raw}");
    assert_eq!(serde_json::from_str::<Seq>(&raw).unwrap().seq, 2);
    let answers = e.server.store.load_answers(&e.id).unwrap();
    let last = answers.last().unwrap();
    assert!(
        last.action == "handoff" && last.next_step == "apply" && last.rescan,
        "{last:?}"
    );
    assert!(e.read("ledger.md").contains("## Handoff"));
    assert!(e.state().await.closed);
    assert_eq!(e.answer(pick("D03", "A")).await.0, 409);
    // A second close adds a new entry.
    let (code, _) = e.post(&close, json!({"next_step": "ledger-only"})).await;
    assert_eq!((code, e.entries()), (200, 3));
}

#[tokio::test]
async fn test_write_failure_keeps_state() {
    let e = env("cascade").await;
    e.answer(pick("D01", "A")).await;
    let before = (e.read("answers.jsonl"), e.read("ledger.md"));
    // A directory in place of the temp file makes the ledger write fail.
    let tmp = e.session_dir().join("ledger.md.tmp");
    fs::create_dir(&tmp).unwrap();
    let (code, _, raw) = e.answer(pick("D02", "B")).await;
    assert!(code == 500 && raw.contains("ledger write failed"), "{raw}");
    assert_eq!((e.read("answers.jsonl"), e.read("ledger.md")), before);
    let s = e.state().await;
    assert_eq!((item(&s, "D02").state, s.done), (State::Pending, 1));
    // After the fault clears, the same request works.
    fs::remove_dir(&tmp).unwrap();
    assert_eq!(e.answer(pick("D02", "B")).await.0, 200);
}

#[tokio::test]
async fn test_answer_log_failure() {
    if nix::unistd::geteuid().is_root() {
        return; // root ignores file modes
    }
    let e = env("cascade").await;
    let log = e.session_dir().join("answers.jsonl");
    fs::set_permissions(&log, fs::Permissions::from_mode(0o400)).unwrap();
    let (code, _, raw) = e.answer(pick("D02", "B")).await;
    assert_eq!(code, 500, "{raw}");
    assert!(!e.session_dir().join("ledger.md.tmp").exists());
    assert_eq!(e.state().await.done, 0);
}

#[tokio::test]
async fn test_chat_endpoint() {
    let e = env("cascade").await;
    let chat = e.api("/chat/D01");
    let (code, body) = e.get(&chat).await;
    assert_eq!((code, body.trim()), (200, "[]"));
    e.chat("D01", 1, "user", "why?", "2026-12-21T14:00:00Z");
    let (code, body) = e.get(&chat).await;
    assert!(code == 200 && body.contains("why?"), "{body}");
    let (code, _) = e.get(&e.api("/chat/bad%20id")).await;
    assert!(code == 400 || code == 404, "bad decision id: {code}");
    let e = env("cascade").await;
    e.chat("D02", 1, "user", "q", "2026-12-21T14:00:00Z");
    assert_eq!(e.state().await.chats["D02"], 1);
}

/// A second server on the same store. It stands for a new process after a kill.
async fn reopen(e: Env) -> Env {
    let Env { id, token, dir, .. } = e;
    let store = Store::new(dir.path()).unwrap();
    serve_store(store, dir, id, token, 59).await
}

// A kill in the middle of a write leaves a partial line. Resume must keep every full answer
// and chat.
#[tokio::test]
async fn test_resume_after_crash() {
    let e = env("cascade").await;
    for (d, o) in [("D01", "A"), ("D02", "B")] {
        let (code, _, raw) = e.answer(pick(d, o)).await;
        assert_eq!(code, 200, "{raw}");
    }
    e.chat("D01", 1, "user", "why?", "2026-12-21T14:00:00Z");
    e.chat("D01", 1, "ai", "Because.", "2026-12-21T14:00:05Z");
    let before = e.state().await;
    let names = ["answers.jsonl", "chat/D01.jsonl"];
    for name in names {
        let mut f = OpenOptions::new()
            .append(true)
            .open(e.session_dir().join(name))
            .unwrap();
        f.write_all(br#"{"seq":3,"decision":"D0"#).unwrap();
    }

    let n = reopen(e).await;
    let after = n.state().await;
    assert_eq!(after.done, before.done);
    let answers = |s: &StateView| -> Vec<(State, String)> {
        s.items
            .iter()
            .map(|i| (i.state, i.answer.clone()))
            .collect()
    };
    assert_eq!(answers(&after), answers(&before));
    let (code, body) = n.get(&n.api("/chat/D01")).await;
    assert!(
        code == 200 && body.contains("why?") && body.contains("Because."),
        "{body}"
    );
    for name in names {
        let text = n.read(name);
        assert!(
            !text.contains(r#""seq":3"#) && text.ends_with('\n'),
            "{name} keeps the partial line: {text:?}"
        );
    }
    // The next write goes on at the right seq.
    let (code, r, raw) = n.answer(pick("D03", "A")).await;
    assert!(code == 200 && r.seq == 3, "{raw}");
}

// A closed session still loads, and it refuses new answers.
#[tokio::test]
async fn test_resume_closed_is_read_only() {
    let e = env("cascade").await;
    e.answer(pick("D01", "A")).await;
    let (code, _) = e
        .post(&e.api("/close"), json!({"next_step": "ledger-only"}))
        .await;
    assert_eq!(code, 200);
    let n = reopen(e).await;
    let s = n.state().await;
    assert!(s.closed && s.done > 0);
    assert_eq!(n.answer(pick("D02", "A")).await.0, 409);
}
