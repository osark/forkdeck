//! Forkdeck: one binary for the command line, the server, and the window.

use std::io::IsTerminal;
use std::process::ExitCode;

mod ai;
mod appimage;
mod cli;
mod server;
mod store;
mod window;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    // A double click on the AppImage gives no arguments and no terminal.
    if args.is_empty() && appimage::file().is_some() && !std::io::stdin().is_terminal() {
        args.push("app".to_string());
    }
    // The bundled WebKit starts its helper programs with paths relative to the mount,
    // so the window process stays there.
    if args.first().is_none_or(|cmd| cmd != "window") {
        appimage::enter_caller_dir();
    }
    ExitCode::from(cli::run(&args))
}
