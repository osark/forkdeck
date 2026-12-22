//! The AI backend interface. The server starts the AI only through it (FR-029).

use std::path::PathBuf;

use forkdeck_core::model::{Decision, Source};
use tokio::sync::mpsc;

/// One question about one decision.
#[derive(Debug, Clone)]
pub struct Request {
    /// `sessions/<id>`, for card-only mode.
    pub session_dir: PathBuf,
    pub decision: Decision,
    /// The final question text.
    pub question: String,
    /// The fork or card-only session ID of an earlier turn. Empty on the first turn.
    pub resume_id: String,
    /// `None` means card-only.
    pub source: Option<Source>,
}

/// One step of a reply.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// `session_id` is the ID to resume next time. `mode` is `fork` or `card-only`.
    Start {
        session_id: String,
        mode: String,
    },
    Delta(String),
    /// The full reply.
    Done(String),
    Error(String),
}

pub trait Backend: Send + Sync {
    /// Starts one question. The channel closes after `Done` or `Error`.
    /// A drop of the receiver kills the process group.
    fn ask(&self, req: Request) -> Result<mpsc::Receiver<Event>, String>;

    /// An error when the backend cannot run.
    fn available(&self) -> Result<(), String> {
        Ok(())
    }
}
