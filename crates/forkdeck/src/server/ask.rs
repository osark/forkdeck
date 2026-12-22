//! Ask AI: one question in one session at a time.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::Utc;
use forkdeck_core::api::{AiDelta, AiDone, AiError, AiStart, AskReq, AskResp};
use forkdeck_core::model::{ChatEntry, Decision};
use forkdeck_core::{reply_check, timefmt};
use tokio::sync::mpsc;
use tokio::time::{Instant, timeout_at};

use super::http::{ApiError, Reply, bad, conflict, json, read_body, session};
use super::{Server, Sess, lock};
use crate::ai::{Event, Request, prompt};

fn unavailable(reason: &str) -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        format!("AI is not available: {reason}"),
    )
}

fn now(server: &Server) -> String {
    timefmt::rfc3339_utc((server.now)().with_timezone(&Utc))
}

/// A line that the store refuses does not go to memory.
fn append_chat(server: &Server, id: &str, sess: &Mutex<Sess>, decision: &str, e: ChatEntry) {
    if server.store.append_chat(id, decision, &e).is_err() {
        return;
    }
    let mut sess = lock(sess);
    sess.chats.entry(decision.to_string()).or_default().push(e);
}

/// `POST /api/s/{id}/ask`
pub(super) async fn ask(
    State(server): State<Arc<Server>>,
    Path(id): Path<String>,
    body: Result<Bytes, BytesRejection>,
) -> Reply {
    let sess = session(&server, &id)?;
    let req: AskReq = read_body(body)?;
    let (decision, question, turn, resume_id, source) = {
        let mut sess = lock(&sess);
        let decision = sess
            .s
            .decisions
            .iter()
            .rfind(|d| d.id == req.decision)
            .cloned()
            .ok_or_else(|| bad(format!("unknown decision {}", req.decision)))?;
        let question = prompt::question(&decision, &req.quick, &req.option, &req.term, &req.text)
            .map_err(|e| bad(format!("{}: {e}", req.decision)))?;
        server.ai_error().map_err(|e| unavailable(&e))?;
        if sess.asking {
            return Err(conflict("a question already runs in this session"));
        }
        sess.asking = true;
        let (mut turn, mut resume, mut mode) = (1, String::new(), String::new());
        for c in sess.chats.get(&decision.id).into_iter().flatten() {
            if c.turn >= turn {
                turn = c.turn + 1;
            }
            if c.role == "meta" && !c.ai_session.is_empty() {
                (resume, mode) = (c.ai_session.clone(), c.mode.clone());
            }
        }
        let source = (mode != "card-only")
            .then(|| sess.s.source.clone())
            .flatten();
        (decision, question, turn, resume, source)
    };

    let deadline = Instant::now() + server.ask_timeout;
    let started = match &server.ai {
        Some(ai) => ai.ask(Request {
            session_dir: server.store.dir(&id),
            decision: decision.clone(),
            question: question.clone(),
            resume_id,
            source,
        }),
        None => Err("no AI backend".into()),
    };
    let events = started.map_err(|e| {
        lock(&sess).asking = false;
        unavailable(&e)
    })?;
    let line = ChatEntry {
        turn,
        role: "user".into(),
        at: now(&server),
        quick: req.quick,
        term: req.term,
        text: question,
        ..ChatEntry::default()
    };
    append_chat(&server, &id, &sess, &decision.id, line);
    tokio::spawn(consume(server, id, sess, decision, turn, events, deadline));
    Ok(json(StatusCode::ACCEPTED, &AskResp { turn }))
}

/// Reads the events of one reply, saves the chat lines, and publishes the stream.
/// A return drops `events`, which stops the backend.
async fn consume(
    server: Arc<Server>,
    id: String,
    sess: Arc<Mutex<Sess>>,
    d: Decision,
    turn: i64,
    mut events: mpsc::Receiver<Event>,
    deadline: Instant,
) {
    let entry = |role: &str| ChatEntry {
        turn,
        role: role.into(),
        at: now(&server),
        ..ChatEntry::default()
    };
    let append = |e| append_chat(&server, &id, &sess, &d.id, e);
    let finish = || lock(&sess).asking = false;
    let timeout = || format!("timeout after {}", timefmt::duration(server.ask_timeout));
    let mut reply = String::new();
    let error = loop {
        match timeout_at(deadline, events.recv()).await {
            Err(_) => break timeout(),
            Ok(None) if Instant::now() >= deadline => break timeout(),
            Ok(None) => break "the AI ended with no reply".into(),
            Ok(Some(Event::Start { session_id, mode })) => {
                append(ChatEntry {
                    ai_session: session_id,
                    mode: mode.clone(),
                    ..entry("meta")
                });
                let data = AiStart {
                    decision: d.id.clone(),
                    mode,
                    turn,
                };
                server.hub.publish(&id, "ai.start", &data);
            }
            Ok(Some(Event::Delta(text))) => {
                reply += &text;
                server.hub.publish(&id, "ai.delta", &AiDelta { text, turn });
            }
            Ok(Some(Event::Done(text))) => {
                let text = if text.is_empty() { reply } else { text };
                let flag = reply_check::check(&text, &d.options);
                append(ChatEntry {
                    text,
                    flag: flag.clone(),
                    ..entry("ai")
                });
                finish();
                server.hub.publish(&id, "ai.done", &AiDone { flag, turn });
                return;
            }
            Ok(Some(Event::Error(error))) => break error,
        }
    };
    append(ChatEntry {
        text: reply,
        error: error.clone(),
        ..entry("ai")
    });
    // Clear the busy flag before the page reads the state again.
    finish();
    server
        .hub
        .publish(&id, "ai.error", &AiError { error, turn });
}
