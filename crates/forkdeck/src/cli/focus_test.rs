use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixListener;

use super::rig_test::{Rig, fixed_time, session};
use super::{EXIT_NOT_FOUND, EXIT_USAGE, client, focus};
use crate::window::sock::path;

#[test]
fn test_focus_reopens_when_no_page_listens() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    r.seen.urls.borrow_mut().clear();
    assert_eq!(r.run(focus::run, &[&id]), 0, "{}", r.errb());
    let urls = r.seen.urls.borrow();
    assert_eq!(urls.len(), 1);
    assert!(urls[0].contains(&format!("/s/{id}#")));
    assert!(!r.out().contains("http://"), "URL leaked: {}", r.out());
}

#[test]
fn test_focus_starts_server() {
    let mut r = Rig::new();
    let (id, _) = r.store().create(&session("phase1"), fixed_time(0)).unwrap();
    assert_eq!(r.run(focus::run, &[&id]), 0, "{}", r.errb());
    assert_eq!(r.spawns.get(), 1);
    assert_eq!(r.seen.urls.borrow().len(), 1);
}

#[test]
fn test_focus_unknown_session() {
    let mut r = Rig::new();
    let code = r.run(focus::run, &["20200101-0000-aaaa"]);
    assert_eq!(code, EXIT_NOT_FOUND);
    assert_eq!(r.spawns.get(), 0, "server started for a missing session");
    assert_eq!(r.run(focus::run, &[]), EXIT_USAGE);
}

/// Holds the event stream of a session, as an open page does.
fn page(r: &Rig, id: &str) -> TcpStream {
    let url = client::register(r.dir.path(), id).unwrap();
    let (base, token) = url.split_once('#').unwrap();
    let host = base
        .strip_prefix("http://")
        .unwrap()
        .split('/')
        .next()
        .unwrap();
    let mut stream = TcpStream::connect(host).unwrap();
    let request = format!(
        "GET /api/s/{id}/events HTTP/1.1\r\nHost: {host}\r\n\
         Authorization: Bearer {token}\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut first = [0; 15];
    stream.read_exact(&mut first).unwrap();
    assert_eq!(&first, b"HTTP/1.1 200 OK");
    stream
}

#[test]
fn test_focus_raises_the_window() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    let _page = page(&r, &id);
    r.seen.urls.borrow_mut().clear();
    let window = UnixListener::bind(path(r.dir.path(), &id)).unwrap();
    let got = std::thread::spawn(move || {
        let (conn, _) = window.accept().unwrap();
        let mut line = String::new();
        BufReader::new(&conn).read_line(&mut line).unwrap();
        (&conn).write_all(b"{\"ok\":true}\n").unwrap();
        line
    });
    assert_eq!(r.run(focus::run, &[&id]), 0, "{}", r.errb());
    assert_eq!(r.out(), format!("focused {id}\n"));
    assert!(got.join().unwrap().contains("\"raise\""));
    assert!(r.seen.urls.borrow().is_empty());
}

#[test]
fn test_focus_with_a_tab_and_no_window() {
    let mut r = Rig::new();
    let id = r.opened("phase1");
    let _page = page(&r, &id);
    assert_eq!(r.run(focus::run, &[&id]), 0, "{}", r.errb());
    assert_eq!(r.out(), format!("focused {id}\n"));
}
