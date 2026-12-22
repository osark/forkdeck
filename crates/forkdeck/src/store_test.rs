use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::{Local, TimeZone};
use forkdeck_core::model::{Answer, ChatEntry, Session};
use forkdeck_core::validate::parse;
use tempfile::TempDir;

use super::{Store, data_dir_from};

fn load_minimal() -> Session {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/minimal.json");
    parse(&fs::read(path).unwrap()).unwrap()
}

fn new_store() -> (Store, PathBuf, TempDir) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("forkdeck");
    (Store::new(&root).unwrap(), root, dir)
}

fn create(st: &Store) -> (String, String) {
    st.create(&load_minimal(), Local::now()).unwrap()
}

fn pick(decision: &str) -> Answer {
    Answer {
        decision: decision.into(),
        action: "pick".into(),
        option: "A".into(),
        ..Answer::default()
    }
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn newlines(data: &[u8]) -> usize {
    data.iter().filter(|&&c| c == b'\n').count()
}

fn at() -> chrono::DateTime<Local> {
    Local.with_ymd_and_hms(2026, 12, 21, 14, 2, 0).unwrap()
}

#[test]
fn test_create_id_and_modes() {
    let (st, root, _dir) = new_store();
    let (id, token) = st.create(&load_minimal(), at()).unwrap();
    let suffix = id.strip_prefix("20261221-1402-").expect("bad id");
    assert!(
        suffix.len() == 4
            && suffix
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
        "bad id {id}"
    );
    assert_eq!(token.len(), 43, "token must be 32 bytes base64url");
    let dir = root.join("sessions").join(&id);
    for (path, want) in [
        (root.clone(), 0o700),
        (root.join("sessions"), 0o700),
        (dir.clone(), 0o700),
        (dir.join("chat"), 0o700),
        (dir.join("session.json"), 0o600),
        (dir.join("token"), 0o600),
        (dir.join("answers.jsonl"), 0o600),
    ] {
        assert_eq!(mode(&path), want, "{}", path.display());
    }
    assert_eq!(
        fs::read_to_string(dir.join("token")).unwrap(),
        format!("{token}\n")
    );
    assert_eq!(st.load_session(&id).unwrap().title, "Test session");
}

#[test]
fn test_create_retries_on_clash() {
    let (mut st, root, _dir) = new_store();
    let calls = AtomicUsize::new(0);
    st.rand_suffix = Box::new(move || match calls.fetch_add(1, Ordering::Relaxed) {
        0 => "aaaa".into(),
        _ => "bbbb".into(),
    });
    fs::create_dir_all(root.join("sessions/20261221-1402-aaaa")).unwrap();
    let (id, _) = st.create(&load_minimal(), at()).unwrap();
    assert_eq!(id, "20261221-1402-bbbb");
}

#[test]
fn test_append_answer_seq_and_fsynced_file() {
    let (st, root, _dir) = new_store();
    let (id, _) = create(&st);
    for i in 1..=3 {
        assert_eq!(st.append_answer(&id, pick("D01")).unwrap().seq, i);
    }
    let got = st.load_answers(&id).unwrap();
    assert_eq!((got.len(), got[2].seq), (3, 3));
    let data = fs::read(root.join("sessions").join(&id).join("answers.jsonl")).unwrap();
    assert_eq!(newlines(&data), 3);
}

#[test]
fn test_partial_last_line_dropped() {
    let (st, root, _dir) = new_store();
    let (id, _) = create(&st);
    st.append_answer(&id, pick("D01")).unwrap();
    let path = root.join("sessions").join(&id).join("answers.jsonl");
    let mut f = fs::File::options().append(true).open(&path).unwrap();
    f.write_all(br#"{"seq":2,"decision":"D0"#).unwrap();
    drop(f);

    assert_eq!(st.load_answers(&id).unwrap().len(), 1);
    assert_eq!(st.append_answer(&id, pick("D02")).unwrap().seq, 2);
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(newlines(text.as_bytes()), 2);
    assert!(!text.contains(r#""D0{"#), "partial line not cut: {text}");
    assert_eq!(st.load_answers(&id).unwrap().len(), 2);

    // Repair cuts a bad last line, also one with a newline.
    fs::write(&path, format!("{text}nonsense\n")).unwrap();
    st.repair(&id).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
    fs::write(&path, format!("nonsense\n{text}")).unwrap();
    assert_eq!(
        st.repair(&id).unwrap_err().to_string(),
        "answers.jsonl: invalid JSON at byte 0"
    );
}

#[test]
fn test_seq_gap_is_error() {
    let (st, root, _dir) = new_store();
    let (id, _) = create(&st);
    let line = |seq| format!(r#"{{"seq":{seq},"decision":"D01","action":"pick","option":"A"}}"#);
    let path = root.join("sessions").join(&id).join("answers.jsonl");
    fs::write(path, format!("{}\n{}\n", line(1), line(3))).unwrap();
    assert_eq!(
        st.load_answers(&id).unwrap_err().to_string(),
        "answers.jsonl: want seq 2, got 3"
    );
}

#[test]
fn test_write_failure_leaves_log_unchanged() {
    if nix::unistd::getuid().is_root() {
        return; // Root ignores file modes.
    }
    let (st, root, _dir) = new_store();
    let (id, _) = create(&st);
    st.append_answer(&id, pick("D01")).unwrap();
    let path = root.join("sessions").join(&id).join("answers.jsonl");
    let before = fs::read(&path).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(st.append_answer(&id, pick("D02")).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn test_chat_append_and_load() {
    let (st, root, _dir) = new_store();
    let (id, _) = create(&st);
    let entry = |role: &str, text: &str| ChatEntry {
        turn: 1,
        role: role.into(),
        at: "2026-12-21T14:02:00+02:00".into(),
        text: text.into(),
        ..ChatEntry::default()
    };
    st.append_chat(&id, "D01", &entry("user", "why?")).unwrap();
    st.append_chat(&id, "D01", &entry("ai", "because")).unwrap();
    assert_eq!(
        mode(&root.join("sessions").join(&id).join("chat/D01.jsonl")),
        0o600
    );
    let got = st.load_chat(&id, "D01").unwrap();
    assert_eq!((got.len(), got[1].role.as_str()), (2, "ai"));
    assert!(st.load_chat(&id, "D02").unwrap().is_empty());
    assert!(st.append_chat(&id, "../x", &ChatEntry::default()).is_err());
}

#[test]
fn test_session_id_validation() {
    let (st, _root, _dir) = new_store();
    let err = st.load_session("../etc").unwrap_err().to_string();
    assert_eq!(err, r#"bad session id "../etc""#);
}

#[test]
fn list_ignores_dot_names_and_files() {
    let (st, root, _dir) = new_store();
    for name in [
        "20261221-1402-aaaa",
        "20261222-0900-bbbb",
        ".20261223-0900-cccc",
    ] {
        fs::create_dir(root.join("sessions").join(name)).unwrap();
    }
    fs::write(root.join("sessions/file"), "").unwrap();
    assert_eq!(
        st.ids().unwrap(),
        ["20261222-0900-bbbb", "20261221-1402-aaaa"]
    );
}

#[test]
fn data_directory() {
    let dir = |set: &[(&str, &str)]| {
        data_dir_from(|name| set.iter().find(|(n, _)| *n == name).map(|(_, v)| v.into())).unwrap()
    };
    let home = ("HOME", "/h");
    let xdg = ("XDG_DATA_HOME", "/x");
    let own = ("FORKDECK_DATA_DIR", "/f");
    assert_eq!(dir(&[home]), Path::new("/h/.local/share/forkdeck"));
    assert_eq!(dir(&[home, xdg]), Path::new("/x/forkdeck"));
    assert_eq!(dir(&[home, xdg, own]), Path::new("/f"));
}
