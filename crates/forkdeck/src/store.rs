//! Session files under one root directory (mode 0700, files 0600).

use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, TimeZone};
use forkdeck_core::goquote::quote;
use forkdeck_core::model::{Answer, ChatEntry, Session};
use forkdeck_core::stored::{self, Stored};
use serde::de::IgnoredAny;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Io(e) => e.fmt(f),
            Error::Other(e) => f.write_str(e),
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Other(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// FORKDECK_DATA_DIR, else XDG_DATA_HOME/forkdeck, else ~/.local/share/forkdeck.
pub fn data_dir() -> Result<PathBuf> {
    data_dir_from(|name| std::env::var_os(name).filter(|v| !v.is_empty()))
}

pub(crate) fn data_dir_from(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Result<PathBuf> {
    if let Some(d) = var("FORKDECK_DATA_DIR") {
        return Ok(d.into());
    }
    if let Some(d) = var("XDG_DATA_HOME") {
        return Ok(Path::new(&d).join("forkdeck"));
    }
    match var("HOME") {
        Some(h) => Ok(Path::new(&h).join(".local/share/forkdeck")),
        None => Err(Error::Other("$HOME is not defined".into())),
    }
}

/// Makes the directory and its parents, and sets mode 0700 on it.
pub(crate) fn private_dir(dir: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    fs::set_permissions(dir, Permissions::from_mode(0o700))
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|e| Error::Other(e.to_string()))?;
    Ok(b)
}

/// Unpadded text of `bytes` in an alphabet of `2^width` characters.
fn encode(bytes: &[u8], alphabet: &[u8], width: u32) -> String {
    let (mut out, mut bits, mut have) = (String::new(), 0u32, 0u32);
    let mask = (1 << width) - 1;
    for &b in bytes {
        bits = (bits << 8) | u32::from(b);
        have += 8;
        while have >= width {
            have -= width;
            out.push(alphabet[((bits >> have) & mask) as usize] as char);
        }
    }
    if have > 0 {
        out.push(alphabet[((bits << (width - have)) & mask) as usize] as char);
    }
    out
}

fn random_suffix() -> String {
    // 3 bytes give 5 base32 characters.
    let b = random::<3>().expect("no random numbers");
    encode(&b, b"abcdefghijklmnopqrstuvwxyz234567", 5)[..4].to_string()
}

fn check_id(id: &str) -> Result<()> {
    let ok = id.len() == 18
        && id.bytes().enumerate().all(|(i, c)| match i {
            8 | 13 => c == b'-',
            14.. => c.is_ascii_lowercase() || (b'2'..=b'7').contains(&c),
            _ => c.is_ascii_digit(),
        });
    if ok {
        Ok(())
    } else {
        Err(Error::Other(format!("bad session id {}", quote(id))))
    }
}

/// `^[A-Z]{1,3}[0-9]{2,3}$`
fn check_decision(id: &str) -> Result<()> {
    let digits = id.trim_start_matches(|c: char| c.is_ascii_uppercase());
    let letters = id.len() - digits.len();
    if (1..=3).contains(&letters)
        && (2..=3).contains(&digits.len())
        && digits.bytes().all(|c| c.is_ascii_digit())
    {
        Ok(())
    } else {
        Err(Error::Other(format!("bad decision id {}", quote(id))))
    }
}

/// The complete lines of a jsonl file, and the offset where they end. A last line with no
/// newline, or one that is not valid JSON, is dropped. A bad line elsewhere is an error.
fn scan_log(data: &[u8]) -> Result<(Vec<&[u8]>, usize)> {
    let (mut lines, mut good) = (Vec::new(), 0);
    while let Some(nl) = data[good..].iter().position(|&c| c == b'\n') {
        let line = &data[good..good + nl];
        if serde_json::from_str::<IgnoredAny>(&String::from_utf8_lossy(line)).is_err() {
            let rest = &data[good + nl + 1..];
            if !rest.contains(&b'\n') && rest.iter().all(u8::is_ascii_whitespace) {
                break;
            }
            return Err(Error::Other(format!("invalid JSON at byte {good}")));
        }
        lines.push(line);
        good += nl + 1;
    }
    Ok((lines, good))
}

fn read_lines<T: Stored>(data: &[u8]) -> Result<Vec<T>> {
    let (lines, _) = scan_log(data)?;
    lines.into_iter().map(|l| Ok(stored::read(l)?)).collect()
}

fn write_new(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(data)?;
    f.sync_all()
}

/// Appends one line with fsync. It first cuts a partial last line. If the write fails,
/// it restores the old length. `build` gets the number of complete lines.
fn append_line(path: &Path, build: impl FnOnce(usize) -> Result<Vec<u8>>) -> Result<()> {
    let mut f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    let mut data = Vec::new();
    f.read_to_end(&mut data)?;
    let (lines, good) = scan_log(&data)?;
    let line = build(lines.len())?;
    let good = good as u64;
    if good < data.len() as u64 {
        f.set_len(good)?;
    }
    let written = f.write_all_at(&line, good).and_then(|()| f.sync_all());
    if written.is_err() {
        // The write error is the one to report.
        let _ = f.set_len(good);
    }
    Ok(written?)
}

type Suffix = Box<dyn Fn() -> String + Send + Sync>;

pub struct Store {
    root: PathBuf,
    lock: Mutex<()>,
    pub(crate) rand_suffix: Suffix,
}

impl Store {
    /// Makes the root and sessions directories if they are missing.
    pub fn new(root: impl Into<PathBuf>) -> Result<Store> {
        let root = root.into();
        private_dir(&root)?;
        private_dir(&root.join("sessions"))?;
        Ok(Store {
            root,
            lock: Mutex::new(()),
            rand_suffix: Box::new(random_suffix),
        })
    }

    /// The directory of a session.
    pub fn dir(&self, id: &str) -> PathBuf {
        self.root.join("sessions").join(id)
    }

    fn lock(&self) -> MutexGuard<'_, ()> {
        // The lock guards files, not memory, so a panic leaves nothing bad behind.
        self.lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn file(&self, id: &str, name: &str) -> Result<PathBuf> {
        check_id(id)?;
        Ok(self.dir(id).join(name))
    }

    /// The names of the session directories, newest first. A name with a dot at the start
    /// is the rest of a stopped install.
    pub fn ids(&self) -> Result<Vec<String>> {
        let mut ids = Vec::new();
        for entry in fs::read_dir(self.root.join("sessions"))? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type()?.is_dir() && !name.starts_with('.') {
                ids.push(name);
            }
        }
        ids.sort_by(|a, b| b.cmp(a));
        Ok(ids)
    }

    /// Writes a new session and returns its ID and token. It retries on an ID clash.
    pub fn create<Tz: TimeZone>(&self, s: &Session, now: DateTime<Tz>) -> Result<(String, String)>
    where
        Tz::Offset: fmt::Display,
    {
        let _lock = self.lock();
        let stamp = now.format("%Y%m%d-%H%M").to_string();
        for _ in 0..20 {
            let id = format!("{stamp}-{}", (self.rand_suffix)());
            let dir = self.dir(&id);
            match DirBuilder::new().mode(0o700).create(&dir) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
            return match fill(&dir, s) {
                Ok(token) => Ok((id, token)),
                Err(e) => {
                    // The first error is the one to report.
                    let _ = fs::remove_dir_all(&dir);
                    Err(e)
                }
            };
        }
        Err(Error::Other("cannot find a free session id".into()))
    }

    pub fn load_session(&self, id: &str) -> Result<Session> {
        Ok(stored::read(&fs::read(self.file(id, "session.json")?)?)?)
    }

    pub fn token(&self, id: &str) -> Result<String> {
        let text = fs::read_to_string(self.file(id, "token")?)?;
        Ok(text.trim().to_string())
    }

    /// Sets `seq`, appends the answer, and returns it. The log does not change on an error.
    pub fn append_answer(&self, id: &str, mut a: Answer) -> Result<Answer> {
        let path = self.file(id, "answers.jsonl")?;
        let _lock = self.lock();
        append_line(&path, |n| {
            a.seq = n as i64 + 1;
            Ok(stored::line(&a)?)
        })?;
        Ok(a)
    }

    /// Cuts a partial last line from answers.jsonl and from each chat file. A crash in the
    /// middle of a write leaves it. It fails on a bad line that is not the last one.
    pub fn repair(&self, id: &str) -> Result<()> {
        let answers = self.file(id, "answers.jsonl")?;
        let _lock = self.lock();
        let mut paths = Vec::new();
        if let Ok(entries) = fs::read_dir(self.dir(id).join("chat")) {
            paths.extend(entries.flatten().map(|e| e.path()));
            paths.retain(|p| p.to_string_lossy().ends_with(".jsonl"));
            paths.sort();
        }
        paths.push(answers);
        for path in paths {
            let data = match fs::read(&path) {
                Ok(data) => data,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            let (_, good) = scan_log(&data).map_err(|e| {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                Error::Other(format!("{name}: {e}"))
            })?;
            if good < data.len() {
                File::options()
                    .write(true)
                    .open(&path)?
                    .set_len(good as u64)?;
            }
        }
        Ok(())
    }

    /// Reads answers.jsonl. It drops a partial last line and fails on a gap in `seq`.
    pub fn load_answers(&self, id: &str) -> Result<Vec<Answer>> {
        let answers: Vec<Answer> = read_lines(&fs::read(self.file(id, "answers.jsonl")?)?)?;
        for (i, a) in answers.iter().enumerate() {
            if a.seq != i as i64 + 1 {
                return Err(Error::Other(format!(
                    "answers.jsonl: want seq {}, got {}",
                    i + 1,
                    a.seq
                )));
            }
        }
        Ok(answers)
    }

    fn chat_path(&self, id: &str, decision: &str) -> Result<PathBuf> {
        check_id(id)?;
        check_decision(decision)?;
        Ok(self.dir(id).join("chat").join(format!("{decision}.jsonl")))
    }

    pub fn append_chat(&self, id: &str, decision: &str, e: &ChatEntry) -> Result<()> {
        let path = self.chat_path(id, decision)?;
        let _lock = self.lock();
        append_line(&path, |_| Ok(stored::line(e)?))
    }

    /// The chat log of a decision. A missing file gives an empty list.
    pub fn load_chat(&self, id: &str, decision: &str) -> Result<Vec<ChatEntry>> {
        match fs::read(self.chat_path(id, decision)?) {
            Ok(data) => read_lines(&data),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }
}

/// Writes the files of a new session directory and returns the token.
fn fill(dir: &Path, s: &Session) -> Result<String> {
    DirBuilder::new().mode(0o700).create(dir.join("chat"))?;
    let token = encode(
        &random::<32>()?,
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_",
        6,
    );
    write_new(&dir.join("session.json"), &stored::indented(s)?)?;
    write_new(&dir.join("token"), format!("{token}\n").as_bytes())?;
    write_new(&dir.join("answers.jsonl"), b"")?;
    Ok(token)
}

#[cfg(test)]
#[path = "store_test.rs"]
mod tests;
