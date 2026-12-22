//! UI logic with no DOM (research.md R8). `cargo test` runs it on the host.

pub mod cascade_view;
pub mod chat;
pub mod events;
pub mod glossary;
pub mod keys;
pub mod options;
pub mod rail;
pub mod status;
// The full string list of the app (FR-041). The page does not show all of it.
#[allow(dead_code)]
pub mod text;

#[cfg(test)]
mod cascade_view_test;
#[cfg(test)]
mod chat_test;
#[cfg(test)]
mod contrast_test;
#[cfg(test)]
mod events_test;
#[cfg(test)]
mod glossary_test;
#[cfg(test)]
mod keys_test;
#[cfg(test)]
mod options_test;
#[cfg(test)]
mod rail_test;
#[cfg(test)]
mod status_test;
