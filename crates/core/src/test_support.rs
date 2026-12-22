use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Answer, Session};
use crate::validate::parse;

pub fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

pub fn read(path: &str) -> Vec<u8> {
    fs::read(testdata().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn load_fixture(name: &str) -> Session {
    parse(&read(&format!("{name}.json"))).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

pub fn load_answers(name: &str) -> Vec<Answer> {
    let text = String::from_utf8(read(&format!("{name}.answers.jsonl"))).unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}
