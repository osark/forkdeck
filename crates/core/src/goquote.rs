//! The `%q` format of Go (`strconv.Quote`). Rust `{:?}` differs for some characters.

use std::fmt::Write;
use std::sync::LazyLock;

use regex::Regex;

/// The characters that Go calls printable: letters, marks, numbers,
/// punctuation, symbols, and the ASCII space.
static PRINTABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\p{M}\p{N}\p{P}\p{S} ]$").unwrap());

/// Returns `s` in double quotes, escaped as Go escapes it.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        let n = u32::from(c);
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x0b' => out.push_str("\\v"),
            _ if PRINTABLE.is_match(c.encode_utf8(&mut [0; 4])) => out.push(c),
            _ if n < 0x20 || n == 0x7f => write!(out, "\\x{n:02x}").unwrap(),
            _ if n < 0x10000 => write!(out, "\\u{n:04x}").unwrap(),
            _ => write!(out, "\\U{n:08x}").unwrap(),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::quote;

    // Each expected value is the output of Go `fmt.Sprintf("%q", in)`.
    #[test]
    fn quotes_as_go_does() {
        let cases = [
            ("sharding", r#""sharding""#),
            ("a\"b\\c", r#""a\"b\\c""#),
            ("\x07\x08\x0c\n\r\t\x0b", r#""\a\b\f\n\r\t\v""#),
            ("\0\x1b\x7f", r#""\x00\x1b\x7f""#),
            ("é 日 € 'x'", "\"é 日 € 'x'\""),
            (
                "\u{a0}\u{200b}\u{2028}\u{feff}",
                r#""\u00a0\u200b\u2028\ufeff""#,
            ),
            ("e\u{301}", "\"e\u{301}\""),
            ("\u{e000}\u{10ffff}", r#""\ue000\U0010ffff""#),
        ];
        for (input, want) in cases {
            assert_eq!(quote(input), want, "input {input:?}");
        }
    }
}
