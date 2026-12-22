//! Which screen shows, and why a call failed.

use super::events::ApiError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailKind {
    Auth,
    Missing,
    Network,
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Loading,
    Error,
    Empty,
    Ready,
}

/// `None` means that the call got no reply.
pub fn fail_kind(e: Option<&ApiError>) -> FailKind {
    match e.map(|e| e.status) {
        Some(401 | 403) => FailKind::Auth,
        Some(404) => FailKind::Missing,
        Some(_) => FailKind::Server,
        None => FailKind::Network,
    }
}

pub fn screen_of(loaded: bool, count: usize, fail: Option<FailKind>) -> Screen {
    match (loaded, count) {
        (false, _) if fail.is_some() => Screen::Error,
        (false, _) => Screen::Loading,
        (true, 0) => Screen::Empty,
        (true, _) => Screen::Ready,
    }
}

pub fn focus_command(id: &str) -> String {
    if id.is_empty() {
        "forkdeck list".to_string()
    } else {
        format!("forkdeck focus {id}")
    }
}
