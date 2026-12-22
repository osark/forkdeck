//! The HTTP API: the routes, the handlers, and the writes of a session.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use chrono::SecondsFormat;
use forkdeck_core::api::{
    AiInfo, AnswerReq, AnswerResp, CloseReq, ErrorBody, Seq, SessionInfo, StateView,
};
use forkdeck_core::cascade::{self, ItemState};
use forkdeck_core::goquote::quote;
use forkdeck_core::model::Answer;
use forkdeck_core::{ledger, stored};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{Server, Sess, ask, assets, auth, events, lock};
use crate::store;

/// The full router, with the access rules in front.
pub fn router(server: Arc<Server>) -> Router {
    Router::new()
        .route("/s/{id}", get(assets::index))
        .route("/assets/{file}", get(assets::asset))
        .route("/favicon.svg", get(assets::favicon))
        .route("/empty", get(assets::empty))
        .route("/api/s/{id}/state", get(state))
        .route("/api/s/{id}/answers", post(answers))
        .route("/api/s/{id}/implied/accept-all", post(accept_all))
        .route("/api/s/{id}/close", post(close))
        .route("/api/s/{id}/ask", post(ask::ask))
        .route("/api/s/{id}/chat/{decision}", get(chat))
        .route("/api/s/{id}/events", get(events::handle))
        .fallback(|| async { (StatusCode::NOT_FOUND, "404 page not found\n") })
        .layer(from_fn_with_state(server.clone(), auth::guard))
        .with_state(server)
}

pub(super) fn json(code: StatusCode, body: &impl Serialize) -> Response {
    match stored::line(body) {
        Ok(data) => (code, [(header::CONTENT_TYPE, "application/json")], data).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// An error with an HTTP status.
pub(super) struct ApiError {
    code: StatusCode,
    body: ErrorBody,
}

impl ApiError {
    pub(super) fn new(code: StatusCode, message: impl Into<String>) -> ApiError {
        ApiError {
            code,
            body: ErrorBody {
                error: message.into(),
                irreversible: Vec::new(),
            },
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        json(self.code, &self.body)
    }
}

pub(super) fn bad(message: impl Into<String>) -> ApiError {
    ApiError::new(StatusCode::BAD_REQUEST, message)
}

pub(super) fn conflict(message: impl Into<String>) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, message)
}

fn internal(message: impl Into<String>) -> ApiError {
    ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, message)
}

pub(super) type Reply = Result<Response, ApiError>;

pub(super) fn session(server: &Server, id: &str) -> Result<Arc<std::sync::Mutex<Sess>>, ApiError> {
    server
        .load(id)
        .map_err(|_| ApiError::new(StatusCode::NOT_FOUND, "session not found"))
}

/// The first JSON value of the body, as the Go decoder reads it. An empty body and `null`
/// give the default.
pub(super) fn read_body<T: Default + DeserializeOwned>(
    body: Result<Bytes, BytesRejection>,
) -> Result<T, ApiError> {
    let body = body.map_err(|e| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "body too large")
        } else {
            bad(format!("bad JSON: {e}"))
        }
    })?;
    let bad_json = |e: serde_json::Error| bad(format!("bad JSON: {e}"));
    let first = serde_json::Deserializer::from_slice(&body)
        .into_iter::<Value>()
        .next();
    match first.transpose().map_err(bad_json)? {
        None | Some(Value::Null) => Ok(T::default()),
        Some(v @ Value::Object(_)) => serde_json::from_value(v).map_err(bad_json),
        // serde would read an array as the fields in order.
        Some(_) => Err(bad("bad JSON: not an object")),
    }
}

fn closed(sess: &Sess) -> bool {
    sess.answers.iter().any(|a| a.action == "handoff")
}

/// The state from the derived items.
fn view(server: &Server, id: &str, sess: &Sess, items: Vec<ItemState>) -> StateView {
    let mode = match sess.s.mode.as_str() {
        "" => "triage",
        mode => mode,
    };
    let source_mode = if sess.s.source.is_some() {
        "fork"
    } else {
        "card-only"
    };
    let mut counts = BTreeMap::new();
    for item in &items {
        *counts.entry(item.state.as_str().to_string()).or_insert(0) += 1;
    }
    let count = cascade::count(&items);
    StateView {
        session: SessionInfo {
            id: id.to_string(),
            title: sess.s.title.clone(),
            mode: mode.to_string(),
            source_mode: source_mode.to_string(),
            ledger_path: sess.ledger.to_string_lossy().into_owned(),
        },
        decisions: sess.s.decisions.clone(),
        items,
        counts,
        done: count.done,
        left: count.left,
        chats: sess
            .chats
            .iter()
            .map(|(id, l)| (id.clone(), l.len()))
            .collect(),
        closed: closed(sess),
        ai: AiInfo {
            available: server.ai_available(),
            busy: sess.asking,
        },
    }
}

/// `GET /api/s/{id}/state`
async fn state(State(server): State<Arc<Server>>, Path(id): Path<String>) -> Reply {
    let sess = session(&server, &id)?;
    let sess = lock(&sess);
    let items = cascade::derive(&sess.s, &sess.answers);
    Ok(json(StatusCode::OK, &view(&server, &id, &sess, items)))
}

/// `GET /api/s/{id}/chat/{decision}`
async fn chat(
    State(server): State<Arc<Server>>,
    Path((id, decision)): Path<(String, String)>,
) -> Reply {
    let sess = session(&server, &id)?;
    let mut sess = lock(&sess);
    if !sess.s.decisions.iter().any(|d| d.id == decision) {
        return Err(bad(format!("unknown decision {decision}")));
    }
    let chat = server
        .store
        .load_chat(&id, &decision)
        .map_err(|e| internal(format!("chat read failed: {e}")))?;
    if !chat.is_empty() {
        sess.chats.insert(decision, chat.clone());
    }
    Ok(json(StatusCode::OK, &chat))
}

/// Turns one request into log entries.
fn entries(sess: &Sess, req: AnswerReq, items: &[ItemState]) -> Result<Vec<Answer>, ApiError> {
    use cascade::State::{Decided, Deferred, Implied};

    let unknown = || bad(format!("unknown decision {}", quote(&req.decision)));
    let item = items
        .iter()
        .find(|i| i.id == req.decision)
        .ok_or_else(unknown)?;
    let d = sess
        .s
        .decisions
        .iter()
        .find(|d| d.id == req.decision)
        .ok_or_else(unknown)?;
    let mut a = Answer {
        decision: req.decision.clone(),
        action: req.action.clone(),
        note: req.note,
        ..Answer::default()
    };
    match req.action.as_str() {
        "pick" => {
            if req.option.is_empty() {
                return Err(bad(format!("{}: option is required", d.id)));
            }
            let opt = d
                .options
                .iter()
                .rfind(|o| o.key == req.option)
                .ok_or_else(|| bad(format!("{}: unknown option {}", d.id, req.option)))?;
            if opt.reversibility == "one-way" {
                if req.confirm != req.option {
                    let mut e = conflict(format!(
                        "{}: option {} is one-way and needs confirm",
                        d.id, opt.key
                    ));
                    e.body.irreversible = opt.irreversible.clone();
                    return Err(e);
                }
                a.confirmed = true;
            }
            a.option = req.option;
        }
        "defer" => {
            if req.owner.is_empty() {
                return Err(bad(format!("{}: owner is required", d.id)));
            }
            (a.owner, a.blocks) = (req.owner, req.blocks);
        }
        "undo" => {
            if !matches!(item.state, Decided | Deferred) {
                return Err(conflict(format!("{}: nothing to undo", d.id)));
            }
        }
        "accept_implied" => {
            if item.state != Implied {
                return Err(conflict(format!("{}: no implied answer to accept", d.id)));
            }
            a.option = item.implied_option.clone();
            a.implied_by = item.implied_by[0].clone();
        }
        "reject_implied" => {
            if item.state != Implied {
                return Err(conflict(format!("{}: no implied answer to reject", d.id)));
            }
            return Ok(item
                .implied_by
                .iter()
                .map(|by| Answer {
                    implied_by: by.clone(),
                    ..a.clone()
                })
                .collect());
        }
        action => return Err(bad(format!("unknown action {}", quote(action)))),
    }
    Ok(vec![a])
}

fn write_private(path: &std::path::Path, data: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(data)
}

/// Writes entries. The ledger is rendered and written to a temp file first, so a ledger
/// failure changes nothing. Then each entry goes to answers.jsonl, then the ledger is renamed
/// into place. The caller sends the reply after `commit` returns.
fn commit(
    server: &Server,
    id: &str,
    sess: &mut Sess,
    mut entries: Vec<Answer>,
) -> Result<(), ApiError> {
    let at = (server.now)().to_rfc3339_opts(SecondsFormat::Secs, true);
    let mut cand = sess.answers.clone();
    for e in &mut entries {
        e.seq = cand.len() as i64 + 1;
        e.at = at.clone();
        cand.push(e.clone());
    }
    let dir = server.store.dir(id);
    let (tmp, done) = (dir.join("ledger.md.tmp"), dir.join("ledger.md"));
    let ledger_failed = |e: io::Error| internal(format!("ledger write failed: {e}"));
    write_private(&tmp, &ledger::render(&sess.s, &cand, &sess.chats)).map_err(ledger_failed)?;
    for e in entries {
        if let Err(e) = server.store.append_answer(id, e) {
            // The write error is the one to report.
            let _ = fs::remove_file(&tmp);
            // Keep memory equal to the log, whatever part of it was written.
            if let Ok(answers) = server.store.load_answers(id) {
                sess.answers = answers;
            }
            return Err(match e {
                store::Error::Io(e) if e.kind() == io::ErrorKind::StorageFull => {
                    ApiError::new(StatusCode::INSUFFICIENT_STORAGE, "disk full")
                }
                e => internal(format!("answer log write failed: {e}")),
            });
        }
    }
    sess.answers = cand;
    fs::rename(tmp, done).map_err(ledger_failed)
}

/// Runs one change under the session lock and replies.
fn write(
    server: &Server,
    id: &str,
    sess: &std::sync::Mutex<Sess>,
    build: impl FnOnce(&Sess, &[ItemState]) -> Result<Vec<Answer>, ApiError>,
) -> Reply {
    let resp = {
        let mut sess = lock(sess);
        if closed(&sess) {
            return Err(conflict("session is closed"));
        }
        let before = cascade::derive(&sess.s, &sess.answers);
        let entries = build(&sess, &before)?;
        if !entries.is_empty() {
            commit(server, id, &mut sess, entries)?;
        }
        let after = cascade::derive(&sess.s, &sess.answers);
        AnswerResp {
            seq: sess.answers.len() as i64,
            changes: cascade::changes(&before, &after),
            state: view(server, id, &sess, after),
        }
    };
    server.hub.publish(id, "state", &Seq { seq: resp.seq });
    Ok(json(StatusCode::OK, &resp))
}

/// `POST /api/s/{id}/answers`
async fn answers(
    State(server): State<Arc<Server>>,
    Path(id): Path<String>,
    body: Result<Bytes, BytesRejection>,
) -> Reply {
    let sess = session(&server, &id)?;
    let req: AnswerReq = read_body(body)?;
    write(&server, &id, &sess, |sess, items| entries(sess, req, items))
}

/// `POST /api/s/{id}/implied/accept-all`
async fn accept_all(State(server): State<Arc<Server>>, Path(id): Path<String>) -> Reply {
    let sess = session(&server, &id)?;
    write(&server, &id, &sess, |_, items| {
        Ok(items
            .iter()
            .filter(|i| i.state == cascade::State::Implied)
            .map(|i| Answer {
                decision: i.id.clone(),
                action: "accept_implied".into(),
                option: i.implied_option.clone(),
                implied_by: i.implied_by[0].clone(),
                ..Answer::default()
            })
            .collect())
    })
}

/// `POST /api/s/{id}/close`
async fn close(
    State(server): State<Arc<Server>>,
    Path(id): Path<String>,
    body: Result<Bytes, BytesRejection>,
) -> Reply {
    let sess = session(&server, &id)?;
    let req: CloseReq = read_body(body)?;
    if !matches!(req.next_step.as_str(), "apply" | "amender" | "ledger-only") {
        return Err(bad("next_step must be apply, amender, or ledger-only"));
    }
    let seq = {
        let mut sess = lock(&sess);
        let handoff = Answer {
            action: "handoff".into(),
            next_step: req.next_step,
            rescan: req.rescan,
            ..Answer::default()
        };
        commit(&server, &id, &mut sess, vec![handoff])?;
        Seq {
            seq: sess.answers.len() as i64,
        }
    };
    server.hub.publish(&id, "state", &seq);
    Ok(json(StatusCode::OK, &seq))
}
