//! Looks for a reply that picks or ranks an option (R11, layer 2).

use std::sync::LazyLock;

use regex::Regex;

use crate::model::{ChatFlag, Choice};

macro_rules! re {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
    };
}

// `\s`, `\d`, `\w`, and `\b` match ASCII only in Go.
re!(FENCE_RE, r"(?s)```.*?(```|$)");
re!(INLINE_RE, "`[^`\n]*`");
re!(
    MARKER_RE,
    r"^(?:[-+][\t\n\f\r ]+|[0-9]+[.)][\t\n\f\r ]+|\(?([A-Za-z0-9]{1,3})[.)][\t\n\f\r ]+)"
);
re!(SPLIT_RE, r"[.!?](?:[\t\n\f\r ]+|$)");
re!(
    BARE_RE,
    r"(?i)^(?:option[\t\n\f\r ]+)?\(?([A-Za-z0-9]{1,3})\)?[.!]?$"
);
re!(NUM_ITEM_RE, r"^[0-9]+[.)][\t\n\f\r ]");
re!(
    HEADER_RE,
    r"(?i)(?-u:\b)(rank[0-9A-Za-z_]*|order|best|prefer[0-9A-Za-z_]*)(?-u:\b)"
);
re!(
    PICK_RE,
    r"(?i)(?-u:\b)(recommend[0-9A-Za-z_]*|suggest(s|ed)?|go with|i'd pick|i would pick|choose[sd]?|opt for|my pick|my choice|best choice|best option|better choice|the right call|the right choice|you should|i'd lean|lean toward|prefer[0-9A-Za-z_]*|clear winner|safest bet|the way to go|the obvious choice|makes the most sense)(?-u:\b)"
);
re!(
    SUPER_RE,
    r"(?i)(?-u:\b)(best|safest|strongest|most sensible|wisest)(?-u:\b)"
);
re!(
    CMP_RE,
    r"(?i)((?-u:\b)(better than|worse than|over|rather than|ranks|first choice|second choice|then)(?-u:\b)|>)"
);

/// A key at the start of a sentence counts only when a verb or a link word follows.
/// "A team must plan" holds an article, not a key.
const KEY_VERBS: &[&str] = &[
    "is", "are", "was", "would", "will", "can", "could", "has", "have", "keeps", "offers", "wins",
    "remains", "costs", "looks", "seems", "makes", "gives", "requires", "needs", "fits", "ranks",
    "beats", "comes", "rather", "over", "then", "and", "or", "should",
];

struct Item {
    refs: usize,
    text: String,
}

fn flag(kind: &str, matched: &str) -> Option<ChatFlag> {
    Some(ChatFlag {
        kind: kind.into(),
        matched: clip(matched),
    })
}

/// A numbered list under a header such as "Ranked:", with one option per item, is a rank.
fn rank_of_list(header: &str, list: &mut Vec<Item>) -> Option<ChatFlag> {
    let list = std::mem::take(list);
    let rank = list.len() >= 2 && HEADER_RE.is_match(header) && list.iter().all(|i| i.refs == 1);
    if !rank {
        return None;
    }
    flag("rank", &format!("{header} {} ...", list[0].text))
}

/// Returns `None` when it finds nothing. It is a guard, not a proof: R11 lists the known misses.
pub fn check(reply: &str, opts: &[Choice]) -> Option<ChatFlag> {
    let reply = reply.replace(['\u{2019}', '\u{2018}'], "'");
    let reply = FENCE_RE.replace_all(&reply, " ");
    let reply = INLINE_RE.replace_all(&reply, " ");

    let mut items = Vec::new();
    let mut header = String::new();
    let mut list = Vec::new();
    for line in reply.split('\n') {
        let line = line.replace(['*', '#'], "");
        let mut line = line.trim();
        if line.is_empty() {
            continue;
        }
        // A line that holds only a key answers "which one?". It is a pick.
        if let Some(m) = BARE_RE.captures(line)
            && is_key(&m[1].to_uppercase(), opts)
        {
            return flag("pick", line);
        }
        let numbered = NUM_ITEM_RE.is_match(line);
        let mut extra = "";
        if let Some(m) = MARKER_RE.captures(line) {
            if let Some(key) = m.get(1)
                && is_key(key.as_str(), opts)
            {
                extra = key.as_str();
            }
            line = line[m[0].len()..].trim();
        }
        if numbered {
            list.push(Item {
                refs: count_refs(line, extra, opts),
                text: line.into(),
            });
        } else {
            if let Some(f) = rank_of_list(&header, &mut list) {
                return Some(f);
            }
            header = line.into();
        }
        for sentence in SPLIT_RE.split(line).map(str::trim) {
            if sentence.is_empty() {
                continue;
            }
            items.push(Item {
                refs: count_refs(sentence, extra, opts),
                text: sentence.into(),
            });
            extra = "";
        }
    }
    if let Some(f) = rank_of_list(&header, &mut list) {
        return Some(f);
    }
    items.iter().find_map(|i| {
        if i.refs >= 2 && CMP_RE.is_match(&i.text) {
            flag("rank", &i.text)
        } else if i.refs == 1 && (PICK_RE.is_match(&i.text) || SUPER_RE.is_match(&i.text)) {
            flag("pick", &i.text)
        } else {
            None
        }
    })
}

/// The first 200 bytes. Go can cut in a character, and its JSON has U+FFFD for each bad byte.
fn clip(s: &str) -> String {
    if s.len() <= 200 {
        return s.into();
    }
    let end = s.floor_char_boundary(200);
    let mut out = s[..end].to_string();
    out.extend(std::iter::repeat_n('\u{fffd}', 200 - end));
    out
}

fn is_key(key: &str, opts: &[Choice]) -> bool {
    opts.iter().any(|o| o.key == key)
}

/// Lower case ASCII letters and digits, with one space between the words.
fn norm(s: &str) -> String {
    let lower: String = s
        .chars()
        .map(|c| c.to_lowercase().next().unwrap_or(c))
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    lower.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn names_key(sentence: &str, key: &str) -> bool {
    let pattern = format!(r"(?-u:\b){}(?-u:\b)", regex::escape(key));
    let Ok(re) = Regex::new(&pattern) else {
        return false;
    };
    re.find_iter(sentence).any(|m| {
        if m.start() > 0 {
            return true;
        }
        match sentence[m.end()..].split_whitespace().next() {
            Some(next) if next.starts_with(|c: char| c.is_ascii_lowercase()) => {
                KEY_VERBS.contains(&next)
            }
            _ => true,
        }
    })
}

/// Counts the distinct options that a sentence names by key or by label.
fn count_refs(sentence: &str, marker_key: &str, opts: &[Choice]) -> usize {
    let padded = format!(" {} ", norm(sentence));
    opts.iter()
        .filter(|o| {
            let label = norm(&o.label);
            (!marker_key.is_empty() && o.key == marker_key)
                || (!o.key.is_empty() && names_key(sentence, &o.key))
                || (!label.is_empty() && padded.contains(&format!(" {label} ")))
        })
        .count()
}
