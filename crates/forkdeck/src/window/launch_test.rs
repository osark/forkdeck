use std::process::Command;
use std::time::{Duration, Instant};

use super::launch::{LIMIT, start};

fn fake(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script]);
    command
}

#[test]
fn test_ready() {
    let begin = Instant::now();
    assert_eq!(start(fake("echo ready; exec sleep 2"), LIMIT), Ok(()));
    assert!(
        begin.elapsed() < Duration::from_secs(2),
        "it waited for the end"
    );
}

#[test]
fn test_exit_before_ready() {
    for script in ["exit 101", "echo other"] {
        let error = start(fake(script), LIMIT).unwrap_err();
        assert_eq!(error, "the window process ended before it was ready");
    }
}

#[test]
fn test_never_ready() {
    let begin = Instant::now();
    let limit = Duration::from_millis(200);
    let error = start(fake("exec sleep 30"), limit).unwrap_err();
    assert!(error.starts_with("the window was not ready"), "{error}");
    assert!(begin.elapsed() < Duration::from_secs(10));
}

#[test]
fn test_no_program() {
    assert!(start(Command::new("/nonexistent/forkdeck"), LIMIT).is_err());
}
