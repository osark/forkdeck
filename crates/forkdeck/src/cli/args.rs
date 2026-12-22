//! Arguments. `Flags` takes `-name value`, `--name value`, and `--name=value`.

use forkdeck_core::quoted::quote;

/// The flags of `open`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct OpenFlags {
    pub input: String,
    pub window: String,
    pub json: bool,
    pub resume: String,
}

const OPEN_USAGE: &str = "Usage of open:
  -input string
    \tsession input file
  -json
    \tprint one JSON document
  -resume string
    \topen the window of an existing session
  -window string
    \tapp, tab, or none
";

/// Reads the flags of `open`. An error holds the text for stderr. It is empty if the
/// command line holds a word that is not a flag.
pub fn open_flags(args: &[String]) -> Result<OpenFlags, String> {
    let mut flags = OpenFlags::default();
    let bad = |message: String| format!("{message}\n{OPEN_USAGE}");
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--" {
            return match rest.next() {
                Some(_) => Err(String::new()),
                None => Ok(flags),
            };
        }
        let Some(name) = arg.strip_prefix('-').filter(|n| !n.is_empty()) else {
            return Err(String::new());
        };
        let name = name.strip_prefix('-').unwrap_or(name);
        if name.is_empty() || name.starts_with(['-', '=']) {
            return Err(bad(format!("bad flag syntax: {arg}")));
        }
        let (name, value) = match name.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (name, None),
        };
        let field = match name {
            "json" => {
                flags.json = match value {
                    None => true,
                    Some("1" | "t" | "T" | "true" | "TRUE" | "True") => true,
                    Some("0" | "f" | "F" | "false" | "FALSE" | "False") => false,
                    Some(v) => {
                        return Err(bad(format!(
                            "invalid boolean value {} for -json: parse error",
                            quote(v)
                        )));
                    }
                };
                continue;
            }
            "input" => &mut flags.input,
            "window" => &mut flags.window,
            "resume" => &mut flags.resume,
            "h" | "help" => return Err(OPEN_USAGE.to_string()),
            _ => return Err(bad(format!("flag provided but not defined: -{name}"))),
        };
        *field = match value {
            Some(value) => value.to_string(),
            None => match rest.next() {
                Some(next) => next.clone(),
                None => return Err(bad(format!("flag needs an argument: -{name}"))),
            },
        };
    }
    Ok(flags)
}

/// Separates `--json` from positional words, so "show <id> --json" works. Any other flag
/// gives `None`.
pub fn split(args: &[String]) -> Option<(Vec<&str>, bool)> {
    let mut words = Vec::new();
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" | "-json" => json = true,
            a if a.starts_with('-') => return None,
            a => words.push(a),
        }
    }
    Some((words, json))
}

#[cfg(test)]
#[path = "args_test.rs"]
mod tests;
