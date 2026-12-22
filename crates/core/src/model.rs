//! The session types. Field order is the field order in the file.
//! A missing field and a JSON `null` both give the default, as in Go.

use serde::{Deserialize, Deserializer, Serialize};

/// The only accepted value of `Session::schema`.
pub const SCHEMA_VERSION: &str = "decidemux/v1";

pub(crate) fn nullable<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

fn nullable_list<'de, D, T>(d: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    let v = Option::<Vec<Option<T>>>::deserialize(d)?;
    Ok(v.map(|v| v.into_iter().map(Option::unwrap_or_default).collect()))
}

/// A list in which a `null` element is also the default.
fn list<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    let v: Vec<Option<T>> = nullable(d)?;
    Ok(v.into_iter().map(Option::unwrap_or_default).collect())
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// The checked input. It is written once, as session.json.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    #[serde(deserialize_with = "nullable")]
    pub schema: String,
    #[serde(deserialize_with = "nullable")]
    pub title: String,
    #[serde(deserialize_with = "nullable")]
    pub input: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub ticket: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub mode: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub author: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(deserialize_with = "list")]
    pub decisions: Vec<Decision>,
}

/// The Claude session that made the input. It never goes into the ledger.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    #[serde(deserialize_with = "nullable")]
    pub claude_session_id: String,
    #[serde(deserialize_with = "nullable")]
    pub cwd: String,
}

/// One item to decide or to confirm.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Decision {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub title: String,
    #[serde(deserialize_with = "nullable")]
    pub statement: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub why: String,
    #[serde(deserialize_with = "list")]
    pub sources: Vec<String>,
    #[serde(deserialize_with = "nullable")]
    pub kind: String,
    #[serde(deserialize_with = "nullable")]
    pub tier: String,
    #[serde(deserialize_with = "nullable")]
    pub origin: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub origin_note: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub status: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub preset_answer: String,
    #[serde(deserialize_with = "list", skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<Link>,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub evidence: String,
    #[serde(deserialize_with = "list", skip_serializing_if = "Vec::is_empty")]
    pub glossary: Vec<Term>,
    #[serde(deserialize_with = "list")]
    pub options: Vec<Choice>,
}

/// One `depends_on` edge. `on` lists the upstream option keys that keep this item relevant.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Link {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "list", skip_serializing_if = "Vec::is_empty")]
    pub on: Vec<String>,
}

/// One glossary entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Term {
    #[serde(deserialize_with = "nullable")]
    pub term: String,
    #[serde(deserialize_with = "nullable")]
    pub definition: String,
}

/// One choice of a decision. Go calls this type `Option`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    #[serde(deserialize_with = "nullable")]
    pub key: String,
    #[serde(deserialize_with = "nullable")]
    pub label: String,
    #[serde(deserialize_with = "nullable")]
    pub summary: String,
    /// `None` is written as `null`, as Go writes a nil slice.
    #[serde(deserialize_with = "nullable_list")]
    pub blast_radius: Option<Vec<Row>>,
    #[serde(deserialize_with = "nullable")]
    pub reversibility: String,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "is_false")]
    pub recommended: bool,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub against: String,
    #[serde(deserialize_with = "list", skip_serializing_if = "Vec::is_empty")]
    pub irreversible: Vec<String>,
    #[serde(deserialize_with = "list", skip_serializing_if = "Vec::is_empty")]
    pub implies: Vec<Implication>,
}

/// One line of a blast-radius table.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    #[serde(deserialize_with = "nullable")]
    pub row: String,
    #[serde(deserialize_with = "nullable")]
    pub text: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub tag: String,
}

/// Says that a pick implies an answer to another decision.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Implication {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub option: String,
}

/// One line of answers.jsonl.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    #[serde(deserialize_with = "nullable")]
    pub seq: i64,
    #[serde(deserialize_with = "nullable")]
    pub at: String,
    #[serde(deserialize_with = "nullable")]
    pub decision: String,
    #[serde(deserialize_with = "nullable")]
    pub action: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub option: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub author: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub note: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub owner: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub blocks: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub implied_by: String,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "is_false")]
    pub confirmed: bool,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub next_step: String,
    #[serde(deserialize_with = "nullable", skip_serializing_if = "is_false")]
    pub rescan: bool,
}

/// One line of chat/<Dxx>.jsonl.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatEntry {
    #[serde(deserialize_with = "nullable")]
    pub turn: i64,
    #[serde(deserialize_with = "nullable")]
    pub role: String,
    #[serde(deserialize_with = "nullable")]
    pub at: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub quick: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub term: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub text: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub ai_session: String,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flag: Option<ChatFlag>,
    #[serde(
        deserialize_with = "nullable",
        skip_serializing_if = "String::is_empty"
    )]
    pub error: String,
}

/// Marks an AI reply that picked or ranked an option (FR-026).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatFlag {
    #[serde(deserialize_with = "nullable")]
    pub kind: String,
    #[serde(rename = "match", deserialize_with = "nullable")]
    pub matched: String,
}
