//! A server on 127.0.0.1:0 with one session, and a small HTTP client.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, FixedOffset, TimeZone, Utc};
use forkdeck_core::model::Session;
use forkdeck_core::validate::parse;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::{Server, auth, http};
use crate::ai::Backend;
use crate::store::Store;

pub struct Env {
    pub server: Arc<Server>,
    pub addr: String,
    pub id: String,
    pub token: String,
    pub dir: TempDir,
}

pub fn load_input(name: &str) -> Session {
    let path = format!("{}/../../testdata/{name}.json", env!("CARGO_MANIFEST_DIR"));
    parse(&std::fs::read(path).unwrap()).unwrap()
}

fn create(fixture: &str) -> (Store, TempDir, String, String) {
    let dir = TempDir::new().unwrap();
    let store = Store::new(dir.path()).unwrap();
    let now = Utc.with_ymd_and_hms(2026, 12, 21, 14, 2, 0).unwrap();
    let (id, token) = store.create(&load_input(fixture), now).unwrap();
    (store, dir, id, token)
}

fn at(minute: u32) -> Box<dyn Fn() -> DateTime<FixedOffset> + Send + Sync> {
    let at = Utc
        .with_ymd_and_hms(2026, 12, 21, 14, minute, 0)
        .unwrap()
        .fixed_offset();
    Box::new(move || at)
}

pub async fn env(fixture: &str) -> Env {
    let (store, dir, id, token) = create(fixture);
    serve_store(store, dir, id, token, 5).await
}

/// A server with this AI backend.
pub async fn env_ai(fixture: &str, ai: Option<Box<dyn Backend>>, timeout: Duration) -> Env {
    let (store, dir, id, token) = create(fixture);
    let server = Server::build(store, "test", at(5), ai, timeout);
    listen(server, dir, id, token).await
}

/// A server on the store. Its clock stands at 14:`minute`.
pub async fn serve_store(
    store: Store,
    dir: TempDir,
    id: String,
    token: String,
    minute: u32,
) -> Env {
    listen(
        Server::with_clock(store, "test", at(minute)),
        dir,
        id,
        token,
    )
    .await
}

async fn listen(server: Arc<Server>, dir: TempDir, id: String, token: String) -> Env {
    let listener = auth::listen_loopback().await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    server.set_addr(&addr);
    let app = http::router(server.clone());
    tokio::spawn(async move { axum::serve(listener, app).await });
    Env {
        server,
        addr,
        id,
        token,
        dir,
    }
}

impl Env {
    pub fn api(&self, suffix: &str) -> String {
        format!("/api/s/{}{suffix}", self.id)
    }

    /// The headers of a correct request.
    pub fn headers(&self, method: &str) -> Vec<(String, String)> {
        let mut h = vec![
            ("Host".into(), self.addr.clone()),
            ("Authorization".into(), format!("Bearer {}", self.token)),
        ];
        if method == "POST" {
            h.push(("Origin".into(), format!("http://{}", self.addr)));
            h.push(("Content-Type".into(), "application/json".into()));
        }
        h
    }

    pub async fn send(
        &self,
        method: &str,
        path: &str,
        headers: &[(String, String)],
        body: &str,
    ) -> TcpStream {
        let mut req = format!(
            "{method} {path} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (name, value) in headers {
            req += &format!("{name}: {value}\r\n");
        }
        req += "\r\n";
        req += body;
        let mut conn = TcpStream::connect(&self.addr).await.unwrap();
        conn.write_all(req.as_bytes()).await.unwrap();
        conn
    }

    /// Returns the status, the header block in lower case, and the body.
    pub async fn call(
        &self,
        method: &str,
        path: &str,
        headers: &[(String, String)],
        body: &str,
    ) -> (u16, String, String) {
        let mut conn = self.send(method, path, headers, body).await;
        let mut out = Vec::new();
        // The server can reset the connection after it refuses a large body.
        let _ = conn.read_to_end(&mut out).await;
        let out = String::from_utf8(out).unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        let status = head[9..12].parse().unwrap();
        (status, head.to_ascii_lowercase(), body.to_string())
    }
}
