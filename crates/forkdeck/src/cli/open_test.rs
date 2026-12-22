use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::rig_test::{Rig, first_line, input};
use super::{EXIT_INVALID, EXIT_NOT_FOUND, EXIT_SERVER, EXIT_USAGE};

fn mode(path: &std::path::Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn is_id(s: &str) -> bool {
    s.len() == 18 && s.as_bytes()[8] == b'-' && s.as_bytes()[13] == b'-'
}

#[test]
fn test_open_valid_prints_id() {
    let mut r = Rig::new();
    assert_eq!(r.open(&["--input", &input("phase1")]), 0, "{}", r.errb());
    let out = r.out();
    let lines: Vec<&str> = out.trim().lines().collect();
    assert!(is_id(lines[0]), "{out}");
    assert!(lines[1].starts_with("opened an app window: fake-browser"));
    assert!(!out.contains("http://") && !out.contains('#'), "URL leaked");
    let urls = r.seen.urls.borrow();
    assert_eq!(urls.len(), 1);
    assert!(urls[0].contains(&format!("/s/{}#", lines[0])));
    let dir = r.dir.path().join("sessions").join(lines[0]);
    for file in ["session.json", "token", "answers.jsonl", "ledger.md"] {
        assert_eq!(mode(&dir.join(file)), 0o600, "{file}");
    }
    assert_eq!(mode(&dir), 0o700);
}

#[test]
fn test_open_json() {
    let mut r = Rig::new();
    let code = r.open(&["--input", &input("minimal"), "--json"]);
    assert_eq!(code, 0, "{}", r.errb());
    let got: Value = serde_json::from_str(&r.out()).unwrap();
    assert!(is_id(got["id"].as_str().unwrap()));
    assert_eq!(got["window"], "app");
    assert_eq!(got["browser"], "fake-browser");
    assert!(got["warnings"].is_array());
    assert!(!r.out().contains("127.0.0.1"), "URL leaked");
}

#[test]
fn test_open_window_none_prints_url() {
    let mut r = Rig::new();
    let code = r.open(&["--input", &input("minimal"), "--window", "none"]);
    assert_eq!(code, 0, "{}", r.errb());
    assert!(r.out().contains("http://127.0.0.1:"), "{}", r.out());
}

#[test]
fn test_open_second_never_overwrites() {
    let mut r = Rig::new();
    let args = ["--input", &input("minimal"), "--window", "none"];
    r.open(&args);
    let a = first_line(&r.out());
    r.open(&args);
    assert_ne!(a, first_line(&r.out()));
    assert_eq!(r.session_count(), 2);
    assert_eq!(r.spawns.get(), 1);
}

#[test]
fn test_open_invalid_names_every_error() {
    let mut r = Rig::new();
    let code = r.open(&["--input", &input("invalid/many-errors")]);
    assert_eq!(code, EXIT_INVALID);
    let path = input("invalid/many-errors").replace(".json", ".errors.txt");
    for line in fs::read_to_string(path).unwrap().trim().lines() {
        assert!(r.errb().contains(line), "stderr lacks {line}: {}", r.errb());
    }
    assert_eq!(r.session_count(), 0);
    assert_eq!(r.spawns.get(), 0);
    assert!(r.seen.urls.borrow().is_empty() && r.out().is_empty());
}

#[test]
fn test_open_missing_file() {
    let mut r = Rig::new();
    assert_eq!(r.open(&["--input", "/nonexistent/x.json"]), EXIT_INVALID);
}

#[test]
fn test_open_usage() {
    let mut r = Rig::new();
    let minimal = input("minimal");
    for args in [
        &[][..],
        &["--bogus"],
        &["--input", &minimal, "--window", "popup"],
        &["--input", &minimal, "--resume", "x"],
    ] {
        assert_eq!(r.open(args), EXIT_USAGE, "{args:?}");
    }
}

#[test]
fn test_open_resume() {
    let mut r = Rig::new();
    r.open(&["--input", &input("minimal"), "--window", "none"]);
    let id = first_line(&r.out());
    assert_eq!(r.open(&["--resume", &id, "--json"]), 0, "{}", r.errb());
    let code = r.open(&["--resume", "20200101-0000-aaaa"]);
    assert_eq!(code, EXIT_NOT_FOUND);
    assert_eq!(r.session_count(), 1);
}

#[test]
fn test_open_server_does_not_start() {
    let mut r = Rig::new();
    r.env.spawn = Box::new(|| Err(io::ErrorKind::PermissionDenied.into()));
    assert_eq!(r.open(&["--input", &input("minimal")]), EXIT_SERVER);
}

#[test]
fn test_open_window_failure_still_succeeds() {
    let mut r = Rig::new();
    r.seen.fail.set(true);
    let code = r.open(&["--input", &input("minimal")]);
    assert_eq!(code, 0, "{}", r.errb());
    assert!(r.out().contains("http://127.0.0.1:"), "{}", r.out());
}

#[test]
fn test_open_mask_warning() {
    let mut r = Rig::new();
    let home = std::env::var("HOME").unwrap();
    let mut doc: Value = serde_json::from_slice(&fs::read(input("minimal")).unwrap()).unwrap();
    doc["title"] = json!(format!("Notes in {home}/secret"));
    let tmp = TempDir::new().unwrap();
    let file = tmp.path().join("in.json");
    fs::write(&file, doc.to_string()).unwrap();
    let code = r.open(&["--input", file.to_str().unwrap(), "--window", "none"]);
    assert_eq!(code, 0, "{}", r.errb());
    assert!(r.out().contains("warning: session.title"), "{}", r.out());
    assert!(!r.out().contains(&home), "home path leaked");
}

#[test]
fn test_open_native_warning() {
    let mut r = Rig::new();
    r.seen.no_native.set(true);
    let code = r.open(&["--input", &input("minimal"), "--json"]);
    assert_eq!(code, 0, "{}", r.errb());
    let got: Value = serde_json::from_str(&r.out()).unwrap();
    assert_eq!(got["warnings"], json!(["no native window: test"]));
    let code = r.open(&["--input", &input("minimal")]);
    assert_eq!(code, 0, "{}", r.errb());
    let line = "warning: no native window: test\n";
    assert!(r.out().ends_with(line), "{}", r.out());
}
