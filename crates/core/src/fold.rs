//! Reads the input as Go reads it. Go accepts a field name in any letter case.
//! For a repeated field, the last value wins. A later `null` clears only a list or `source`.

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

/// A JSON value that keeps the order and the repeats of the object keys.
pub(crate) enum Node {
    Object(Vec<(String, Node)>),
    Array(Vec<Node>),
    Scalar(Value),
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Node;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON value")
            }
            fn visit_bool<E>(self, v: bool) -> Result<Node, E> {
                Ok(Node::Scalar(v.into()))
            }
            fn visit_i64<E>(self, v: i64) -> Result<Node, E> {
                Ok(Node::Scalar(v.into()))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Node, E> {
                Ok(Node::Scalar(v.into()))
            }
            fn visit_f64<E>(self, v: f64) -> Result<Node, E> {
                Ok(Node::Scalar(v.into()))
            }
            fn visit_str<E>(self, v: &str) -> Result<Node, E> {
                Ok(Node::Scalar(v.into()))
            }
            fn visit_unit<E>(self) -> Result<Node, E> {
                Ok(Node::Scalar(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Node, A::Error> {
                let mut out = Vec::new();
                while let Some(v) = a.next_element()? {
                    out.push(v);
                }
                Ok(Node::Array(out))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Node, A::Error> {
                let mut out = Vec::new();
                while let Some(v) = a.next_entry()? {
                    out.push(v);
                }
                Ok(Node::Object(out))
            }
        }
        d.deserialize_any(V)
    }
}

/// The field names of an object, and the shape of each field.
pub enum Shape {
    Leaf,
    List(&'static Shape),
    Object(&'static [(&'static str, Shape)]),
}

use Shape::{Leaf, List, Object};

const LINK: Shape = Object(&[("id", Leaf), ("on", Leaf)]);
const TERM: Shape = Object(&[("term", Leaf), ("definition", Leaf)]);
const ROW: Shape = Object(&[("row", Leaf), ("text", Leaf), ("tag", Leaf)]);
const IMPLICATION: Shape = Object(&[("id", Leaf), ("option", Leaf)]);
const CHOICE: Shape = Object(&[
    ("key", Leaf),
    ("label", Leaf),
    ("summary", Leaf),
    ("blast_radius", List(&ROW)),
    ("reversibility", Leaf),
    ("recommended", Leaf),
    ("against", Leaf),
    ("irreversible", List(&Leaf)),
    ("implies", List(&IMPLICATION)),
]);
const DECISION: Shape = Object(&[
    ("id", Leaf),
    ("title", Leaf),
    ("statement", Leaf),
    ("why", Leaf),
    ("sources", List(&Leaf)),
    ("kind", Leaf),
    ("tier", Leaf),
    ("origin", Leaf),
    ("origin_note", Leaf),
    ("status", Leaf),
    ("preset_answer", Leaf),
    ("depends_on", List(&LINK)),
    ("evidence", Leaf),
    ("glossary", List(&TERM)),
    ("options", List(&CHOICE)),
]);
const FLAG: Shape = Object(&[("kind", Leaf), ("match", Leaf)]);
pub(crate) const ANSWER: Shape = Object(&[
    ("seq", Leaf),
    ("at", Leaf),
    ("decision", Leaf),
    ("action", Leaf),
    ("option", Leaf),
    ("author", Leaf),
    ("note", Leaf),
    ("owner", Leaf),
    ("blocks", Leaf),
    ("implied_by", Leaf),
    ("confirmed", Leaf),
    ("next_step", Leaf),
    ("rescan", Leaf),
]);
pub(crate) const CHAT: Shape = Object(&[
    ("turn", Leaf),
    ("role", Leaf),
    ("at", Leaf),
    ("quick", Leaf),
    ("term", Leaf),
    ("text", Leaf),
    ("ai_session", Leaf),
    ("mode", Leaf),
    ("flag", FLAG),
    ("error", Leaf),
]);
pub(crate) const SESSION: Shape = Object(&[
    ("schema", Leaf),
    ("title", Leaf),
    ("input", Leaf),
    ("ticket", Leaf),
    ("mode", Leaf),
    ("author", Leaf),
    (
        "source",
        Object(&[("claude_session_id", Leaf), ("cwd", Leaf)]),
    ),
    ("decisions", List(&DECISION)),
]);

/// Go also folds the long s and the Kelvin sign to ASCII letters.
fn fold(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '\u{17f}' => 's',
            '\u{212a}' => 'k',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Gives each key its field name. `unknown` gets the first key with no field.
pub(crate) fn canonical(node: Node, shape: &Shape, unknown: &mut Option<String>) -> Value {
    match node {
        Node::Scalar(v) => v,
        Node::Array(a) => {
            let inner = match shape {
                List(inner) => inner,
                _ => &Leaf,
            };
            a.into_iter()
                .map(|n| canonical(n, inner, unknown))
                .collect()
        }
        Node::Object(o) => {
            let mut out = Map::new();
            for (key, n) in o {
                let Object(fields) = shape else {
                    // A wrong type. The typed reader refuses it.
                    out.insert(key, canonical(n, &Leaf, unknown));
                    continue;
                };
                let want = fold(&key);
                let Some((name, inner)) = fields.iter().find(|(f, _)| *f == want) else {
                    unknown.get_or_insert(key);
                    continue;
                };
                let v = canonical(n, inner, unknown);
                if v.is_null() && !matches!(inner, List(_)) && !matches!(*name, "source" | "flag") {
                    out.entry(*name).or_insert(v);
                } else {
                    out.insert((*name).into(), v);
                }
            }
            Value::Object(out)
        }
    }
}
