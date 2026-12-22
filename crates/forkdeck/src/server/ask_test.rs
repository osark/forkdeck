use std::sync::{Arc, Mutex};
use std::time::Duration;

use forkdeck_core::model::ChatEntry;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::events::Subscription;
use super::helper_test::{Env, env_ai};
use crate::ai::{Backend, Event, Request};

/// Replays canned events and records each request.
#[derive(Default, Clone)]
struct Fake {
    events: Vec<Event>,
    err: Option<String>,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Backend for Fake {
    fn ask(&self, req: Request) -> Result<mpsc::Receiver<Event>, String> {
        self.seen.lock().unwrap().push(req);
        self.available()?;
        let (tx, rx) = mpsc::channel(self.events.len() + 1);
        for e in &self.events {
            tx.try_send(e.clone()).unwrap();
        }
        Ok(rx)
    }

    fn available(&self) -> Result<(), String> {
        self.err.clone().map_or(Ok(()), Err)
    }
}

fn started() -> Event {
    Event::Start {
        session_id: "fork-1".into(),
        mode: "fork".into(),
    }
}

fn fake(events: Vec<Event>) -> Fake {
    Fake {
        events,
        ..Fake::default()
    }
}

fn ok_fake() -> Fake {
    fake(vec![
        started(),
        Event::Delta("Option A is cheap. ".into()),
        Event::Delta("The choice is yours.".into()),
        Event::Done("Option A is cheap. The choice is yours.".into()),
    ])
}

async fn env_with(backend: impl Backend + 'static) -> Env {
    env_ai("options4", Some(Box::new(backend)), Duration::from_secs(60)).await
}

async fn post(e: &Env, suffix: &str, body: Value) -> (u16, String) {
    let (code, _, body) = e
        .call(
            "POST",
            &e.api(suffix),
            &e.headers("POST"),
            &body.to_string(),
        )
        .await;
    (code, body)
}

async fn get(e: &Env, suffix: &str) -> String {
    let (code, _, body) = e.call("GET", &e.api(suffix), &e.headers("GET"), "").await;
    assert_eq!(code, 200, "{body}");
    body
}

fn watch(e: &Env) -> Subscription {
    e.server.hub.subscribe(&e.id)
}

async fn until(sub: &mut Subscription, name: &str) -> Value {
    let wait = async {
        loop {
            let e = sub.events.recv().await.unwrap();
            if e.name == name {
                return serde_json::from_str(&e.data).unwrap();
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(5), wait)
        .await
        .expect(name)
}

async fn chat_of(e: &Env, decision: &str) -> Vec<ChatEntry> {
    serde_json::from_str(&get(e, &format!("/chat/{decision}")).await).unwrap()
}

fn read(e: &Env, name: &str) -> String {
    std::fs::read_to_string(e.server.store.dir(&e.id).join(name)).unwrap()
}

fn explain() -> Value {
    json!({"decision": "D01", "quick": "explain"})
}

#[tokio::test]
async fn test_ask_saves_chat_and_streams() {
    let e = env_with(ok_fake()).await;
    let mut ev = watch(&e);
    let body = json!({"decision": "D01", "quick": "what_breaks"});
    let (code, body) = post(&e, "/ask", body).await;
    assert_eq!((code, body.as_str()), (202, "{\"turn\":1}\n"));
    until(&mut ev, "ai.start").await;
    let done = until(&mut ev, "ai.done").await;
    assert_eq!(done["flag"], Value::Null);
    let chat = chat_of(&e, "D01").await;
    let roles: Vec<_> = chat.iter().map(|c| c.role.as_str()).collect();
    assert_eq!(roles, ["user", "meta", "ai"]);
    assert!(chat.iter().all(|c| c.turn == 1), "{chat:?}");
    assert_eq!(chat[0].quick, "what_breaks");
    assert_eq!(
        (chat[1].ai_session.as_str(), chat[1].mode.as_str()),
        ("fork-1", "fork")
    );
    assert_eq!(chat[2].text, "Option A is cheap. The choice is yours.");
    assert_eq!(chat[2].flag, None);
    assert!(read(&e, "chat/D01.jsonl").contains("\"ai_session\":\"fork-1\""));
}

#[tokio::test]
async fn test_ask_saves_flag_with_reply() {
    let reply = "I recommend option A. The choice is yours.";
    let e = env_with(fake(vec![started(), Event::Done(reply.into())])).await;
    let mut ev = watch(&e);
    post(
        &e,
        "/ask",
        json!({"decision": "D01", "text": "Which is best?"}),
    )
    .await;
    let done = until(&mut ev, "ai.done").await;
    assert_eq!(done["flag"]["kind"], "pick");
    let flag = chat_of(&e, "D01").await.pop().unwrap().flag.unwrap();
    assert!(
        flag.kind == "pick" && flag.matched.contains("recommend"),
        "{flag:?}"
    );
}

#[tokio::test]
async fn test_ask_ai_not_available() {
    let missing = Fake {
        err: Some("claude not found".into()),
        ..Fake::default()
    };
    let backends: [Option<Box<dyn Backend>>; 2] = [None, Some(Box::new(missing))];
    for backend in backends {
        let e = env_ai("options4", backend, Duration::from_secs(60)).await;
        let (code, body) = post(&e, "/ask", explain()).await;
        assert!(
            code == 503 && body.contains("AI is not available"),
            "{code} {body}"
        );
        // Answers still work.
        let pick = json!({"decision": "D01", "action": "pick", "option": "A"});
        assert_eq!(post(&e, "/answers", pick).await.0, 200);
        assert!(
            get(&e, "/state")
                .await
                .contains("\"ai\":{\"available\":false")
        );
    }
}

#[tokio::test]
async fn test_ask_bad_requests() {
    let e = env_with(ok_fake()).await;
    for body in [
        json!({"decision": "D99", "quick": "explain"}),
        json!({"decision": "D01"}),
        json!({"decision": "D01", "quick": "nope"}),
        json!({"decision": "D01", "quick": "what_if"}),
    ] {
        let (code, reply) = post(&e, "/ask", body.clone()).await;
        assert_eq!(code, 400, "{body}: {reply}");
    }
}

/// Holds the reply until the test releases it.
#[derive(Default, Clone)]
struct Blocking {
    senders: Arc<Mutex<Vec<mpsc::Sender<Event>>>>,
}

impl Backend for Blocking {
    fn ask(&self, _: Request) -> Result<mpsc::Receiver<Event>, String> {
        let (tx, rx) = mpsc::channel(2);
        self.senders.lock().unwrap().push(tx);
        Ok(rx)
    }
}

#[tokio::test]
async fn test_ask_second_question_while_busy_gets_409() {
    let backend = Blocking::default();
    let e = env_with(backend.clone()).await;
    let mut ev = watch(&e);
    assert_eq!(post(&e, "/ask", explain()).await.0, 202);
    assert_eq!(post(&e, "/ask", explain()).await.0, 409);
    assert!(get(&e, "/state").await.contains("\"busy\":true"));
    let done = Event::Done("ok. The choice is yours.".into());
    backend.senders.lock().unwrap()[0].try_send(done).unwrap();
    until(&mut ev, "ai.done").await;
    assert_eq!(post(&e, "/ask", explain()).await.0, 202);
}

#[tokio::test]
async fn ask_timeout_stops_the_backend() {
    let backend = Blocking::default();
    let e = env_ai(
        "options4",
        Some(Box::new(backend.clone())),
        Duration::from_millis(100),
    )
    .await;
    let mut ev = watch(&e);
    assert_eq!(post(&e, "/ask", explain()).await.0, 202);
    let error = until(&mut ev, "ai.error").await;
    assert_eq!(error["error"], "timeout after 100ms");
    assert!(backend.senders.lock().unwrap()[0].is_closed());
    assert!(get(&e, "/state").await.contains("\"busy\":false"));
}

#[tokio::test]
async fn test_ask_backend_error_keeps_answers() {
    let e = env_with(fake(vec![started(), Event::Error("rate limit".into())])).await;
    let mut ev = watch(&e);
    let pick = json!({"decision": "D01", "action": "pick", "option": "A"});
    assert_eq!(post(&e, "/answers", pick).await.0, 200);
    let before = read(&e, "answers.jsonl");
    post(&e, "/ask", explain()).await;
    assert_eq!(until(&mut ev, "ai.error").await["error"], "rate limit");
    let last = chat_of(&e, "D01").await.pop().unwrap();
    assert_eq!(
        (last.role.as_str(), last.error.as_str()),
        ("ai", "rate limit")
    );
    assert_eq!(read(&e, "answers.jsonl"), before);
}

#[tokio::test]
async fn test_ask_later_turn_resumes() {
    let backend = ok_fake();
    let e = env_with(backend.clone()).await;
    let mut ev = watch(&e);
    post(&e, "/ask", explain()).await;
    until(&mut ev, "ai.done").await;
    let (code, body) = post(&e, "/ask", json!({"decision": "D01", "text": "More?"})).await;
    assert_eq!(code, 202, "{body}");
    until(&mut ev, "ai.done").await;
    let seen = backend.seen.lock().unwrap().clone();
    let resumes: Vec<_> = seen.iter().map(|r| r.resume_id.as_str()).collect();
    assert_eq!(resumes, ["", "fork-1"]);
    let turns: Vec<_> = chat_of(&e, "D01").await.iter().map(|c| c.turn).collect();
    assert_eq!(turns, [1, 1, 1, 2, 2, 2]);
}
