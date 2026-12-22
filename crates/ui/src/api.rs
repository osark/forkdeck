//! Fetch with the token and the event-stream reader (contracts/http-api.md).

use forkdeck_core::api::{AnswerReq, AnswerResp, AskReq, AskResp, CloseReq, Seq, StateView};
use forkdeck_core::model::ChatEntry;
use leptos::web_sys;
use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::logic::events::{ApiError, SseEvent, api_error, parse_sse};

/// Why a call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The server replied with an error status.
    Status(ApiError),
    /// The call got no reply, or the reply cannot be read.
    Network,
}

impl From<JsValue> for Error {
    fn from(_: JsValue) -> Self {
        Error::Network
    }
}

/// The headers of a call. Only a call with a body names the content type.
pub fn headers(token: &str, post: bool) -> Vec<(&'static str, String)> {
    let mut h = vec![("Authorization", format!("Bearer {token}"))];
    if post {
        h.push(("Content-Type", "application/json".to_string()));
    }
    h
}

#[derive(Debug, Clone)]
pub struct Api {
    id: String,
    token: String,
}

impl Api {
    pub fn new(id: String, token: String) -> Api {
        Api { id, token }
    }

    fn url(&self, path: &str) -> String {
        format!("/api/s/{}{path}", self.id)
    }

    async fn fetch(&self, path: &str, body: Option<String>) -> Result<web_sys::Response, Error> {
        let init = web_sys::RequestInit::new();
        init.set_method(if body.is_some() { "POST" } else { "GET" });
        let list = web_sys::Headers::new()?;
        for (name, value) in headers(&self.token, body.is_some()) {
            list.set(name, &value)?;
        }
        init.set_headers(&list);
        if let Some(body) = body {
            init.set_body(&JsValue::from_str(&body));
        }
        let window = web_sys::window().ok_or(Error::Network)?;
        let reply = JsFuture::from(window.fetch_with_str_and_init(&self.url(path), &init)).await?;
        Ok(reply.dyn_into::<web_sys::Response>()?)
    }

    async fn call<T: DeserializeOwned>(
        &self,
        path: &str,
        body: Option<String>,
    ) -> Result<T, Error> {
        let res = self.fetch(path, body).await?;
        let text = JsFuture::from(res.text()?)
            .await?
            .as_string()
            .unwrap_or_default();
        if !res.ok() {
            let e = api_error(res.status(), &res.status_text(), &text);
            return Err(Error::Status(e));
        }
        serde_json::from_str(&text).map_err(|_| Error::Network)
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, Error> {
        let body = serde_json::to_string(body).map_err(|_| Error::Network)?;
        self.call(path, Some(body)).await
    }

    pub async fn state(&self) -> Result<StateView, Error> {
        self.call("/state", None).await
    }

    pub async fn answer(&self, req: &AnswerReq) -> Result<AnswerResp, Error> {
        self.post("/answers", req).await
    }

    pub async fn ask(&self, req: &AskReq) -> Result<AskResp, Error> {
        self.post("/ask", req).await
    }

    pub async fn chat(&self, decision: &str) -> Result<Vec<ChatEntry>, Error> {
        let id: String = js_sys::encode_uri_component(decision).into();
        self.call(&format!("/chat/{id}"), None).await
    }

    pub async fn accept_all(&self) -> Result<AnswerResp, Error> {
        self.call("/implied/accept-all", Some("{}".to_string()))
            .await
    }

    pub async fn close(&self, req: &CloseReq) -> Result<Seq, Error> {
        self.post("/close", req).await
    }

    /// Reads the event stream to its end. `EventSource` cannot send headers.
    pub async fn events(&self, on_event: impl Fn(SseEvent)) -> Result<(), Error> {
        let res = self.fetch("/events", None).await?;
        let Some(body) = res.body().filter(|_| res.ok()) else {
            let e = api_error(res.status(), "event stream failed", "");
            return Err(Error::Status(e));
        };
        let reader: web_sys::ReadableStreamDefaultReader = body.get_reader().unchecked_into();
        let decoder = web_sys::TextDecoder::new()?;
        let options = web_sys::TextDecodeOptions::new();
        options.set_stream(true);
        let mut buffer = String::new();
        loop {
            let step = JsFuture::from(reader.read()).await?;
            if js_sys::Reflect::get(&step, &"done".into())?.is_truthy() {
                return Ok(());
            }
            let chunk: js_sys::Uint8Array =
                js_sys::Reflect::get(&step, &"value".into())?.unchecked_into();
            buffer.push_str(&decoder.decode_with_buffer_source_and_options(&chunk, &options)?);
            let (events, rest) = parse_sse(&buffer);
            let rest = rest.to_string();
            events.into_iter().for_each(&on_event);
            buffer = rest;
        }
    }
}

#[cfg(test)]
#[path = "api_test.rs"]
mod tests;
