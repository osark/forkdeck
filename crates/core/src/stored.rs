//! The stored files. Go and Forkdeck must write and read the same bytes (FR-014).

use std::io::{self, Write};

use serde::Serialize;
use serde::de::{Deserialize, DeserializeOwned};
use serde_json::ser::{CompactFormatter, Formatter, PrettyFormatter, Serializer};

use crate::fold::{ANSWER, CHAT, Node, SESSION, Shape, canonical};
use crate::model::{Answer, ChatEntry, Session};

/// A type that has a file form.
pub trait Stored: DeserializeOwned + Default + sealed::Fields {}
impl Stored for Session {}
impl Stored for Answer {}
impl Stored for ChatEntry {}

mod sealed {
    use super::*;

    pub trait Fields {
        const FIELDS: &'static Shape;
    }
    impl Fields for Session {
        const FIELDS: &'static Shape = &SESSION;
    }
    impl Fields for Answer {
        const FIELDS: &'static Shape = &ANSWER;
    }
    impl Fields for ChatEntry {
        const FIELDS: &'static Shape = &CHAT;
    }
}

/// Reads a stored value as Go does: field names in any case, unknown fields ignored.
pub fn read<T: Stored>(data: &[u8]) -> serde_json::Result<T> {
    let text = String::from_utf8_lossy(data);
    let node: Node = serde_json::from_str(&text)?;
    let value = canonical(node, T::FIELDS, &mut None);
    Ok(Option::<T>::deserialize(value)?.unwrap_or_default())
}

/// Go writes these characters of a string as `\u` escapes.
struct GoFormatter<F>(F);

impl<F: Formatter> Formatter for GoFormatter<F> {
    fn write_string_fragment<W: ?Sized + Write>(&mut self, w: &mut W, s: &str) -> io::Result<()> {
        let mut from = 0;
        for (i, c) in s.char_indices() {
            if matches!(c, '<' | '>' | '&' | '\u{2028}' | '\u{2029}') {
                w.write_all(&s.as_bytes()[from..i])?;
                write!(w, "\\u{:04x}", c as u32)?;
                from = i + c.len_utf8();
            }
        }
        w.write_all(&s.as_bytes()[from..])
    }

    fn begin_array<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_array(w)
    }
    fn end_array<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_array(w)
    }
    fn begin_array_value<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_array_value(w, first)
    }
    fn end_array_value<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_array_value(w)
    }
    fn begin_object<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_object(w)
    }
    fn end_object<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_object(w)
    }
    fn begin_object_key<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_object_key(w, first)
    }
    fn begin_object_value<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_object_value(w)
    }
    fn end_object_value<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_object_value(w)
    }
}

fn write(value: &impl Serialize, f: impl Formatter) -> serde_json::Result<Vec<u8>> {
    let mut out = Vec::new();
    value.serialize(&mut Serializer::with_formatter(&mut out, GoFormatter(f)))?;
    out.push(b'\n');
    Ok(out)
}

/// One line of a jsonl file, as Go `json.Marshal`, with the newline.
pub fn line(value: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    write(value, CompactFormatter)
}

/// The content of session.json, as Go `json.MarshalIndent`, with the newline.
pub fn indented(value: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    write(value, PrettyFormatter::new())
}
