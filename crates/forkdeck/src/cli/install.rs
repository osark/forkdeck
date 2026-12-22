//! `forkdeck install`: puts the app, the command, the desktop entry, the icon, and the
//! skill file in place for this user. It needs no administrator rights and no network.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use super::{EXIT_OK, EXIT_USAGE, EXIT_WRITE, Env};
use crate::appimage;

const DESKTOP: &str = include_str!("../../../../packaging/net.arkdev.Forkdeck.desktop");
const ICON: &str = include_str!("../../../../packaging/net.arkdev.Forkdeck.svg");
const SKILL: &str = include_str!("../../../../packaging/SKILL.md");

/// The file that marks the app directory as ours.
const MARKER: &str = ".forkdeck-bundle";

/// The targets of one install.
struct Targets {
    app: PathBuf,
    link: PathBuf,
    share: PathBuf,
    desktop: PathBuf,
    icon: PathBuf,
    skill: PathBuf,
}

impl Targets {
    fn from_env(var: impl Fn(&str) -> Option<OsString>) -> Result<Targets, String> {
        let var = |name| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = var("HOME");
        let under_home = |name| home.as_ref().map(|h| h.join(name));
        let prefix = var("FORKDECK_INSTALL_PREFIX")
            .or_else(|| under_home(".local"))
            .ok_or("no install directory: set HOME")?;
        let share = var("XDG_DATA_HOME").unwrap_or_else(|| prefix.join("share"));
        let claude = var("CLAUDE_CONFIG_DIR")
            .or_else(|| under_home(".claude"))
            .ok_or("no Claude directory: set HOME")?;
        for path in [&prefix, &share, &claude] {
            let bytes = path.as_os_str().as_bytes();
            if !path.is_absolute() || bytes.contains(&b'\n') || bytes.contains(&b'\r') {
                return Err(format!(
                    "path is not absolute, or has a line break: '{}'",
                    path.display()
                ));
            }
        }
        Ok(Targets {
            app: prefix.join("lib/forkdeck"),
            link: prefix.join("bin/forkdeck"),
            desktop: share.join("applications/net.arkdev.Forkdeck.desktop"),
            icon: share.join("icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg"),
            skill: claude.join("skills/forkdeck/SKILL.md"),
            share,
        })
    }

    /// Returns the first target that exists and is not ours.
    fn foreign(&self) -> Option<&Path> {
        let exists = |p: &Path| p.symlink_metadata().is_ok();
        let plain = |p: &Path| p.symlink_metadata().is_ok_and(|m| m.is_file());
        let has_line = |p: &Path, line: &str| {
            plain(p) && fs::read_to_string(p).is_ok_and(|t| t.lines().any(|l| l == line))
        };
        let managed = has_line(&self.desktop, "X-Forkdeck-Managed=true");

        let app_ours = self.app.symlink_metadata().is_ok_and(|m| m.is_dir())
            && self.app.join(MARKER).is_file();
        let link_ours = fs::read_link(&self.link).is_ok_and(|to| to.starts_with(&self.app));
        let icon_ours = plain(&self.icon)
            && (managed || fs::read(&self.icon).is_ok_and(|b| b == ICON.as_bytes()));
        let skill_ours = has_line(&self.skill, "<!-- forkdeck-managed -->");

        [
            (&self.app, app_ours),
            (&self.link, link_ours),
            (&self.desktop, managed),
            (&self.icon, icon_ours),
            (&self.skill, skill_ours),
        ]
        .into_iter()
        .find(|(path, ours)| exists(path) && !ours)
        .map(|(path, _)| path.as_path())
    }

    /// Writes each target. `source` is the program to install.
    fn write(&self, source: &Path) -> io::Result<PathBuf> {
        for target in [&self.link, &self.desktop, &self.icon, &self.skill] {
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir)?;
            }
        }
        fs::create_dir_all(&self.app)?;
        fs::write(self.app.join(MARKER), "forkdeck\n")?;

        // Copy first, then rename: a running app and a failed copy keep the old file.
        let program = self.app.join("forkdeck");
        let part = self.app.join(".forkdeck.part");
        let copied = fs::copy(source, &part)
            .and_then(|_| fs::set_permissions(&part, fs::Permissions::from_mode(0o755)))
            .and_then(|()| fs::rename(&part, &program));
        if copied.is_err() {
            let _ = fs::remove_file(&part);
        }
        copied?;

        let next = self.link.with_extension("part");
        let _ = fs::remove_file(&next);
        symlink(&program, &next)?;
        fs::rename(&next, &self.link)?;

        write_file(&self.desktop, &desktop_entry(&program))?;
        write_file(&self.icon, ICON)?;
        // GTK ignores an icon cache that is older than its theme directory. Without this,
        // an old cache hides the new icon.
        let theme = self.share.join("icons/hicolor");
        fs::File::open(theme)?.set_modified(std::time::SystemTime::now())?;
        write_file(&self.skill, SKILL)?;
        Ok(program)
    }
}

/// Writes a new file and renames it over the target.
fn write_file(path: &Path, text: &str) -> io::Result<()> {
    let part = path.with_extension("part");
    fs::write(&part, text)?;
    fs::set_permissions(&part, fs::Permissions::from_mode(0o644))?;
    fs::rename(&part, path)
}

/// The desktop entry with the full path of the program.
fn desktop_entry(program: &Path) -> String {
    // The quoting rules of the desktop entry specification for one Exec argument.
    let mut path = program.to_string_lossy().replace('\\', r"\\\\");
    for c in ['"', '`', '$'] {
        path = path.replace(c, &format!(r"\\{c}"));
    }
    let path = path.replace('%', "%%");
    DESKTOP
        .lines()
        .map(|line| match line.starts_with("Exec=") {
            true => format!("Exec=\"{path}\" app\n"),
            false => format!("{line}\n"),
        })
        .collect()
}

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    if !args.is_empty() {
        env.complain("usage: forkdeck install");
        return EXIT_USAGE;
    }
    let targets = match Targets::from_env(|name| std::env::var_os(name)) {
        Ok(targets) => targets,
        Err(e) => return env.fail(EXIT_USAGE, e),
    };
    if let Some(path) = targets.foreign() {
        let message = format!("Forkdeck does not own {}. Nothing changed.", path.display());
        return env.fail(EXIT_USAGE, message);
    }
    match appimage::program().and_then(|source| targets.write(&source)) {
        Ok(program) => {
            env.say(format_args!("installed: {}", program.display()));
            EXIT_OK
        }
        Err(e) => env.fail(EXIT_WRITE, format_args!("cannot install: {e}")),
    }
}
