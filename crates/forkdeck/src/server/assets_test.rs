use tokio::io::AsyncReadExt;

use super::get;
use crate::server::helper_test::env;

#[test]
fn embeds_the_ui_files() {
    for name in [
        "index.html",
        "boot.js",
        "favicon.svg",
        "forkdeck-ui.js",
        "forkdeck-ui_bg.wasm",
    ] {
        assert!(get(name).is_some(), "{name} is not embedded");
    }
    assert!(get("missing").is_none());
}

#[test]
fn index_has_no_inline_script() {
    let html = std::str::from_utf8(get("index.html").unwrap()).unwrap();
    for script in html.split("<script").skip(1) {
        let (tag, rest) = script.split_once('>').unwrap();
        assert!(tag.contains("src="), "script with no src");
        assert!(rest.starts_with("</script>"), "script with inline text");
    }
}

#[tokio::test]
async fn test_static_routes() {
    let e = env("minimal").await;
    // A page needs no token.
    let host = vec![("Host".to_string(), e.addr.clone())];
    for (path, kind) in [
        (format!("/s/{}", e.id), "text/html; charset=utf-8"),
        ("/favicon.svg".into(), "image/svg+xml"),
        ("/assets/boot.js".into(), "text/javascript; charset=utf-8"),
        ("/assets/forkdeck-ui_bg.wasm".into(), "application/wasm"),
    ] {
        // The wasm file is not UTF-8, so read only the head for it.
        let mut conn = e.send("GET", &path, &host, "").await;
        let mut out = Vec::new();
        conn.read_to_end(&mut out).await.unwrap();
        let text = String::from_utf8_lossy(&out);
        assert!(text.starts_with("HTTP/1.1 200"), "{path}");
        let head = text.split("\r\n\r\n").next().unwrap().to_ascii_lowercase();
        assert!(
            head.contains(&format!("content-type: {kind}")),
            "{path}: {head}"
        );
        assert!(!text.contains(&e.token), "{path} holds the token");
    }
    let (code, _, _) = e
        .call("GET", "/assets/none.js", &e.headers("GET"), "")
        .await;
    assert_eq!(code, 404);
}

#[tokio::test]
async fn test_empty_page() {
    let e = env("minimal").await;
    // No token.
    let host = vec![("Host".to_string(), e.addr.clone())];
    let (code, _, body) = e.call("GET", "/empty", &host, "").await;
    assert_eq!(code, 200);
    assert!(body.contains("No session exists"));
    assert!(!body.contains("<script"), "the page runs a script");
    assert!(!body.contains(&e.token) && !body.contains(&e.id), "data");

    let bad_host = vec![("Host".to_string(), "localhost:1".to_string())];
    let (code, _, _) = e.call("GET", "/empty", &bad_host, "").await;
    assert_eq!(code, 403);
    let mut bad_origin = host.clone();
    bad_origin.push(("Origin".to_string(), "http://example.com".to_string()));
    let (code, _, _) = e.call("GET", "/empty", &bad_origin, "").await;
    assert_eq!(code, 403);
}
