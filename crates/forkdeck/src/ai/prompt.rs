//! The text that goes to the AI.

use std::fs::{DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use forkdeck_core::goquote::quote;
use forkdeck_core::mask::mask_string;
use forkdeck_core::model::Decision;

/// The value of `--append-system-prompt` (R11, layer 1).
pub const SYSTEM_PROMPT: &str = r#"You answer questions about one decision for a person who must decide.
Explain facts, terms, and trade-offs in plain English.
Do not pick, rank, or recommend an option.
If asked which option is best, say what each option is good for and what it costs.
Do not edit files. Do not run commands.
End each reply with: "The choice is yours.""#;

fn quick_text(quick: &str) -> Option<&'static str> {
    Some(match quick {
        "explain" => "Explain this decision in simple words. What does each option mean?",
        "what_breaks" => "What can break with each option?",
        "who_affected" => "Who or what else is affected by this decision?",
        "more_detail" => "Give more detail on the statement and the evidence.",
        _ => return None,
    })
}

/// The short card text that starts each question.
pub fn header(d: &Decision) -> String {
    let mut b = format!(
        "Decision {}: {}\nStatement: {}\nOptions:\n",
        d.id, d.title, d.statement
    );
    for o in &d.options {
        b += &format!("- {}: {}\n", o.key, o.label);
    }
    b
}

/// The final question text. `quick`, `key`, and `term` come from the chips.
pub fn question(
    d: &Decision,
    quick: &str,
    key: &str,
    term: &str,
    text: &str,
) -> Result<String, String> {
    let q = match quick {
        "" if text.trim().is_empty() => {
            return Err("a question needs text or a quick chip".into());
        }
        "" => text.trim().to_string(),
        "what_if" => {
            if key.is_empty() || !d.options.iter().any(|o| o.key == key) {
                return Err("what_if needs a valid option key".into());
            }
            format!("What happens if I pick option {key}?")
        }
        "term" => {
            if term.trim().is_empty() {
                return Err("term needs a term".into());
            }
            format!(
                "Explain the term {} in the context of this decision.",
                quote(term.trim())
            )
        }
        _ => quick_text(quick)
            .ok_or_else(|| format!("unknown quick question {}", quote(quick)))?
            .to_string(),
    };
    Ok(format!("{}\n{q}", header(d)))
}

/// Writes `ai/card-<Dxx>.md` under the session directory. The text holds no home path.
pub fn write_card(session_dir: &Path, d: &Decision) -> io::Result<PathBuf> {
    let dir = session_dir.join("ai");
    DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    let mut text = header(d);
    if !d.why.is_empty() {
        text += &format!("Why: {}\n", d.why);
    }
    if !d.evidence.is_empty() {
        text += &format!("Evidence: {}\n", d.evidence);
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let (text, _) = mask_string(&text, &home);
    let path = dir.join(format!("card-{}.md", d.id));
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&path)?
        .write_all(text.as_bytes())?;
    Ok(path)
}
