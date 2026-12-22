use forkdeck_core::model::Answer;

use super::rig_test::{Rig, first_line, fixed_time, session};
use super::{EXIT_NOT_FOUND, EXIT_OK, EXIT_USAGE, app};

/// Makes a session at `minute` and returns its ID.
fn made(r: &Rig, minute: u32) -> String {
    let store = r.store();
    let (id, _) = store
        .create(&session("minimal"), fixed_time(minute))
        .unwrap();
    id
}

#[test]
fn test_app_opens_the_newest_session() {
    let mut r = Rig::new();
    let _old = made(&r, 1);
    let new = made(&r, 2);
    assert_eq!(r.run(app::run, &[]), EXIT_OK, "{}", r.errb());
    assert_eq!(first_line(&r.out()), new);
    assert!(r.out().contains("opened an app window: fake-browser"));
    assert!(r.seen.urls.borrow()[0].contains(&format!("/s/{new}#")));
}

#[test]
fn test_app_opens_a_closed_session() {
    let mut r = Rig::new();
    let _old = made(&r, 1);
    let new = made(&r, 2);
    let handoff = Answer {
        seq: 1,
        action: "handoff".into(),
        next_step: "apply".into(),
        ..Answer::default()
    };
    r.answer(&new, handoff);
    assert_eq!(r.run(app::run, &[]), EXIT_OK, "{}", r.errb());
    assert_eq!(first_line(&r.out()), new);
}

#[test]
fn test_app_with_no_session() {
    let mut r = Rig::new();
    assert_eq!(r.run(app::run, &[]), EXIT_NOT_FOUND);
    assert_eq!(r.errb(), "error: no session exists\n");
    let urls = r.seen.urls.borrow();
    assert_eq!(urls.len(), 1);
    assert!(urls[0].starts_with("http://127.0.0.1:") && urls[0].ends_with("/empty"));
}

#[test]
fn test_app_takes_no_argument() {
    let mut r = Rig::new();
    assert_eq!(r.run(app::run, &["x"]), EXIT_USAGE);
    assert!(r.seen.urls.borrow().is_empty());
}
