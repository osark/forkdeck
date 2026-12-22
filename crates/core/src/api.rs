//! The JSON bodies of the HTTP API and of the events. The server and the UI share them.
//! Go writes a map with sorted keys, so the fields of each such body are in name order.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::cascade::{Change, ItemState};
use crate::model::{ChatFlag, Decision, nullable};

/// The reply of `GET /api/s/{id}/state`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StateView {
    pub session: SessionInfo,
    pub decisions: Vec<Decision>,
    pub items: Vec<ItemState>,
    pub counts: BTreeMap<String, usize>,
    pub done: usize,
    pub left: usize,
    pub chats: BTreeMap<String, usize>,
    pub closed: bool,
    pub ai: AiInfo,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub mode: String,
    pub source_mode: String,
    pub ledger_path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiInfo {
    pub available: bool,
    pub busy: bool,
}

/// The body of `POST /api/s/{id}/answers`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnswerReq {
    #[serde(deserialize_with = "nullable")]
    pub decision: String,
    #[serde(deserialize_with = "nullable")]
    pub action: String,
    #[serde(deserialize_with = "nullable")]
    pub option: String,
    #[serde(deserialize_with = "nullable")]
    pub note: String,
    #[serde(deserialize_with = "nullable")]
    pub confirm: String,
    #[serde(deserialize_with = "nullable")]
    pub owner: String,
    #[serde(deserialize_with = "nullable")]
    pub blocks: String,
}

/// The reply of `answers` and of `implied/accept-all`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AnswerResp {
    pub seq: i64,
    pub changes: Vec<Change>,
    pub state: StateView,
}

/// The body of `POST /api/s/{id}/close`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloseReq {
    #[serde(deserialize_with = "nullable")]
    pub next_step: String,
    #[serde(deserialize_with = "nullable")]
    pub rescan: bool,
}

/// The reply of `close`, and the data of the `state` event.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Seq {
    pub seq: i64,
}

/// The body of `POST /api/s/{id}/ask`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AskReq {
    #[serde(deserialize_with = "nullable")]
    pub decision: String,
    #[serde(deserialize_with = "nullable")]
    pub quick: String,
    #[serde(deserialize_with = "nullable")]
    pub term: String,
    #[serde(deserialize_with = "nullable")]
    pub option: String,
    #[serde(deserialize_with = "nullable")]
    pub text: String,
}

/// The reply of `ask`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AskResp {
    pub turn: i64,
}

/// The body of an error reply.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ErrorBody {
    pub error: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub irreversible: Vec<String>,
}

/// The data of `ai.start`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiStart {
    pub decision: String,
    pub mode: String,
    pub turn: i64,
}

/// The data of `ai.delta`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiDelta {
    pub text: String,
    pub turn: i64,
}

/// The data of `ai.done`. `flag` is `null` when the check finds nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiDone {
    pub flag: Option<ChatFlag>,
    pub turn: i64,
}

/// The data of `ai.error`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiError {
    pub error: String,
    pub turn: i64,
}
