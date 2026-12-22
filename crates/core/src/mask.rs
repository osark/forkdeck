//! Masks the home directory and secret patterns.

use std::sync::LazyLock;

use regex::Regex;

use crate::model::Session;

const MASKED: &str = "[masked]";

// The space class is the ASCII `\s` of Go.
static SECRETS: LazyLock<[(Regex, &str); 6]> = LazyLock::new(|| {
    [
        (
            r"-----BEGIN[\s\S]*?-----END [A-Z ]+-----|-----BEGIN[\s\S]*",
            MASKED,
        ),
        (r"github_pat_[A-Za-z0-9_]{10,}", MASKED),
        (r"ghp_[A-Za-z0-9]{20,}", MASKED),
        (r"sk-[A-Za-z0-9_-]{16,}", MASKED),
        (r"AKIA[0-9A-Z]{16}", MASKED),
        (
            r"(password|token)=[^\t\n\f\r \[][^\t\n\f\r ]*",
            "${1}=[masked]",
        ),
    ]
    .map(|(re, repl)| (Regex::new(re).unwrap(), repl))
});

fn is_name_char(b: u8) -> bool {
    matches!(b, b'.' | b'_' | b'-') || b.is_ascii_alphanumeric()
}

/// Replaces the home directory prefix with `~` and masks secret patterns.
/// Returns the new text and the kinds of change ("home path", "secret").
pub fn mask_string(s: &str, home: &str) -> (String, Vec<&'static str>) {
    let mut kinds = Vec::new();
    let mut s = s.to_string();
    let home = home.trim_end_matches('/');
    if !home.is_empty() && s.contains(home) {
        let mut out = String::new();
        let mut changed = false;
        let mut rest = s.as_str();
        while let Some(i) = rest.find(home) {
            out.push_str(&rest[..i]);
            rest = &rest[i + home.len()..];
            if rest.bytes().next().is_some_and(is_name_char) {
                out.push_str(home);
            } else {
                out.push('~');
                changed = true;
            }
        }
        out.push_str(rest);
        s = out;
        if changed {
            kinds.push("home path");
        }
    }
    let mut secret = false;
    for (re, repl) in SECRETS.iter() {
        if re.is_match(&s) {
            s = re.replace_all(&s, *repl).into_owned();
            secret = true;
        }
    }
    if secret {
        kinds.push("secret");
    }
    (s, kinds)
}

/// Masks each text field in place, except `source.cwd`, which never reaches the ledger.
/// Returns one warning for each masked field. A warning never holds the masked text (FR-021).
pub fn mask_session(s: &mut Session, home: &str) -> Vec<String> {
    let mut warns = Vec::new();
    let mut m = |name: String, p: &mut String| {
        let (out, kinds) = mask_string(p, home);
        if !kinds.is_empty() {
            *p = out;
            warns.push(format!("{name}: masked {}", kinds.join(" and ")));
        }
    };
    m("session.title".into(), &mut s.title);
    m("session.input".into(), &mut s.input);
    m("session.ticket".into(), &mut s.ticket);
    m("session.author".into(), &mut s.author);
    for d in &mut s.decisions {
        let id = &d.id;
        m(format!("{id}.title"), &mut d.title);
        m(format!("{id}.statement"), &mut d.statement);
        m(format!("{id}.why"), &mut d.why);
        for (j, src) in d.sources.iter_mut().enumerate() {
            m(format!("{id}.sources[{j}]"), src);
        }
        m(format!("{id}.origin_note"), &mut d.origin_note);
        m(format!("{id}.evidence"), &mut d.evidence);
        for (j, g) in d.glossary.iter_mut().enumerate() {
            m(format!("{id}.glossary[{j}].term"), &mut g.term);
            m(format!("{id}.glossary[{j}].definition"), &mut g.definition);
        }
        for (j, o) in d.options.iter_mut().enumerate() {
            let p = format!("{id}.options[{j}]");
            m(format!("{p}.label"), &mut o.label);
            m(format!("{p}.summary"), &mut o.summary);
            m(format!("{p}.against"), &mut o.against);
            for (k, r) in o.blast_radius.iter_mut().flatten().enumerate() {
                m(format!("{p}.blast_radius[{k}].text"), &mut r.text);
            }
            for (k, text) in o.irreversible.iter_mut().enumerate() {
                m(format!("{p}.irreversible[{k}]"), text);
            }
        }
    }
    warns
}
