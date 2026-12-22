use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use tempfile::TempDir;

use super::{Options, start};

fn options(dir: &TempDir, idle_timeout: Duration) -> Options {
    Options {
        data_dir: dir.path().to_path_buf(),
        sock_path: Some(dir.path().join("d.sock")),
        version: "t".into(),
        idle_timeout,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_start_listens_on_loopback() {
    let dir = TempDir::new().unwrap();
    let running = start(options(&dir, Duration::from_secs(60))).await.unwrap();
    assert!(running.addr.starts_with("127.0.0.1:"), "{}", running.addr);
    let mut conn = UnixStream::connect(dir.path().join("d.sock")).unwrap();
    conn.write_all(b"{\"v\":1,\"cmd\":\"ping\"}\n").unwrap();
    let mut reply = String::new();
    BufReader::new(conn).read_line(&mut reply).unwrap();
    assert!(reply.contains("\"ok\":true"), "{reply}");
}

#[tokio::test]
async fn test_idle_exit() {
    let dir = TempDir::new().unwrap();
    let running = start(options(&dir, Duration::from_millis(150)))
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), running.done())
        .await
        .expect("server did not exit when idle");
    drop(running);
    assert!(
        !dir.path().join("d.sock").exists(),
        "socket file left behind"
    );
}
