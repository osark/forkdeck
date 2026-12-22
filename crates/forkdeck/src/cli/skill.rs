//! `forkdeck skill`. It prints the agent instructions. With `--schema` it prints the input
//! schema instead.

use std::io::Write;

use super::{EXIT_OK, EXIT_USAGE, Env};

pub const TEXT: &str = include_str!("../../assets/skill.md");
pub const SCHEMA: &str = include_str!("../../assets/session.schema.json");

pub fn run(env: &mut Env, args: &[String]) -> u8 {
    let text = match args {
        [] => TEXT,
        [flag] if flag == "--schema" => SCHEMA,
        _ => {
            env.complain("usage: forkdeck skill [--schema]");
            return EXIT_USAGE;
        }
    };
    let _ = env.out.write_all(text.as_bytes());
    EXIT_OK
}
