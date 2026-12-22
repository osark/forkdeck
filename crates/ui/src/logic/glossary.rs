//! Glossary terms in a text.

pub use forkdeck_core::model::Term;

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub text: String,
    pub term: Option<Term>,
}

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// The length in bytes of `term` at the start of `src`, with no regard to case.
fn match_len(src: &str, term: &str) -> Option<usize> {
    let mut chars = src.chars();
    let mut len = 0;
    for want in term.chars() {
        let got = chars.next()?;
        if !got.to_lowercase().eq(want.to_lowercase()) {
            return None;
        }
        len += got.len_utf8();
    }
    Some(len)
}

/// Splits a text into plain parts and term parts. Longer terms win.
/// A term must not be inside a longer word.
pub fn split_terms(src: &str, glossary: &[Term]) -> Vec<Part> {
    let mut terms: Vec<&Term> = glossary
        .iter()
        .filter(|t| !t.term.trim().is_empty())
        .collect();
    terms.sort_by_key(|t| std::cmp::Reverse(t.term.chars().count()));
    let plain = |from: usize, to: usize| Part {
        text: src[from..to].to_string(),
        term: None,
    };
    if terms.is_empty() {
        return vec![plain(0, src.len())];
    }
    let mut parts = Vec::new();
    let (mut start, mut i) = (0, 0);
    while let Some(c) = src[i..].chars().next() {
        let hit = terms.iter().find_map(|&t| {
            let n = match_len(&src[i..], &t.term)?;
            let free =
                !is_word(src[..i].chars().next_back()) && !is_word(src[i + n..].chars().next());
            free.then_some((t, n))
        });
        match hit {
            Some((t, n)) => {
                if start < i {
                    parts.push(plain(start, i));
                }
                parts.push(Part {
                    text: src[i..i + n].to_string(),
                    term: Some(t.clone()),
                });
                i += n;
                start = i;
            }
            None => i += c.len_utf8(),
        }
    }
    if start < i {
        parts.push(plain(start, i));
    }
    parts
}

/// The terms in a text, in order, one time each.
#[cfg_attr(not(test), allow(dead_code))] // Only the tests use it, as in the Svelte app.
pub fn terms_of(src: &str, glossary: &[Term]) -> Vec<Term> {
    let mut seen: Vec<Term> = Vec::new();
    for t in split_terms(src, glossary)
        .into_iter()
        .filter_map(|p| p.term)
    {
        if !seen.contains(&t) {
            seen.push(t);
        }
    }
    seen
}
