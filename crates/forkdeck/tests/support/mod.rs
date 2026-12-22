//! The walk harness: one app with its own temporary directories, driven over HTTP.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;

pub fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// The files of `dir` with the extension `json`, sorted.
pub fn inputs(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files
}

pub fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}

/// The requests of one walk, `testdata/walks/<fixture>.jsonl`.
pub fn walk(fixture: &str) -> Vec<Value> {
    let path = testdata().join(format!("walks/{fixture}.jsonl"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// Replaces each date with `DATE`, and each time and its zone with `TIME`.
fn mask_times(text: &str) -> String {
    let fits = |s: &[u8], shape: &str| {
        s.len() >= shape.len()
            && shape.bytes().zip(s).all(|(p, &c)| match p {
                b'0' => c.is_ascii_digit(),
                _ => c == p,
            })
    };
    let b = text.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if fits(&b[i..], "0000-00-00") {
            out.extend_from_slice(b"DATE");
            i += 10;
        } else if fits(&b[i..], "00:00") {
            out.extend_from_slice(b"TIME");
            i += 5;
            if fits(&b[i..], ":00") {
                i += 3;
            }
            if fits(&b[i..], "+00:00") || fits(&b[i..], "-00:00") {
                i += 6;
            } else if fits(&b[i..], "Z") {
                i += 1;
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// One app under test, with a running `serve`.
pub struct App {
    bin: PathBuf,
    /// Home, data, and cache directory.
    dir: TempDir,
    server: Child,
    pub id: String,
    addr: String,
    token: String,
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

fn command(bin: &Path, dir: &Path) -> Command {
    let mut c = Command::new(bin);
    // No PATH: the app must not find a browser or `claude`.
    c.env_clear()
        .env("PATH", "/nonexistent")
        .env("HOME", dir)
        .env("FORKDECK_DATA_DIR", dir.join("data"))
        .env("XDG_CACHE_HOME", dir.join("cache"));
    if let Some(tz) = std::env::var_os("TZ") {
        c.env("TZ", tz);
    }
    c
}

impl App {
    /// Starts `serve`, then opens a session for `input`.
    pub fn start(bin: &Path, input: &Path) -> App {
        let dir = tempfile::tempdir().unwrap();
        let server = command(bin, dir.path())
            .arg("serve")
            .stdin(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
        let mut app = App {
            bin: bin.to_path_buf(),
            dir,
            server,
            id: String::new(),
            addr: String::new(),
            token: String::new(),
        };
        app.wait_for_socket();
        let (code, out) = app.run(&[
            "open",
            "--window",
            "none",
            "--json",
            "--input",
            input.to_str().unwrap(),
        ]);
        assert_eq!(code, Some(0), "open {}: {out}", input.display());
        let report: Value = serde_json::from_str(&out).unwrap();
        app.id = report["id"].as_str().unwrap().to_string();
        let url = report["url"].as_str().unwrap();
        let (addr, rest) = url
            .strip_prefix("http://")
            .unwrap()
            .split_once('/')
            .unwrap();
        app.addr = addr.to_string();
        app.token = rest.split_once('#').unwrap().1.to_string();
        app
    }

    fn wait_for_socket(&self) {
        let data = self.dir.path().join("data");
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if UnixStream::connect(data.join("forkdeck.sock")).is_ok() {
                return;
            }
            sleep(Duration::from_millis(10));
        }
        panic!("{}: serve did not start", self.bin.display());
    }

    /// Runs one command. It returns the exit code, and stdout then stderr.
    pub fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let out = command(&self.bin, self.dir.path())
            .args(args)
            .output()
            .unwrap();
        let mut text = String::from_utf8(out.stdout).unwrap();
        text.push_str(&String::from_utf8(out.stderr).unwrap());
        (out.status.code(), text)
    }

    /// Removes what differs from run to run: paths, the session ID, dates, and times.
    pub fn normalize(&self, text: &str) -> String {
        let dir = self.dir.path().to_string_lossy();
        let text = text.replace(dir.as_ref(), "DIR").replace(&self.id, "ID");
        mask_times(&text)
    }

    pub fn ledger(&self) -> String {
        let path = self.dir.path().join("data/sessions").join(&self.id);
        self.normalize(&fs::read_to_string(path.join("ledger.md")).unwrap())
    }

    /// Sends one request of a walk. It returns the status and the normalized body.
    pub fn send(&self, step: &Value) -> (u16, Value) {
        let method = step["method"].as_str().unwrap_or("POST");
        let body = match (step["raw"].as_str(), step.get("body")) {
            (Some(raw), _) => raw.to_string(),
            (None, Some(body)) => body.to_string(),
            (None, None) => String::new(),
        };
        let path = step["path"].as_str().unwrap();
        let mut conn = TcpStream::connect(&self.addr).unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let request = format!(
            "{method} /api/s/{}/{path} HTTP/1.0\r\nHost: {}\r\nOrigin: http://{}\r\n\
             Authorization: Bearer {}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.id,
            self.addr,
            self.addr,
            self.token,
            body.len()
        );
        conn.write_all(request.as_bytes()).unwrap();
        let mut reply = String::new();
        conn.read_to_string(&mut reply).unwrap();
        let (head, body) = reply.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        let body = self.normalize(body);
        let value = serde_json::from_str(&body).unwrap_or(Value::String(body));
        (status, value)
    }
}
