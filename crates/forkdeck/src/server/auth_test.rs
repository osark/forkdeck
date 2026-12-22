use super::auth::{MAX_BODY, listen_loopback};
use super::helper_test::{Env, env, load_input};

const PICK: &str = r#"{"decision":"D01","action":"pick","option":"A"}"#;

/// The headers of a correct request, with one header replaced or removed.
fn with(e: &Env, method: &str, name: &str, value: Option<String>) -> Vec<(String, String)> {
    let mut h = e.headers(method);
    h.retain(|(n, _)| n != name);
    h.extend(value.map(|v| (name.to_string(), v)));
    h
}

#[tokio::test]
async fn test_auth_rules() {
    let e = env("minimal").await;
    let port = e.addr.rsplit_once(':').unwrap().1.to_string();
    let (state, answers) = (e.api("/state"), e.api("/answers"));
    let query = format!("{state}?token={}", e.token);
    let page = format!("/s/{}", e.id);
    let get = |name, value: Option<&str>| with(&e, "GET", name, value.map(str::to_string));
    let post = |name, value: Option<&str>| with(&e, "POST", name, value.map(str::to_string));
    let evil = format!("evil.example:{port}");
    let local = format!("localhost:{port}");
    let origin = format!("http://{}", e.addr);
    let evil_origin = Some("http://evil.example");

    #[rustfmt::skip]
    type Case<'a> = (&'a str, &'a str, &'a str, Vec<(String, String)>, u16);
    let cases: Vec<Case> = vec![
        ("no token", "GET", &state, get("Authorization", None), 403),
        (
            "wrong token",
            "GET",
            &state,
            get("Authorization", Some("Bearer nope")),
            403,
        ),
        (
            "token in query only",
            "GET",
            &query,
            get("Authorization", None),
            403,
        ),
        (
            "not bearer",
            "GET",
            &state,
            get("Authorization", Some(&e.token)),
            403,
        ),
        (
            "host localhost",
            "GET",
            &state,
            get("Host", Some(&local)),
            403,
        ),
        ("host evil", "GET", &state, get("Host", Some(&evil)), 403),
        (
            "foreign origin",
            "GET",
            &state,
            get("Origin", evil_origin),
            403,
        ),
        (
            "post foreign origin",
            "POST",
            &answers,
            post("Origin", evil_origin),
            403,
        ),
        (
            "post no origin",
            "POST",
            &answers,
            post("Origin", None),
            403,
        ),
        (
            "post wrong content type",
            "POST",
            &answers,
            post("Content-Type", Some("text/plain")),
            415,
        ),
        (
            "unknown session",
            "GET",
            "/api/s/20200101-0000-aaaa/state",
            e.headers("GET"),
            403,
        ),
        (
            "static page with bad host",
            "GET",
            &page,
            get("Host", Some(&evil)),
            403,
        ),
        ("get ok", "GET", &state, e.headers("GET"), 200),
        (
            "get with right origin",
            "GET",
            &state,
            get("Origin", Some(&origin)),
            200,
        ),
        ("post ok", "POST", &answers, e.headers("POST"), 200),
    ];
    for (name, method, path, headers, want) in cases {
        let body = if method == "POST" { PICK } else { "" };
        let (code, _, body) = e.call(method, path, &headers, body).await;
        assert_eq!(code, want, "{name}: {body}");
        if want == 403 {
            assert_eq!(body, "forbidden\n", "{name}");
        }
    }
}

#[tokio::test]
async fn test_token_of_another_session() {
    let e = env("minimal").await;
    let now = chrono::Utc::now();
    let (_, other) = e.server.store.create(&load_input("minimal"), now).unwrap();
    let headers = with(&e, "GET", "Authorization", Some(format!("Bearer {other}")));
    let (code, ..) = e.call("GET", &e.api("/state"), &headers, "").await;
    assert_eq!(code, 403);
}

#[tokio::test]
async fn test_security_headers() {
    let e = env("minimal").await;
    for path in [e.api("/state"), format!("/s/{}", e.id)] {
        let (_, head, _) = e.call("GET", &path, &e.headers("GET"), "").await;
        for want in [
            "content-security-policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval';",
            "frame-ancestors 'none'",
            "x-content-type-options: nosniff",
            "referrer-policy: no-referrer",
        ] {
            assert!(head.contains(want), "{path}: {want}: {head}");
        }
        let cached = head.contains("cache-control: no-store");
        assert_eq!(cached, path.starts_with("/api/"), "{path}");
    }
}

#[tokio::test]
async fn test_body_limit() {
    let e = env("minimal").await;
    let body = format!(r#"{{"note":"{}"}}"#, "x".repeat(MAX_BODY + 4000));
    let (code, ..) = e
        .call("POST", &e.api("/answers"), &e.headers("POST"), &body)
        .await;
    assert_eq!(code, 413);
}

#[tokio::test]
async fn test_listener_is_loopback() {
    let addr = listen_loopback().await.unwrap().local_addr().unwrap();
    assert_eq!(addr.ip().to_string(), "127.0.0.1");
    assert_ne!(addr.port(), 0);
}
