//! The loopback server and the socket.

pub mod ask;
pub mod assets;
pub mod auth;
pub mod events;
pub mod http;
pub mod listener;
pub mod serve;
pub mod sock;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use chrono::{DateTime, FixedOffset, Local};
use forkdeck_core::ledger::Chats;
use forkdeck_core::model::{Answer, Session};
use tokio::sync::watch;

use crate::ai::{Backend, ClaudeBackend};
use crate::store::{self, Store};

/// One loaded session.
pub struct Sess {
    pub s: Session,
    pub answers: Vec<Answer>,
    pub chats: Chats,
    pub ledger: PathBuf,
    /// One question runs at a time.
    pub asking: bool,
}

const ASK_TIMEOUT: Duration = Duration::from_secs(3 * 60);

/// The time of a new answer.
pub type Clock = Box<dyn Fn() -> DateTime<FixedOffset> + Send + Sync>;

pub struct Server {
    pub store: Store,
    pub version: String,
    pub now: Clock,
    pub hub: Arc<events::Hub>,
    /// `None` means that Ask AI does not run.
    ai: Option<Box<dyn Backend>>,
    ask_timeout: Duration,
    /// `true` stops the event streams.
    pub stop: watch::Sender<bool>,
    addr: Mutex<String>,
    sessions: Mutex<HashMap<String, Arc<Mutex<Sess>>>>,
    started: Instant,
    /// Milliseconds from `started` to the last request.
    active: AtomicU64,
}

/// A panic in one request must not stop the server.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Server {
    pub fn new(store: Store, version: impl Into<String>) -> Arc<Server> {
        let now = Box::new(|| Local::now().fixed_offset());
        let ai = Some(Box::new(ClaudeBackend::new()) as Box<dyn Backend>);
        Server::build(store, version, now, ai, ASK_TIMEOUT)
    }

    /// A server with a fixed clock and no AI backend.
    #[cfg(test)]
    pub fn with_clock(store: Store, version: impl Into<String>, now: Clock) -> Arc<Server> {
        Server::build(store, version, now, None, ASK_TIMEOUT)
    }

    pub fn build(
        store: Store,
        version: impl Into<String>,
        now: Clock,
        ai: Option<Box<dyn Backend>>,
        ask_timeout: Duration,
    ) -> Arc<Server> {
        Arc::new(Server {
            now,
            ai,
            ask_timeout,
            store,
            version: version.into(),
            hub: Arc::default(),
            stop: watch::Sender::new(false),
            addr: Mutex::default(),
            sessions: Mutex::default(),
            started: Instant::now(),
            active: AtomicU64::new(0),
        })
    }

    pub fn set_addr(&self, addr: impl Into<String>) {
        *lock(&self.addr) = addr.into();
    }

    pub fn addr(&self) -> String {
        lock(&self.addr).clone()
    }

    pub fn touch(&self) {
        let now = self.started.elapsed().as_millis() as u64;
        self.active.store(now, Ordering::Relaxed);
    }

    /// The time since the last request.
    pub fn idle(&self) -> Duration {
        let last = Duration::from_millis(self.active.load(Ordering::Relaxed));
        self.started.elapsed().saturating_sub(last)
    }

    /// The reason why Ask AI cannot run.
    pub(crate) fn ai_error(&self) -> Result<(), String> {
        match &self.ai {
            Some(ai) => ai.available(),
            None => Err("no AI backend".into()),
        }
    }

    pub fn ai_available(&self) -> bool {
        self.ai_error().is_ok()
    }

    /// The session in memory. The first call reads and repairs the files.
    pub fn load(&self, id: &str) -> store::Result<Arc<Mutex<Sess>>> {
        let mut sessions = lock(&self.sessions);
        if let Some(sess) = sessions.get(id) {
            return Ok(sess.clone());
        }
        let s = self.store.load_session(id)?;
        self.store.repair(id)?;
        let answers = self.store.load_answers(id)?;
        let mut chats = Chats::new();
        for d in &s.decisions {
            let c = self.store.load_chat(id, &d.id)?;
            if !c.is_empty() {
                chats.insert(d.id.clone(), c);
            }
        }
        let sess = Arc::new(Mutex::new(Sess {
            s,
            answers,
            chats,
            ledger: self.store.dir(id).join("ledger.md"),
            asking: false,
        }));
        sessions.insert(id.to_string(), sess.clone());
        Ok(sess)
    }
}

#[cfg(test)]
mod ask_test;
#[cfg(test)]
mod auth_test;
#[cfg(test)]
mod events_test;
#[cfg(test)]
mod helper_test;
#[cfg(test)]
mod http_test;
#[cfg(test)]
mod listener_test;
#[cfg(test)]
mod sock_test;
