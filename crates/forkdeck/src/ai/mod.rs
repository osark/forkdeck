//! Ask AI: the backend trait, the prompt text, and the `claude` backend.

pub mod backend;
pub mod claude;
pub mod prompt;

pub use backend::{Backend, Event, Request};
pub use claude::ClaudeBackend;

#[cfg(test)]
mod claude_test;
#[cfg(test)]
mod prompt_test;
