//! An `Env` with a temporary data directory, a fake launcher, and a server in this
//! process. The rig of the Go CLI tests.

use std::cell::{Cell, RefCell};
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Duration;

use chrono::{DateTime, TimeZone, Utc};
use forkdeck_core::model::{Answer, Session};
use forkdeck_core::validate::parse;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::launcher::{Launcher, NONE, Opened};
use super::{Env, open};
use crate::server::serve::{Options, start};
use crate::store::Store;

#[derive(Clone, Default)]
pub struct Buf(Rc<RefCell<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What the fake launcher saw, and if it must fail.
#[derive(Default)]
pub struct Seen {
    pub urls: RefCell<Vec<String>>,
    pub fail: Cell<bool>,
    pub no_native: Cell<bool>,
}

struct Fake(Rc<Seen>);

impl Launcher for Fake {
    fn open(&self, url: &str, mode: &str, warnings: &mut Vec<String>) -> Result<Opened, String> {
        if self.0.no_native.get() {
            warnings.push("no native window: test".to_string());
        }
        self.0.urls.borrow_mut().push(url.to_string());
        if self.0.fail.get() {
            return Err("file does not exist".to_string());
        }
        let used = match mode {
            NONE => {
                return Ok(Opened {
                    used: NONE,
                    name: "",
                });
            }
            "tab" => "tab",
            _ => "app",
        };
        Ok(Opened {
            used,
            name: "fake-browser",
        })
    }
}

pub struct Rig {
    pub env: Env,
    out: Buf,
    errb: Buf,
    pub seen: Rc<Seen>,
    pub spawns: Rc<Cell<u32>>,
    pub dir: TempDir,
}

impl Rig {
    pub fn new() -> Rig {
        let dir = TempDir::new().unwrap();
        let (out, errb) = (Buf::default(), Buf::default());
        let seen = Rc::new(Seen::default());
        let spawns = Rc::new(Cell::new(0));
        let data_dir = dir.path().to_path_buf();
        let spawn = {
            let (data_dir, spawns) = (data_dir.clone(), spawns.clone());
            let runtime = Runtime::new().unwrap();
            // The servers must stop before the runtime, so they come first.
            let servers = (RefCell::new(Vec::new()), runtime);
            Box::new(move || {
                spawns.set(spawns.get() + 1);
                let options = Options {
                    data_dir: data_dir.clone(),
                    sock_path: None,
                    version: "test".to_string(),
                    idle_timeout: Duration::ZERO,
                };
                let running = servers
                    .1
                    .block_on(start(options))
                    .map_err(|e| io::Error::other(e.to_string()))?;
                servers.0.borrow_mut().push(running);
                Ok(())
            })
        };
        let env = Env {
            data_dir,
            launcher: Box::new(Fake(seen.clone())),
            spawn,
            wait: Duration::from_secs(3),
            out: Box::new(out.clone()),
            err: Box::new(errb.clone()),
        };
        Rig {
            env,
            out,
            errb,
            seen,
            spawns,
            dir,
        }
    }

    pub fn run(&mut self, command: fn(&mut Env, &[String]) -> u8, args: &[&str]) -> u8 {
        self.out.0.borrow_mut().clear();
        self.errb.0.borrow_mut().clear();
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        command(&mut self.env, &args)
    }

    pub fn open(&mut self, args: &[&str]) -> u8 {
        self.run(open::run, args)
    }

    /// Opens testdata/`name` and returns the ID.
    pub fn opened(&mut self, name: &str) -> String {
        let code = self.open(&["--input", &input(name)]);
        assert_eq!(code, 0, "{}", self.errb());
        first_line(&self.out())
    }

    pub fn out(&self) -> String {
        String::from_utf8(self.out.0.borrow().clone()).unwrap()
    }

    pub fn errb(&self) -> String {
        String::from_utf8(self.errb.0.borrow().clone()).unwrap()
    }

    pub fn store(&self) -> Store {
        Store::new(self.dir.path()).unwrap()
    }

    pub fn answer(&self, id: &str, answer: Answer) {
        self.store().append_answer(id, answer).unwrap();
    }

    pub fn session_count(&self) -> usize {
        std::fs::read_dir(self.dir.path().join("sessions")).map_or(0, Iterator::count)
    }
}

pub fn input(name: &str) -> String {
    format!("{}/../../testdata/{name}.json", env!("CARGO_MANIFEST_DIR"))
}

pub fn session(name: &str) -> Session {
    parse(&std::fs::read(input(name)).unwrap()).unwrap()
}

pub fn fixed_time(minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 21, 10, minute, 0).unwrap()
}

pub fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or_default().to_string()
}
