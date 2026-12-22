//! What changes when the binary runs from an AppImage.

use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The AppImage file that runs this process. A child process of another AppImage inherits
/// its `APPIMAGE`, so this binary must also be in the `APPDIR` mount.
pub fn file() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    inside(
        &exe,
        std::env::var_os("APPDIR"),
        std::env::var_os("APPIMAGE"),
    )
}

fn inside(exe: &Path, dir: Option<OsString>, image: Option<OsString>) -> Option<PathBuf> {
    let dir = dir.filter(|v| !v.is_empty())?;
    let image = image.filter(|v| !v.is_empty())?;
    exe.starts_with(dir).then(|| image.into())
}

/// The program that starts this app again. A path in the AppImage mount goes away when
/// the first process stops.
pub fn program() -> io::Result<PathBuf> {
    match file() {
        Some(image) => Ok(image),
        None => std::env::current_exe(),
    }
}

/// Goes back to the directory of the caller. The AppImage starts the app in its mount.
pub fn enter_caller_dir() {
    if file().is_some()
        && let Some(dir) = std::env::var_os("OWD")
    {
        // If the directory is gone, a relative path fails with its own error.
        let _ = std::env::set_current_dir(dir);
    }
}

/// Gives a child process the environment of the caller, not the libraries of the image.
/// Another program can fail with them, and `forkdeck` adds them again when it starts.
pub fn clean(command: &mut Command) {
    let (Some(_), Some(dir)) = (file(), std::env::var_os("APPDIR")) else {
        return;
    };
    for (name, value) in changes(Path::new(&dir), std::env::vars_os()) {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
}

/// The variables to change. `None` removes the variable.
fn changes(
    dir: &Path,
    vars: impl Iterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, Option<OsString>)> {
    const ADDED: [&str; 6] = [
        "APPDIR",
        "APPIMAGE",
        "ARGV0",
        "OWD",
        "GTK_THEME",
        "PYTHONDONTWRITEBYTECODE",
    ];
    let from_image = |part: &[u8]| part.starts_with(dir.as_os_str().as_bytes());
    vars.filter_map(|(name, value)| {
        if ADDED.iter().any(|added| name == *added) {
            return Some((name, None));
        }
        let parts: Vec<&[u8]> = value.as_bytes().split(|&b| b == b':').collect();
        if !parts.iter().any(|part| from_image(part)) {
            return None;
        }
        let kept: Vec<&[u8]> = parts
            .into_iter()
            .filter(|part| !part.is_empty() && !from_image(part))
            .collect();
        let value = (!kept.is_empty()).then(|| OsString::from_vec(kept.join(&b':')));
        Some((name, value))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_child_gets_no_path_of_the_image() {
        let pair = |k: &str, v: &str| (OsString::from(k), OsString::from(v));
        let vars = [
            pair("APPDIR", "/tmp/.mount_a"),
            pair("PATH", "/tmp/.mount_a/usr/bin/:/usr/bin:/bin"),
            pair("LD_LIBRARY_PATH", "/tmp/.mount_a/usr/lib/:"),
            pair("HOME", "/home/u"),
        ];
        let changed = changes(Path::new("/tmp/.mount_a"), vars.into_iter());
        let want = |k: &str, v: Option<&str>| (OsString::from(k), v.map(OsString::from));
        assert_eq!(
            changed,
            [
                want("APPDIR", None),
                want("PATH", Some("/usr/bin:/bin")),
                want("LD_LIBRARY_PATH", None),
            ]
        );
    }

    #[test]
    fn only_a_binary_in_the_mount_uses_the_image() {
        let dir = Some(OsString::from("/tmp/.mount_a"));
        let image = Some(OsString::from("/home/u/Forkdeck.AppImage"));
        let ours = std::path::Path::new("/tmp/.mount_a/usr/bin/forkdeck");
        assert_eq!(
            inside(ours, dir.clone(), image.clone()),
            Some("/home/u/Forkdeck.AppImage".into())
        );
        let other = std::path::Path::new("/usr/bin/forkdeck");
        assert_eq!(inside(other, dir, image.clone()), None);
        assert_eq!(inside(ours, None, image), None);
    }
}
