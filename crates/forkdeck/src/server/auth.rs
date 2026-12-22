//! The access rules of every request: Host, Origin, token, body, in this order.

use std::sync::Arc;

use axum::RequestExt;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::{self, HeaderName};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use subtle::ConstantTimeEq;
use tokio::net::TcpListener;

use super::Server;

pub const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; \
    connect-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'";

pub const MAX_BODY: usize = 64 << 10;

pub async fn listen_loopback() -> std::io::Result<TcpListener> {
    TcpListener::bind("127.0.0.1:0").await
}

/// The reply of Go `http.Error`.
fn refuse(code: StatusCode, message: &str) -> Response {
    (
        code,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!("{message}\n"),
    )
        .into_response()
}

fn text(req: &Request, name: HeaderName) -> Option<&[u8]> {
    req.headers().get(name).map(HeaderValue::as_bytes)
}

fn is_json(content_type: &str) -> bool {
    let mut parts = content_type.split(';');
    let media = parts.next().unwrap_or_default().trim();
    media.eq_ignore_ascii_case("application/json")
        && parts.all(|p| match p.trim().split_once('=') {
            Some((key, value)) => !key.is_empty() && !value.is_empty(),
            None => p.trim().is_empty(),
        })
}

/// Checks the Bearer token against the token file of the session in the path.
fn token_ok(server: &Server, req: &Request) -> bool {
    // Every API path has the form /api/s/{id}/...
    let Some(rest) = req.uri().path().strip_prefix("/api/s/") else {
        return false;
    };
    let id = rest.split('/').next().unwrap_or_default();
    let Ok(want) = server.store.token(id) else {
        return false;
    };
    let Some(got) = text(req, header::AUTHORIZATION).and_then(|v| v.strip_prefix(b"Bearer "))
    else {
        return false;
    };
    !want.is_empty() && bool::from(want.as_bytes().ct_eq(got))
}

fn check(server: &Server, req: &mut Request) -> Option<Response> {
    let forbid = || Some(refuse(StatusCode::FORBIDDEN, "forbidden"));
    let addr = server.addr();
    let host = match req.uri().authority() {
        Some(a) => Some(a.as_str().as_bytes()),
        None => text(req, header::HOST),
    };
    if addr.is_empty() || host != Some(addr.as_bytes()) {
        return forbid();
    }
    let origin = text(req, header::ORIGIN).filter(|o| !o.is_empty());
    if origin.is_some_and(|o| o != format!("http://{addr}").as_bytes()) {
        return forbid();
    }
    let post = req.method() == Method::POST;
    if post && origin.is_none() {
        return forbid();
    }
    if req.uri().path().starts_with("/api/") && !token_ok(server, req) {
        return forbid();
    }
    if post {
        let ct = text(req, header::CONTENT_TYPE).and_then(|v| std::str::from_utf8(v).ok());
        if !ct.is_some_and(is_json) {
            return Some(refuse(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "content type must be application/json",
            ));
        }
        DefaultBodyLimit::max(MAX_BODY).apply(req);
    }
    None
}

/// The middleware around the whole router.
pub async fn guard(State(server): State<Arc<Server>>, mut req: Request, next: Next) -> Response {
    server.touch();
    let api = req.uri().path().starts_with("/api/");
    let mut res = match check(&server, &mut req) {
        Some(refusal) => refusal,
        // A handler reads the body with `Bytes`, which applies the limit.
        None if req.method() == Method::POST => next.run(req.with_limited_body()).await,
        None => next.run(req).await,
    };
    let h = res.headers_mut();
    let mut set = |name, value| h.insert(name, HeaderValue::from_static(value));
    set(header::CONTENT_SECURITY_POLICY, CSP);
    set(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    set(header::REFERRER_POLICY, "no-referrer");
    if api {
        set(header::CACHE_CONTROL, "no-store");
    }
    res
}
