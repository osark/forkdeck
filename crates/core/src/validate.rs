//! Decodes and checks the input. Each error has the form
//! `<decision id>.<field path>: <problem>`.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;

use crate::fold::{Node, SESSION, canonical};
use crate::goquote::quote;
use crate::model::{Choice, Decision, SCHEMA_VERSION, Session};

static ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Z]{1,3}[0-9]{2,3}$").unwrap());

const MODES: &[&str] = &["triage", "all-one-by-one", "blockers-only"];
const KINDS: &[&str] = &["decision", "assumption"];
const TIERS: &[&str] = &["T1", "T2", "T3"];
const ORIGINS: &[&str] = &[
    "user-decided",
    "claude-proposed",
    "document-stated",
    "unknown",
];
const STATUSES: &[&str] = &["pending", "decided", "verified"];
const REVS: &[&str] = &["easy", "costly", "one-way"];
const TAGS: &[&str] = &["estimated", "verified", "unknown"];

/// Decodes the input, applies defaults, and checks it. Returns all errors.
pub fn parse(data: &[u8]) -> Result<Session, Vec<String>> {
    let fail = |e: String| vec![format!("input: {e}")];
    // Go replaces bad UTF-8 and does not refuse it.
    let text = String::from_utf8_lossy(data);
    let mut de = serde_json::Deserializer::from_str(&text);
    let node = Node::deserialize(&mut de).map_err(|e| fail(e.to_string()))?;
    let mut unknown = None;
    let value = canonical(node, &SESSION, &mut unknown);
    let read: Option<Session> = Option::deserialize(value).map_err(|e| fail(e.to_string()))?;
    if let Some(name) = unknown {
        return Err(fail(format!("json: unknown field {}", quote(&name))));
    }
    de.end()
        .map_err(|_| fail("extra data after the JSON value".into()))?;
    let mut s = read.unwrap_or_default();
    let default = |field: &mut String, value: &str| {
        if field.is_empty() {
            *field = value.into();
        }
    };
    default(&mut s.ticket, "none");
    default(&mut s.mode, "triage");
    default(&mut s.author, "the user");
    for d in &mut s.decisions {
        default(&mut d.status, "pending");
    }
    let errs = validate(&s);
    if errs.is_empty() { Ok(s) } else { Err(errs) }
}

#[derive(Default)]
struct Errors(Vec<String>);

impl Errors {
    fn add(&mut self, prefix: &str, path: &str, problem: impl AsRef<str>) {
        self.0
            .push(format!("{prefix}.{path}: {}", problem.as_ref()));
    }

    fn one_of(&mut self, prefix: &str, path: &str, value: &str, set: &[&str]) {
        if !set.contains(&value) {
            self.add(prefix, path, format!("must be one of {}", set.join(", ")));
        }
    }

    fn length(&mut self, prefix: &str, path: &str, value: &str, max: usize) -> bool {
        let ok = (1..=max).contains(&value.chars().count());
        if !ok {
            self.add(prefix, path, format!("must have 1 to {max} characters"));
        }
        ok
    }

    fn required(&mut self, prefix: &str, path: &str, value: &str) {
        if value.is_empty() {
            self.add(prefix, path, "required");
        }
    }
}

/// The ID of a decision, or its position when the ID is empty.
fn prefix_of(d: &Decision, i: usize) -> String {
    if d.id.is_empty() {
        format!("decisions[{i}]")
    } else {
        d.id.clone()
    }
}

/// Checks the field rules and the cross-item rules. Returns all errors.
pub fn validate(s: &Session) -> Vec<String> {
    let mut x = Errors::default();
    if s.schema != SCHEMA_VERSION {
        x.add("session", "schema", format!("must be {SCHEMA_VERSION}"));
    }
    x.length("session", "title", &s.title, 120);
    x.required("session", "input", &s.input);
    if !s.mode.is_empty() {
        x.one_of("session", "mode", &s.mode, MODES);
    }
    let n = s.decisions.len();
    if !(1..=60).contains(&n) {
        x.add(
            "session",
            "decisions",
            format!("must have 1 to 60 items, got {n}"),
        );
    }
    let mut index = HashMap::new();
    for (i, d) in s.decisions.iter().enumerate() {
        let p = prefix_of(d, i);
        if !ID_RE.is_match(&d.id) {
            x.add(&p, "id", "must match ^[A-Z]{1,3}[0-9]{2,3}$");
        } else if index.contains_key(d.id.as_str()) {
            x.add(&p, "id", "duplicate of an earlier decision");
        } else {
            index.insert(d.id.as_str(), i);
        }
    }
    for (i, d) in s.decisions.iter().enumerate() {
        check_decision(&mut x, s, d, &prefix_of(d, i), &index);
    }
    check_cycles(&mut x, s, &index);
    x.0
}

fn check_decision(
    x: &mut Errors,
    s: &Session,
    d: &Decision,
    p: &str,
    index: &HashMap<&str, usize>,
) {
    x.length(p, "title", &d.title, 80);
    x.required(p, "statement", &d.statement);
    if d.sources.is_empty() {
        x.add(p, "sources", "needs at least 1 source");
    }
    for (j, src) in d.sources.iter().enumerate() {
        if src.is_empty() {
            x.add(p, &format!("sources[{j}]"), "must not be empty");
        }
    }
    x.one_of(p, "kind", &d.kind, KINDS);
    x.one_of(p, "tier", &d.tier, TIERS);
    x.one_of(p, "origin", &d.origin, ORIGINS);
    x.one_of(p, "status", &d.status, STATUSES);
    if d.status == "decided" && d.preset_answer.is_empty() {
        x.add(p, "preset_answer", "required when status is decided");
    }
    if !d.preset_answer.is_empty() && !has_key(d, &d.preset_answer) {
        x.add(
            p,
            "preset_answer",
            format!("option {} not found", d.preset_answer),
        );
    }
    for (j, l) in d.depends_on.iter().enumerate() {
        let path = format!("depends_on[{j}]");
        if l.id == d.id {
            x.add(
                p,
                &format!("{path}.id"),
                "a decision cannot depend on itself",
            );
            continue;
        }
        let Some(&k) = index.get(l.id.as_str()) else {
            x.add(
                p,
                &format!("{path}.id"),
                format!("unknown decision {}", l.id),
            );
            continue;
        };
        for key in &l.on {
            if !has_key(&s.decisions[k], key) {
                x.add(
                    p,
                    &format!("{path}.on"),
                    format!("option {key} not found on {}", l.id),
                );
            }
        }
    }
    for (j, g) in d.glossary.iter().enumerate() {
        let path = format!("glossary[{j}].term");
        if x.length(p, &path, &g.term, 60)
            && !d.statement.contains(&g.term)
            && !d.why.contains(&g.term)
        {
            x.add(
                p,
                &path,
                format!("{} is not in statement or why", quote(&g.term)),
            );
        }
        x.required(p, &format!("glossary[{j}].definition"), &g.definition);
    }
    let n = d.options.len();
    if !(2..=9).contains(&n) {
        x.add(p, "options", format!("must have 2 to 9 items, got {n}"));
    }
    let mut recommended = 0;
    for (j, o) in d.options.iter().enumerate() {
        let path = format!("options[{j}]");
        // Past "Z", Go goes on with the next code points.
        let want = u32::try_from(j)
            .ok()
            .and_then(|j| char::from_u32(u32::from('A') + j))
            .unwrap_or(char::REPLACEMENT_CHARACTER)
            .to_string();
        if o.key != want {
            x.add(
                p,
                &format!("{path}.key"),
                format!("want {want}, got {}", o.key),
            );
        }
        x.length(p, &format!("{path}.label"), &o.label, 80);
        x.required(p, &format!("{path}.summary"), &o.summary);
        x.one_of(p, &format!("{path}.reversibility"), &o.reversibility, REVS);
        for (k, r) in o.blast_radius.iter().flatten().enumerate() {
            let rp = format!("{path}.blast_radius[{k}]");
            x.length(p, &format!("{rp}.row"), &r.row, 40);
            x.required(p, &format!("{rp}.text"), &r.text);
            if !r.tag.is_empty() {
                x.one_of(p, &format!("{rp}.tag"), &r.tag, TAGS);
            }
        }
        let first = &d.options[0];
        if j > 0 && rows_of(o) != rows_of(first) {
            x.add(
                p,
                &format!("{path}.blast_radius"),
                format!(
                    "rows differ from option {} (want {}; got {})",
                    first.key,
                    rows_of(first),
                    rows_of(o)
                ),
            );
        }
        if o.recommended {
            recommended += 1;
            if recommended > 1 {
                x.add(
                    p,
                    &format!("{path}.recommended"),
                    "only one option can be recommended",
                );
            }
            if o.against.is_empty() {
                x.add(
                    p,
                    &format!("{path}.against"),
                    "required when recommended is true",
                );
            }
        }
        if o.reversibility == "one-way" && o.irreversible.is_empty() {
            x.add(
                p,
                &format!("{path}.irreversible"),
                "required when reversibility is one-way",
            );
        }
        let mut seen = HashSet::new();
        for (k, im) in o.implies.iter().enumerate() {
            let ip = format!("{path}.implies[{k}]");
            if im.id == d.id {
                x.add(p, &format!("{ip}.id"), "a decision cannot imply itself");
                continue;
            }
            let Some(&t) = index.get(im.id.as_str()) else {
                x.add(
                    p,
                    &format!("{ip}.id"),
                    format!("unknown decision {}", im.id),
                );
                continue;
            };
            if !seen.insert(&im.id) {
                x.add(
                    p,
                    &format!("{ip}.id"),
                    format!("{} is already implied by this option", im.id),
                );
            }
            if !has_key(&s.decisions[t], &im.option) {
                x.add(
                    p,
                    &format!("{ip}.option"),
                    format!("option {} not found on {}", im.option, im.id),
                );
            }
        }
    }
}

fn has_key(d: &Decision, key: &str) -> bool {
    d.options.iter().any(|o| o.key == key)
}

fn rows_of(o: &Choice) -> String {
    let names: Vec<&str> = o
        .blast_radius
        .iter()
        .flatten()
        .map(|r| r.row.as_str())
        .collect();
    names.join(", ")
}

/// Looks for cycles in the graph of declared `depends_on` and `implies` edges.
/// An edge goes from the item that declares the link to the item it names.
fn check_cycles(x: &mut Errors, s: &Session, index: &HashMap<&str, usize>) {
    let mut graph = Graph::default();
    for (i, d) in s.decisions.iter().enumerate() {
        if index.get(d.id.as_str()) != Some(&i) {
            continue;
        }
        let edges = graph.adj.entry(d.id.as_str()).or_default();
        let known = |to: &str| to != d.id && index.contains_key(to);
        for l in d.depends_on.iter().filter(|l| known(&l.id)) {
            edges.push((&l.id, "depends_on".into()));
        }
        for (j, o) in d.options.iter().enumerate() {
            for im in o.implies.iter().filter(|im| known(&im.id)) {
                edges.push((&im.id, format!("options[{j}].implies")));
            }
        }
    }
    for d in &s.decisions {
        if index.contains_key(d.id.as_str()) && !graph.done.contains_key(d.id.as_str()) {
            graph.visit(x, &d.id);
        }
    }
}

/// Depth-first search state. `done` holds false while an item is on the stack.
#[derive(Default)]
struct Graph<'a> {
    adj: HashMap<&'a str, Vec<(&'a str, String)>>,
    done: HashMap<&'a str, bool>,
    stack: Vec<&'a str>,
    labels: Vec<String>,
}

impl<'a> Graph<'a> {
    fn visit(&mut self, x: &mut Errors, id: &'a str) {
        self.done.insert(id, false);
        self.stack.push(id);
        for (to, label) in self.adj.get(id).cloned().unwrap_or_default() {
            self.labels.push(label);
            match self.done.get(to) {
                None => self.visit(x, to),
                Some(false) => {
                    let start = self.stack.iter().rposition(|n| *n == to).unwrap_or(0);
                    let mut path = self.stack[start..].to_vec();
                    path.push(to);
                    x.add(
                        path[0],
                        &self.labels[start],
                        format!("cycle {}", path.join(" -> ")),
                    );
                }
                Some(true) => {}
            }
            self.labels.pop();
        }
        self.stack.pop();
        self.done.insert(id, true);
    }
}
