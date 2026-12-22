use std::fs;
use std::path::{Path, PathBuf};

use crate::validate::parse;

fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn invalid_files(suffix: &str) -> Vec<PathBuf> {
    fs::read_dir(testdata().join("invalid"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_str().unwrap().ends_with(suffix))
        .collect()
}

fn lines(p: &Path) -> Vec<String> {
    let text = fs::read_to_string(p).unwrap();
    text.trim_end_matches('\n')
        .split('\n')
        .map(String::from)
        .collect()
}

#[test]
fn valid_minimal() {
    let s = parse(&fs::read(testdata().join("minimal.json")).unwrap()).unwrap();
    assert_eq!(
        (s.mode.as_str(), s.ticket.as_str(), s.author.as_str()),
        ("triage", "none", "the user")
    );
    assert_eq!(s.decisions[0].status, "pending");
}

#[test]
fn invalid_inputs() {
    let files = invalid_files(".json");
    assert!(files.len() >= 10, "got {} invalid files", files.len());
    for f in files {
        let mut want = lines(&f.with_extension("errors.txt"));
        let mut got = parse(&fs::read(&f).unwrap()).expect_err(f.to_str().unwrap());
        want.sort();
        got.sort();
        assert_eq!(got, want, "{}", f.display());
    }
}

#[test]
fn error_format() {
    for f in invalid_files(".errors.txt") {
        for l in lines(&f) {
            assert!(l.contains('.') && l.contains(": "), "{}: {l}", f.display());
        }
    }
}

#[test]
fn bad_json() {
    let errs = parse(br#"{"schema":"#).unwrap_err();
    assert!(
        errs.len() == 1 && errs[0].starts_with("input: "),
        "{errs:?}"
    );
}

#[test]
fn unknown_field_and_extra_data() {
    let input = br#"{"schema":"decidemux/v1","title":"t","input":"i","decisions":[{"extra":1}]}"#;
    assert_eq!(
        parse(input).unwrap_err(),
        [r#"input: json: unknown field "extra""#]
    );
    assert_eq!(
        parse(b"{} {}").unwrap_err(),
        ["input: extra data after the JSON value"]
    );
}

#[test]
fn field_names_in_another_case() {
    let text = fs::read_to_string(testdata().join("minimal.json")).unwrap();
    let other = text
        .replace("\"title\"", "\"Title\"")
        .replace("\"options\"", "\"OPTIONS\"")
        .replace("\"key\"", "\"Key\"");
    assert_ne!(text, other);
    assert_eq!(parse(other.as_bytes()), parse(text.as_bytes()));
    let last = text.replacen('{', r#"{"TITLE":"first","#, 1);
    assert_eq!(parse(last.as_bytes()), parse(text.as_bytes()));
}

#[test]
fn omitted_blast_radius_is_null() {
    let text = fs::read_to_string(testdata().join("minimal.json")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    for o in v["decisions"][0]["options"].as_array_mut().unwrap() {
        o.as_object_mut().unwrap().remove("blast_radius");
    }
    let mut s = parse(v.to_string().as_bytes()).unwrap();
    let out = serde_json::to_string(&s.decisions[0].options[0]).unwrap();
    assert!(out.contains(r#""blast_radius":null"#), "{out}");
    s.decisions[0].options[0].blast_radius = Some(Vec::new());
    let out = serde_json::to_string(&s.decisions[0].options[0]).unwrap();
    assert!(out.contains(r#""blast_radius":[]"#), "{out}");
}

#[test]
fn null_gives_the_default() {
    let input = br#"{"schema":null,"title":null,"source":null,"decisions":[null]}"#;
    let errs = parse(input).unwrap_err();
    assert!(errs.contains(&"session.schema: must be decidemux/v1".to_string()));
    assert!(errs.contains(&"decisions[0].statement: required".to_string()));
    assert!(parse(b"null").unwrap_err().len() > 1);
}
