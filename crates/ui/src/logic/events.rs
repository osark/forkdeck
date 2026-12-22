//! The event stream, the token in the URL, and the error body of the API
//! (contracts/http-api.md).

use forkdeck_core::api::ErrorBody;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: String,
    pub data: String,
}

/// Reads the complete blocks of the stream text. It returns the events and the rest.
/// It skips comment lines (": ping").
pub fn parse_sse(buffer: &str) -> (Vec<SseEvent>, &str) {
    let mut blocks: Vec<&str> = buffer.split("\n\n").collect();
    let rest = blocks.pop().unwrap_or("");
    let mut events = Vec::new();
    for block in blocks {
        let mut event = "message";
        let mut data = Vec::new();
        for line in block.split('\n') {
            if let Some(v) = line.strip_prefix("event:") {
                event = v.trim();
            } else if let Some(v) = line.strip_prefix("data:") {
                data.push(v.strip_prefix(' ').unwrap_or(v));
            }
        }
        if !data.is_empty() || event != "message" {
            events.push(SseEvent {
                event: event.to_string(),
                data: data.join("\n"),
            });
        }
    }
    (events, rest)
}

/// The session ID from the path and the token from the fragment.
/// The caller then removes the fragment from the address bar.
pub fn take_token(hash: &str, pathname: &str) -> (String, String) {
    let token = hash.strip_prefix('#').unwrap_or(hash);
    let id = pathname
        .strip_prefix("/s/")
        .and_then(|p| p.split('/').next())
        .unwrap_or("");
    (id.to_string(), token.to_string())
}

/// A reply of the API with an error status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
    pub irreversible: Vec<String>,
}

/// Reads an error reply. A body that is not JSON is the message.
pub fn api_error(status: u16, status_text: &str, body: &str) -> ApiError {
    let fallback = if status_text.is_empty() {
        "error"
    } else {
        status_text
    };
    let (message, irreversible) = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(j) => {
            let message = j["error"].as_str().unwrap_or(fallback).to_string();
            let body: Option<ErrorBody> = serde_json::from_value(j).ok();
            (message, body.map(|b| b.irreversible).unwrap_or_default())
        }
        Err(_) if !body.is_empty() => (body.to_string(), Vec::new()),
        Err(_) => (fallback.to_string(), Vec::new()),
    };
    ApiError {
        status,
        message,
        irreversible,
    }
}
