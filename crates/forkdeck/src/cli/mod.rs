//! The commands.

use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;

pub mod app;
pub mod args;
pub mod client;
pub mod focus;
pub mod install;
pub mod launcher;
pub mod list;
pub mod open;
pub mod serve;
pub mod show;
pub mod skill;
pub mod summary;

#[cfg(test)]
mod app_test;
#[cfg(test)]
mod focus_test;
#[cfg(test)]
mod list_test;
#[cfg(test)]
mod open_test;
#[cfg(test)]
mod rig_test;
#[cfg(test)]
mod show_test;
#[cfg(test)]
mod skill_test;

/// Exit codes.
pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 1;
pub const EXIT_INVALID: u8 = 2;
pub const EXIT_NOT_FOUND: u8 = 3;
pub const EXIT_SERVER: u8 = 4;
pub const EXIT_WRITE: u8 = 5;

const USAGE: &str = "usage: forkdeck <command>

commands:
  open   open a session
  show   show a session
  list   list sessions
  focus  focus a session window
  app    open the newest session
  serve  run the server
  skill  print the skill text
  install  install for this user
";

/// What the commands need from the outside. Tests replace each field.
pub struct Env {
    pub data_dir: PathBuf,
    pub launcher: Box<dyn launcher::Launcher>,
    /// Starts a detached server.
    pub spawn: Box<dyn Fn() -> io::Result<()>>,
    /// How long to wait for the server.
    pub wait: Duration,
    pub out: Box<dyn Write>,
    pub err: Box<dyn Write>,
}

impl Env {
    fn new(data_dir: PathBuf) -> Env {
        let dir = data_dir.clone();
        Env {
            launcher: Box::new(launcher::System::new(data_dir.clone())),
            data_dir,
            spawn: Box::new(move || client::spawn_self(&dir)),
            wait: Duration::from_secs(3),
            out: Box::new(io::stdout()),
            err: Box::new(io::stderr()),
        }
    }

    /// Writes one line to stdout. A closed pipe is not an error.
    fn say(&mut self, line: impl std::fmt::Display) {
        let _ = writeln!(self.out, "{line}");
    }

    /// Writes one line to stderr.
    fn complain(&mut self, line: impl std::fmt::Display) {
        let _ = writeln!(self.err, "{line}");
    }

    /// Writes `error: <e>` and returns the exit code.
    fn fail(&mut self, code: u8, e: impl std::fmt::Display) -> u8 {
        self.complain(format_args!("error: {e}"));
        code
    }

    fn json(&mut self, value: &impl Serialize) -> u8 {
        let Ok(mut line) = serde_json::to_vec(value) else {
            return EXIT_WRITE;
        };
        line.push(b'\n');
        match self.out.write_all(&line).and_then(|()| self.out.flush()) {
            Ok(()) => EXIT_OK,
            Err(_) => EXIT_WRITE,
        }
    }
}

/// Runs one command line without the program name. It returns the exit code.
pub fn run(args: &[String]) -> u8 {
    let Some((cmd, rest)) = args.split_first() else {
        eprint!("{USAGE}");
        return EXIT_USAGE;
    };
    let dir = match crate::store::data_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_WRITE;
        }
    };
    let command: fn(&mut Env, &[String]) -> u8 = match cmd.as_str() {
        "open" => open::run,
        "app" => app::run,
        "serve" => return serve::run(rest),
        "window" => return crate::window::run::run(rest),
        "show" => show::run,
        "list" => list::run,
        "focus" => focus::run,
        "skill" => skill::run,
        "install" => install::run,
        _ => {
            eprintln!(
                "forkdeck: unknown command {}",
                forkdeck_core::quoted::quote(cmd)
            );
            eprint!("{USAGE}");
            return EXIT_USAGE;
        }
    };
    command(&mut Env::new(dir), rest)
}
