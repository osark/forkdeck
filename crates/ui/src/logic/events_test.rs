use super::events::*;

#[test]
fn skips_pings_and_keeps_a_partial_block() {
    let (events, rest) = parse_sse(": ping\n\nevent: state\ndata: {\"seq\":8}\n\nevent: ai.del");
    assert_eq!(
        events,
        [SseEvent {
            event: "state".into(),
            data: "{\"seq\":8}".into()
        }]
    );
    assert_eq!(rest, "event: ai.del");
}

#[test]
fn reads_the_token_and_the_id() {
    assert_eq!(take_token("#abc", "/s/xy1"), ("xy1".into(), "abc".into()));
    assert_eq!(take_token("", "/other"), ("".into(), "".into()));
}

#[test]
fn reads_an_error_body() {
    let e = api_error(
        409,
        "Conflict",
        r#"{"error":"closed","irreversible":["x"]}"#,
    );
    assert_eq!(e.status, 409);
    assert_eq!(e.message, "closed");
    assert_eq!(e.irreversible, ["x"]);
    assert_eq!(api_error(500, "Server Error", "boom").message, "boom");
    assert_eq!(api_error(500, "", "").message, "error");
}
