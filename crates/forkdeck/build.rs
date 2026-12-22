//! Writes the table of the UI files that `server/assets.rs` embeds.

use std::{env, fs, path::PathBuf};

fn main() {
    let dist = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../ui/dist");
    println!("cargo::rerun-if-changed={}", dist.display());
    if !dist.join("index.html").is_file() {
        println!("cargo::error=The UI is not built. Run `make ui` first.");
        return;
    }
    let mut files: Vec<_> = fs::read_dir(&dist)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    let mut table = String::from("&[\n");
    for path in files {
        let name = path.file_name().unwrap().to_str().unwrap();
        let full = path.to_str().unwrap();
        table += &format!("    ({name:?}, include_bytes!({full:?})),\n");
    }
    table += "]\n";
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("assets.rs");
    fs::write(out, table).unwrap();
    tauri_build::build();
}
