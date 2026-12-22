use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener as StdListener;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::sock::{Window, path, serve, url_port};
use crate::cli::client::call;
use crate::server::sock::listen;

const ID: &str = "20261221-1402-k3f9";

#[derive(Default)]
struct Fake(Mutex<Vec<String>>);

impl Window for Fake {
    fn raise(&self) -> Result<(), String> {
        self.0.lock().unwrap().push("raise".to_string());
        Ok(())
    }

    fn load(&self, url: &str) -> Result<(), String> {
        self.0.lock().unwrap().push(url.to_string());
        Ok(())
    }
}

#[test]
fn test_url_check() {
    let good = format!("http://127.0.0.1:38127/s/{ID}#token");
    assert_eq!(url_port(&good, ID), Some(38127));
    assert_eq!(url_port(&format!("http://127.0.0.1:1/s/{ID}"), ID), Some(1));
    for bad in [
        format!("https://127.0.0.1:1/s/{ID}"),
        format!("http://localhost:1/s/{ID}"),
        format!("http://127.0.0.1.example.com:1/s/{ID}"),
        format!("http://127.0.0.1:1@example.com/s/{ID}"),
        format!("http://127.0.0.1:+1/s/{ID}"),
        format!("http://127.0.0.1:99999/s/{ID}"),
        format!("http://127.0.0.1/s/{ID}"),
        format!("http://127.0.0.1:1/s/{ID}x"),
        format!("http://127.0.0.1:1/s/{ID}/.."),
        "http://127.0.0.1:1/s/other".to_string(),
    ] {
        assert_eq!(url_port(&bad, ID), None, "{bad}");
    }
}

#[test]
fn test_socket_commands() {
    let dir = TempDir::new().unwrap();
    let sock = path(dir.path(), ID);
    assert!(sock.ends_with(format!("window-{ID}.sock")));
    let fake = Arc::new(Fake::default());
    let runtime = Runtime::new().unwrap();
    let listener = runtime.block_on(async { listen(&sock) }).unwrap();
    let mode = std::fs::metadata(&sock).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    runtime.spawn(serve(fake.clone(), ID.to_string(), listener));

    let ok = |reply: Value| assert_eq!(reply["ok"], true, "{reply}");
    let code = |cmd, args| call(&sock, cmd, args).unwrap()["error"]["code"].clone();
    ok(call(&sock, "raise", json!({})).unwrap());
    let url = format!("http://127.0.0.1:1/s/{ID}#token");
    ok(call(&sock, "load", json!({"url": url})).unwrap());
    let other = json!({"url": "http://example.com/"});
    assert_eq!(code("load", other), "bad_request");
    assert_eq!(code("load", json!({})), "bad_request");
    assert_eq!(code("close", json!({})), "unknown_cmd");
    assert_eq!(*fake.0.lock().unwrap(), ["raise", &url, "raise"]);
}

#[test]
fn test_stale_socket_is_removed() {
    let dir = TempDir::new().unwrap();
    let sock = path(dir.path(), ID);
    drop(StdListener::bind(&sock).unwrap());
    assert!(sock.exists());
    let runtime = Runtime::new().unwrap();
    runtime.block_on(async { listen(&sock) }).unwrap();
}
