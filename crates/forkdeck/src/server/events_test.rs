use std::time::Duration;

use forkdeck_core::api::Seq;
use tokio::io::AsyncReadExt;

use super::helper_test::env;

#[tokio::test]
async fn test_event_stream_pushes_state() {
    let e = env("cascade").await;
    let mut conn = e
        .send("GET", &e.api("/events"), &e.headers("GET"), "")
        .await;
    let mut seen = String::new();
    let read = async {
        let mut buf = [0; 1024];
        let mut published = false;
        while !seen.contains("event: state\ndata: {\"seq\":1}\n\n") {
            let n = conn.read(&mut buf).await.unwrap();
            assert!(n > 0, "stream ended");
            seen += std::str::from_utf8(&buf[..n]).unwrap();
            if !published && seen.contains(": ok\n\n") {
                // The handler subscribes before it sends headers.
                assert!(e.server.hub.listening(&e.id), "no subscriber");
                e.server.hub.publish(&e.id, "state", &Seq { seq: 1 });
                published = true;
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(3), read)
        .await
        .expect("no state event");
    let head = seen.to_ascii_lowercase();
    assert!(head.starts_with("http/1.1 200"), "{head}");
    assert!(head.contains("content-type: text/event-stream"), "{head}");

    // A stop ends the stream and the subscription.
    e.server.stop.send_replace(true);
    let mut rest = Vec::new();
    tokio::time::timeout(Duration::from_secs(3), conn.read_to_end(&mut rest))
        .await
        .expect("stream still open")
        .unwrap();
    assert_eq!(e.server.hub.total(), 0);
}

#[tokio::test]
async fn test_event_stream_needs_token() {
    let e = env("cascade").await;
    let mut headers = e.headers("GET");
    headers.retain(|(n, _)| n != "Authorization");
    let (code, ..) = e.call("GET", &e.api("/events"), &headers, "").await;
    assert_eq!(code, 403);
}
