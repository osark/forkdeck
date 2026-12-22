//! Opens the URL of a session in the native window or in a browser tab.

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use forkdeck_core::quoted::quote;

use crate::appimage;
use crate::window::launch;

/// The window modes.
pub const APP: &str = "app";
pub const TAB: &str = "tab";
pub const NONE: &str = "none";

/// What opened: the mode that was used and the name of the browser.
#[derive(Debug, PartialEq, Eq)]
pub struct Opened {
    pub used: &'static str,
    pub name: &'static str,
}

const NOTHING: Opened = Opened {
    used: NONE,
    name: "",
};

/// Opens a URL in a window. Tests use a fake.
pub trait Launcher {
    /// Opens `url` in the mode `app`, `tab`, `none`, or "" for the default. Mode `none`
    /// opens nothing. It adds to `warnings` why it did not use the first choice.
    fn open(&self, url: &str, mode: &str, warnings: &mut Vec<String>) -> Result<Opened, String>;
}

/// Starts a real window or browser process and does not wait for it to close.
pub struct System {
    /// A PATH-style list. `None` means `PATH`.
    pub path: Option<OsString>,
    pub data_dir: PathBuf,
    /// The program of the window process. `None` means this program.
    pub program: Option<PathBuf>,
}

impl System {
    pub fn new(data_dir: PathBuf) -> System {
        System {
            path: None,
            data_dir,
            program: None,
        }
    }

    /// Starts `window <id>`, or `window --empty` for the `/empty` page, and waits until it
    /// is ready. The token is not an argument.
    fn native(&self, url: &str) -> Result<(), String> {
        let id = match url.split_once("/s/") {
            Some((_, rest)) => rest.split(['#', '?']).next().unwrap_or_default(),
            None if url.ends_with("/empty") => "--empty",
            None => return Err("the URL names no session".to_string()),
        };
        let program = match &self.program {
            Some(program) => program.clone(),
            None => appimage::program().map_err(|e| e.to_string())?,
        };
        let mut command = Command::new(program);
        command
            .args(["window", id])
            .env("FORKDECK_DATA_DIR", &self.data_dir);
        appimage::clean(&mut command);
        launch::start(command, launch::LIMIT)
    }
}

impl Launcher for System {
    fn open(&self, url: &str, mode: &str, warnings: &mut Vec<String>) -> Result<Opened, String> {
        if mode == APP || mode.is_empty() {
            match self.native(url) {
                Ok(()) => {
                    return Ok(Opened {
                        used: APP,
                        name: "native",
                    });
                }
                Err(reason) => warnings.push(format!("no native window: {reason}")),
            }
        }
        let path = self.path.clone().or_else(|| std::env::var_os("PATH"));
        let (opened, program) = plan(path.unwrap_or_default(), mode)?;
        if let Some(program) = program {
            let mut command = Command::new(program);
            appimage::clean(&mut command);
            command
                .arg(url)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        Ok(opened)
    }
}

/// Says what to run for a tab. `app` comes here when the native window failed.
fn plan(path: OsString, mode: &str) -> Result<(Opened, Option<PathBuf>), String> {
    match mode {
        NONE => return Ok((NOTHING, None)),
        APP | TAB | "" => {}
        _ => return Err(format!("unknown window mode {}", quote(mode))),
    }
    let program = std::env::split_paths(&path)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join("xdg-open"))
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| !m.is_dir() && m.permissions().mode() & 0o111 != 0)
        })
        .ok_or("no browser found: open the URL by hand")?;
    let opened = Opened {
        used: TAB,
        name: "xdg-open",
    };
    Ok((opened, Some(program)))
}

#[cfg(test)]
#[path = "launcher_test.rs"]
mod tests;
