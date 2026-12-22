//! Rules of Forkdeck: data model, checks, and ledger. The CLI and the server share them.

pub mod api;
pub mod cascade;
mod fold;
pub mod ledger;
pub mod mask;
pub mod model;
pub mod quoted;
pub mod reply_check;
pub mod stored;
pub mod timefmt;
pub mod validate;

#[cfg(test)]
mod cascade_test;
#[cfg(test)]
mod ledger_test;
#[cfg(test)]
mod mask_test;
#[cfg(test)]
mod reply_check_test;
#[cfg(test)]
mod schema_test;
#[cfg(test)]
mod stored_test;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod validate_test;
