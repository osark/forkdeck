//! Forkdeck: one binary for the command line, the server, and the window.

use std::process::ExitCode;

mod ai;
mod cli;
mod server;
mod store;
mod window;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    ExitCode::from(cli::run(&args))
}
