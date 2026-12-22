use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load(p: &Path) -> Value {
    serde_json::from_slice(&fs::read(p).unwrap()).unwrap()
}

fn schema() -> Value {
    load(&root().join("crates/forkdeck/assets/session.schema.json"))
}

fn json_files(dir: &str) -> Vec<PathBuf> {
    fs::read_dir(root().join(dir))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect()
}

#[test]
fn matches_the_contract() {
    let mut ours = schema();
    let mut contract = load(&root().join("specs/001-decidemux/contracts/session.schema.json"));
    for v in [&mut ours, &mut contract] {
        for key in ["$id", "title", "description"] {
            v.as_object_mut().unwrap().remove(key);
        }
    }
    assert_eq!(ours, contract);
}

// The validator checks the cross-item rules. The schema checks the field rules.
// A file with the name schema-*.json breaks a field rule, so the schema must fail it.
// The other invalid files break a cross-item rule only, so the schema must pass them.
#[test]
fn accepts_and_refuses_the_testdata() {
    let validator = jsonschema::draft202012::new(&schema()).unwrap();
    let mut valid = 0;
    for f in json_files("testdata") {
        let input = load(&f);
        // A session file has a "decisions" key.
        if input.get("decisions").is_some() {
            let errs: Vec<String> = validator
                .iter_errors(&input)
                .map(|e| e.to_string())
                .collect();
            assert!(errs.is_empty(), "{}: {errs:?}", f.display());
            valid += 1;
        }
    }
    assert!(valid > 0);
    for f in json_files("testdata/invalid") {
        let name = f.file_name().unwrap().to_str().unwrap();
        let field_rule = name.starts_with("schema-");
        assert_eq!(validator.is_valid(&load(&f)), !field_rule, "{name}");
    }
}
