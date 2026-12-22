use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use super::helper_test::{Env, env};
use super::sock::{listen, serve};

async fn sock_env() -> (Env, TempDir, PathBuf) {
    let e = env("minimal").await;
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("d.sock");
    tokio::spawn(serve(e.server.clone(), listen(&path).unwrap()));
    (e, dir, path)
}

async fn call(path: &Path, line: &str) -> Value {
    let mut conn = UnixStream::connect(path).await.unwrap();
    conn.write_all(format!("{line}\n").as_bytes())
        .await
        .unwrap();
    let mut reply = String::new();
    BufReader::new(conn).read_line(&mut reply).await.unwrap();
    serde_json::from_str(&reply).unwrap_or_else(|e| panic!("{reply}: {e}"))
}

fn mode(path: &Path) -> u32 {
    path.metadata().unwrap().permissions().mode() & 0o777
}

#[tokio::test]
async fn test_socket_mode() {
    let (_e, dir, path) = sock_env().await;
    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(dir.path()), 0o700);
}

#[tokio::test]
async fn test_socket_ping() {
    let (e, _dir, path) = sock_env().await;
    let m = call(&path, r#"{"v":1,"cmd":"ping"}"#).await;
    let port: u16 = e.addr.rsplit_once(':').unwrap().1.parse().unwrap();
    assert_eq!(m["ok"], true);
    assert_eq!(m["data"]["version"], "test");
    assert_eq!(m["data"]["port"], port);
}

#[tokio::test]
async fn test_socket_register_and_focus() {
    let (e, _dir, path) = sock_env().await;
    let cmd = |c: &str| json!({"v":1,"cmd":c,"args":{"id":e.id}}).to_string();
    let want = format!("http://{}/s/{}#{}", e.addr, e.id, e.token);
    let m = call(&path, &cmd("register")).await;
    assert_eq!(m["data"]["url"], want.as_str(), "{m}");
    // No page listens yet.
    let m = call(&path, &cmd("focus")).await;
    assert_eq!(m["data"], json!({"listening": false, "url": want}));
    // With a subscriber, focus sends an event.
    let mut sub = e.server.hub.subscribe(&e.id);
    let m = call(&path, &cmd("focus")).await;
    assert_eq!(m["data"], json!({"listening": true}));
    assert_eq!(sub.events.try_recv().unwrap().name, "focus");
}

#[tokio::test]
async fn test_socket_errors() {
    let (_e, _dir, path) = sock_env().await;
    for (line, code) in [
        (r#"{"v":2,"cmd":"ping"}"#, "version"),
        (r#"{"v":1,"cmd":"nope"}"#, "unknown_cmd"),
        ("not json", "bad_request"),
        (
            r#"{"v":1,"cmd":"register","args":{"id":"20200101-0000-aaaa"}}"#,
            "not_found",
        ),
        (
            r#"{"v":1,"cmd":"register","args":{"id":"../x"}}"#,
            "bad_request",
        ),
        (r#"{"v":1,"cmd":"register"}"#, "bad_request"),
    ] {
        assert_eq!(call(&path, line).await["error"]["code"], code, "{line}");
    }
}

#[tokio::test]
async fn test_stale_socket_is_removed() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("d.sock");
    // A closed listener leaves a stale file.
    drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
    assert!(path.exists(), "no stale file");
    let live = listen(&path).expect("stale socket not replaced");
    // A live socket is not taken over.
    assert!(listen(&path).is_err(), "second listener took a live socket");
    drop(live);
}
