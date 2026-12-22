//! The tab cases of the Go `browser` tests.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use tempfile::TempDir;

use super::*;

fn fake_bin(names: &[&str]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for name in names {
        let file = dir.path().join(name);
        fs::write(&file, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        settle(&file);
    }
    dir
}

/// Waits until the kernel lets this process run a script that it just wrote. Another
/// test thread can fork while the file is open for writing. Until that child calls
/// `exec`, a start of the script fails with "Text file busy".
fn settle(script: &Path) {
    while let Err(e) = Command::new(script).output() {
        assert_eq!(e.kind(), ErrorKind::ExecutableFileBusy, "{e}");
        std::thread::yield_now();
    }
}

fn planned(names: &[&str], mode: &str) -> Result<(Opened, Option<PathBuf>), String> {
    let dir = fake_bin(names);
    plan(dir.path().into(), mode)
}

#[test]
fn test_plan_default_falls_back_to_tab() {
    let (opened, program) = planned(&["xdg-open"], "").unwrap();
    assert_eq!((opened.used, opened.name), ("tab", "xdg-open"));
    assert!(program.unwrap().ends_with("xdg-open"));
}

#[test]
fn test_plan_tab_ignores_chromium() {
    let (opened, _) = planned(&["chromium", "xdg-open"], "tab").unwrap();
    assert_eq!((opened.used, opened.name), ("tab", "xdg-open"));
}

#[test]
fn test_plan_none() {
    let (opened, program) = planned(&["chromium"], "none").unwrap();
    assert_eq!((opened, program), (NOTHING, None));
}

#[test]
fn test_plan_no_browser() {
    assert!(planned(&[], "tab").is_err());
}

#[test]
fn test_plan_bad_mode() {
    assert!(planned(&["xdg-open"], "popup").is_err());
}

#[test]
fn test_app_opens_the_native_window() {
    let dir = fake_bin(&["window"]);
    let program = dir.path().join("window");
    // The arguments must be `window <id>`, with no token.
    let script = "#!/bin/sh\n[ \"$*\" = 'window 20261221-1402-k3f9' ] && echo ready\n";
    fs::write(&program, script).unwrap();
    settle(&program);
    let mut system = System::new(dir.path().into());
    system.program = Some(program);
    system.path = Some(dir.path().into());
    let url = "http://127.0.0.1:1/s/20261221-1402-k3f9#secret";
    let mut warnings = Vec::new();
    let opened = system.open(url, "", &mut warnings).unwrap();
    assert_eq!((opened.used, opened.name), ("app", "native"));
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn test_app_falls_back_to_a_tab() {
    let dir = fake_bin(&["xdg-open", "window"]);
    let mut system = System::new(dir.path().into());
    system.program = Some(dir.path().join("window"));
    system.path = Some(dir.path().into());
    let url = "http://127.0.0.1:1/s/20261221-1402-k3f9#secret";
    let mut warnings = Vec::new();
    let opened = system.open(url, "app", &mut warnings).unwrap();
    assert_eq!((opened.used, opened.name), ("tab", "xdg-open"));
    assert_eq!(
        warnings,
        ["no native window: the window process ended before it was ready"]
    );
}

#[test]
fn test_app_opens_the_empty_window() {
    let dir = fake_bin(&["window"]);
    let program = dir.path().join("window");
    let script = "#!/bin/sh\n[ \"$*\" = 'window --empty' ] && echo ready\n";
    fs::write(&program, script).unwrap();
    settle(&program);
    let mut system = System::new(dir.path().into());
    system.program = Some(program);
    system.path = Some(dir.path().into());
    let mut warnings = Vec::new();
    let opened = system
        .open("http://127.0.0.1:1/empty", "", &mut warnings)
        .unwrap();
    assert_eq!((opened.used, opened.name), ("app", "native"));
    assert!(warnings.is_empty(), "{warnings:?}");
}
