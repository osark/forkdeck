//! The UI files that the build puts into the binary.

use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Name and content of each file in `crates/ui/dist/`.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// Returns the content of the UI file `name`.
pub fn get(name: &str) -> Option<&'static [u8]> {
    FILES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, data)| *data)
}

/// The types of Go `mime.TypeByExtension` for the files of the UI.
fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn send(name: &str) -> Response {
    match get(name) {
        Some(data) => ([(header::CONTENT_TYPE, content_type(name))], data).into_response(),
        None => (StatusCode::NOT_FOUND, "not found\n").into_response(),
    }
}

/// `GET /s/{id}`
pub async fn index() -> Response {
    send("index.html")
}

/// `GET /favicon.svg`
pub async fn favicon() -> Response {
    send("favicon.svg")
}

/// `GET /empty`: no session exists. It holds no data and runs no script.
pub async fn empty() -> Response {
    let kind = [(header::CONTENT_TYPE, "text/html; charset=utf-8")];
    (kind, include_str!("../../assets/empty.html")).into_response()
}

/// `GET /assets/{file}`
pub async fn asset(Path(file): Path<String>) -> Response {
    send(&file)
}

#[cfg(test)]
#[path = "assets_test.rs"]
mod tests;
