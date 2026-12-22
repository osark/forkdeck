use std::time::Duration;

use axum::Router;
use axum::routing::get;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

use super::listener::{Timed, service};

const LIMIT: Duration = Duration::from_millis(300);
const REQUEST: &[u8] = b"GET / HTTP/1.1\r\nHost: x\r\n\r\n";

async fn connect() -> TcpStream {
    let listener = super::auth::listen_loopback().await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = Router::new().route("/", get(|| async { "hello" }));
    tokio::spawn(async move { axum::serve(Timed::new(listener, LIMIT), service(app)).await });
    TcpStream::connect(addr).await.unwrap()
}

async fn reply(conn: &mut TcpStream) {
    let mut out = Vec::new();
    while !out.ends_with(b"hello") {
        let mut chunk = [0; 512];
        let n = conn.read(&mut chunk).await.unwrap();
        assert!(n > 0, "the server closed the connection");
        out.extend_from_slice(&chunk[..n]);
    }
}

async fn closed(conn: &mut TcpStream) {
    let mut out = Vec::new();
    timeout(Duration::from_secs(5), conn.read_to_end(&mut out))
        .await
        .expect("the connection stays open")
        .ok();
}

#[tokio::test]
async fn a_slow_first_head_closes_the_connection() {
    let mut conn = connect().await;
    conn.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
    closed(&mut conn).await;
    closed(&mut connect().await).await;
}

#[tokio::test]
async fn an_idle_connection_stays_and_a_slow_later_head_closes_it() {
    let mut conn = connect().await;
    for _ in 0..2 {
        conn.write_all(REQUEST).await.unwrap();
        reply(&mut conn).await;
        sleep(LIMIT * 3).await;
    }
    conn.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
    closed(&mut conn).await;
}
