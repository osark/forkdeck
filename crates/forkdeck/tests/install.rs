//! Runs `forkdeck install` with a temporary home.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const BINARY: &str = env!("CARGO_BIN_EXE_forkdeck");
const APP: &str = ".local/lib/forkdeck";
const PROGRAM: &str = ".local/lib/forkdeck/forkdeck";
const LINK: &str = ".local/bin/forkdeck";
const DESKTOP: &str = ".local/share/applications/net.arkdev.Forkdeck.desktop";
const ICON: &str = ".local/share/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg";
const SKILL: &str = ".claude/skills/forkdeck/SKILL.md";

fn write(path: &Path, text: &str, mode: u32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// Each entry below `dir`: its mode, its time, and its content.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, (u32, i64, i64, Vec<u8>)> {
    let mut all = BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(path) = todo.pop() {
        let meta = fs::symlink_metadata(&path).unwrap();
        let content = if meta.is_dir() {
            todo.extend(fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            Vec::new()
        } else if meta.is_symlink() {
            fs::read_link(&path)
                .unwrap()
                .into_os_string()
                .into_encoded_bytes()
        } else {
            fs::read(&path).unwrap()
        };
        let name = path.strip_prefix(dir).unwrap().to_path_buf();
        all.insert(
            name,
            (meta.mode(), meta.mtime(), meta.mtime_nsec(), content),
        );
    }
    all
}

struct Rig {
    home: TempDir,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            home: TempDir::new().unwrap(),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.home.path().join(name)
    }

    fn install(&self) -> Output {
        Command::new(BINARY)
            .arg("install")
            .env_clear()
            .env("HOME", self.home.path())
            .output()
            .unwrap()
    }

    /// Runs the install, which must succeed, and returns its output.
    fn installed(&self) -> String {
        let out = self.install();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn refused(&self, target: &str) {
        let before = snapshot(self.home.path());
        let out = self.install();
        assert_eq!(out.status.code(), Some(1), "{target}");
        let err = String::from_utf8_lossy(&out.stderr);
        let path = self.path(target);
        assert!(err.contains(path.to_str().unwrap()), "{target}: {err}");
        assert_eq!(snapshot(self.home.path()), before, "{target}");
    }
}

#[test]
fn a_first_install_writes_each_target() {
    let rig = Rig::new();
    let out = rig.installed();
    let program = rig.path(PROGRAM);
    assert!(out.contains(&format!("installed: {}", program.display())));
    assert_eq!(fs::read(&program).unwrap(), fs::read(BINARY).unwrap());
    assert_eq!(fs::read_link(rig.path(LINK)).unwrap(), program);
    assert!(rig.path(APP).join(".forkdeck-bundle").is_file());
    let desktop = fs::read_to_string(rig.path(DESKTOP)).unwrap();
    let exec = format!("\nExec=\"{}\" app\n", program.display());
    assert!(desktop.contains(&exec), "{desktop}");
    assert!(rig.path(ICON).is_file());
    assert!(rig.path(SKILL).is_file());
}

#[test]
fn a_second_install_replaces_the_app() {
    let rig = Rig::new();
    rig.installed();
    write(&rig.path(PROGRAM), "old app", 0o755);
    rig.installed();
    assert_eq!(
        fs::read(rig.path(PROGRAM)).unwrap(),
        fs::read(BINARY).unwrap()
    );
}

#[test]
fn a_foreign_target_stops_the_install() {
    // The app directory, without the marker.
    let rig = Rig::new();
    write(&rig.path(APP).join("file"), "x", 0o644);
    rig.refused(APP);
    // The command, as a file and as a link to another program.
    let rig = Rig::new();
    write(&rig.path(LINK), "x", 0o755);
    rig.refused(LINK);
    let rig = Rig::new();
    fs::create_dir_all(rig.path(".local/bin")).unwrap();
    symlink("/bin/true", rig.path(LINK)).unwrap();
    rig.refused(LINK);
    // The desktop entry, the icon, and the skill file.
    for target in [DESKTOP, ICON, SKILL] {
        let rig = Rig::new();
        write(&rig.path(target), "[Desktop Entry]\n", 0o644);
        rig.refused(target);
    }
}
