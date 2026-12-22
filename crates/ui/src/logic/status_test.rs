use super::events::ApiError;
use super::status::*;

fn kind(status: u16) -> FailKind {
    fail_kind(Some(&ApiError {
        status,
        message: "no".into(),
        irreversible: Vec::new(),
    }))
}

#[test]
fn maps_the_status_to_a_kind() {
    assert_eq!(kind(401), FailKind::Auth);
    assert_eq!(kind(403), FailKind::Auth);
    assert_eq!(kind(404), FailKind::Missing);
    assert_eq!(kind(500), FailKind::Server);
    assert_eq!(fail_kind(None), FailKind::Network);
}

#[test]
fn picks_the_screen() {
    assert_eq!(screen_of(false, 0, None), Screen::Loading);
    assert_eq!(screen_of(false, 0, Some(FailKind::Auth)), Screen::Error);
    assert_eq!(screen_of(true, 0, None), Screen::Empty);
    assert_eq!(screen_of(true, 3, Some(FailKind::Network)), Screen::Ready);
}

#[test]
fn focus_command_names_the_session() {
    assert_eq!(focus_command("abc123"), "forkdeck focus abc123");
    assert_eq!(focus_command(""), "forkdeck list");
}
