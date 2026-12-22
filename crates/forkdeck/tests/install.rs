//! Runs `packaging/install` with a temporary home and a fake bundle.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const APP: &str = ".local/lib/forkdeck";
const LINK: &str = ".local/bin/forkdeck";
const DESKTOP: &str = ".local/share/applications/net.arkdev.Forkdeck.desktop";
const ICON: &str = ".local/share/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg";
const SKILL: &str = ".claude/skills/forkdeck/SKILL.md";
const OLD: &str = ".local/share/decidemux/sessions";
const NEW: &str = ".local/share/forkdeck/sessions";

fn packaging() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging")
}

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
    bundle: TempDir,
}

impl Rig {
    fn new() -> Rig {
        let rig = Rig {
            home: TempDir::new().unwrap(),
            bundle: TempDir::new().unwrap(),
        };
        let bundle = rig.bundle.path();
        let copy = |from: &str, to: &str, mode| {
            let text = fs::read_to_string(packaging().join(from)).unwrap();
            write(&bundle.join(to), &text, mode);
        };
        write(&bundle.join(".forkdeck-bundle"), "forkdeck\n", 0o644);
        write(&bundle.join(".forkdeck-release"), "0.1.0 test\n", 0o644);
        // The fake app: `show ID` fails for a session that holds the word `damaged`.
        write(
            &bundle.join("bin/forkdeck"),
            "#!/bin/sh\n! grep -q damaged \"$FORKDECK_DATA_DIR/sessions/$2/session.json\"\n",
            0o755,
        );
        copy("install", "install", 0o755);
        copy(
            "net.arkdev.Forkdeck.desktop",
            "share/applications/net.arkdev.Forkdeck.desktop",
            0o644,
        );
        copy(
            "net.arkdev.Forkdeck.svg",
            "share/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg",
            0o644,
        );
        copy("SKILL.md", "share/forkdeck/skill/SKILL.md", 0o644);
        rig
    }

    fn path(&self, name: &str) -> PathBuf {
        self.home.path().join(name)
    }

    fn session(&self, root: &str, id: &str, text: &str) {
        let file = self.path(root).join(id).join("session.json");
        write(&file, text, 0o600);
    }

    fn install(&self) -> Output {
        Command::new(self.bundle.path().join("install"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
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
    let binary = rig.path(APP).join("bin/forkdeck");
    assert!(out.contains(&format!("installed: {}", binary.display())));
    assert!(
        out.contains("copied sessions: 0"),
        "no old directory: {out}"
    );
    assert_eq!(fs::read_link(rig.path(LINK)).unwrap(), binary);
    assert!(rig.path(APP).join(".forkdeck-bundle").is_file());
    let desktop = fs::read_to_string(rig.path(DESKTOP)).unwrap();
    let exec = format!("\nExec=\"{}\" app\n", binary.display());
    assert!(desktop.contains(&exec), "{desktop}");
    assert!(rig.path(ICON).is_file());
    assert!(rig.path(SKILL).is_file());
    assert!(!rig.path(NEW).exists());
}

#[test]
fn a_second_install_replaces_the_app_and_keeps_the_sessions() {
    let rig = Rig::new();
    rig.session(OLD, "one", "{}");
    rig.installed();
    rig.session(NEW, "one", "{\"changed\":true}");
    write(&rig.path(APP).join("extra"), "old app", 0o644);
    let sessions = snapshot(&rig.path(NEW));
    assert!(rig.installed().contains("copied sessions: 0"));
    assert!(!rig.path(APP).join("extra").exists());
    assert_eq!(snapshot(&rig.path(NEW)), sessions);
    let left: Vec<_> = fs::read_dir(rig.path(".local/lib"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, ["forkdeck"]);
}

#[test]
fn old_sessions_are_copied_and_the_old_directory_does_not_change() {
    let rig = Rig::new();
    rig.session(OLD, "good", "{}");
    rig.session(OLD, "bad", "damaged");
    rig.session(OLD, "both", "{\"old\":true}");
    rig.session(NEW, "both", "{\"new\":true}");
    // A stopped install leaves this.
    rig.session(NEW, ".import-good", "half");
    let old = rig.path(".local/share/decidemux");
    let before = snapshot(&old);
    let out = rig.installed();
    assert!(out.contains("copied sessions: 2"), "{out}");
    assert!(
        out.contains("damaged session (the copy is kept): bad"),
        "{out}"
    );
    assert!(!out.contains("kept): good"), "{out}");
    assert_eq!(snapshot(&old), before);
    let new = rig.path(NEW);
    assert_eq!(
        snapshot(&new.join("good")),
        snapshot(&rig.path(OLD).join("good"))
    );
    assert!(new.join("bad/session.json").is_file());
    let both = fs::read_to_string(new.join("both/session.json")).unwrap();
    assert_eq!(both, "{\"new\":true}");
    assert!(!new.join(".import-good").exists());
}

#[test]
fn a_session_that_cannot_be_copied_does_not_stop_the_install() {
    let rig = Rig::new();
    rig.session(OLD, "good", "{}");
    rig.session(OLD, "locked", "{}");
    let file = rig.path(OLD).join("locked/session.json");
    fs::set_permissions(file, fs::Permissions::from_mode(0o000)).unwrap();
    let out = rig.installed();
    assert!(out.contains("session not copied: locked"), "{out}");
    assert!(out.contains("copied sessions: 1"), "{out}");
    assert!(!rig.path(NEW).join("locked").exists());
    assert!(!rig.path(NEW).join(".import-locked").exists());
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

#[test]
fn an_equal_icon_passes_the_owner_check() {
    let rig = Rig::new();
    let icon = fs::read_to_string(packaging().join("net.arkdev.Forkdeck.svg")).unwrap();
    write(&rig.path(ICON), &icon, 0o644);
    rig.installed();
}

#[test]
fn a_bad_path_or_bundle_changes_nothing() {
    let rig = Rig::new();
    let out = Command::new(rig.bundle.path().join("install"))
        .env("HOME", rig.home.path())
        .env("FORKDECK_INSTALL_PREFIX", "relative")
        .current_dir(rig.home.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    fs::remove_file(rig.bundle.path().join(".forkdeck-release")).unwrap();
    assert_eq!(rig.install().status.code(), Some(2));
    assert_eq!(fs::read_dir(rig.home.path()).unwrap().count(), 0);
}
