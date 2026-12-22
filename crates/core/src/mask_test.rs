use crate::mask::{mask_session, mask_string};
use crate::model::{Choice, Decision, Session, Source};

#[test]
fn strings() {
    let cases = [
        ("see /home/alice/proj/a.md:3", "see ~/proj/a.md:3"),
        ("/home/alice", "~"),
        ("/home/alicea/x", "/home/alicea/x"),
        ("key sk-abcdefghijklmnop1234", "key [masked]"),
        ("ghp_abcdefghijklmnopqrstuvwxyz0123456789", "[masked]"),
        ("github_pat_11ABCDEFG0abcdef_xyz", "[masked]"),
        ("id AKIAIOSFODNN7EXAMPLE end", "id [masked] end"),
        ("password=hunter2 next", "password=[masked] next"),
        ("token=abc123 next", "token=[masked] next"),
        (
            "-----BEGIN RSA PRIVATE KEY-----\nabc\n-----END RSA PRIVATE KEY-----",
            "[masked]",
        ),
        ("plain text", "plain text"),
    ];
    for (input, want) in cases {
        assert_eq!(mask_string(input, "/home/alice").0, want, "{input:?}");
    }
}

#[test]
fn session_warnings() {
    let choice = |key: &str, summary: &str| Choice {
        key: key.into(),
        summary: summary.into(),
        ..Choice::default()
    };
    let mut s = Session {
        schema: "decidemux/v1".into(),
        title: "t".into(),
        input: "/home/alice/plan.md".into(),
        source: Some(Source {
            claude_session_id: "x".into(),
            cwd: "/home/alice/p".into(),
        }),
        decisions: vec![Decision {
            id: "D01".into(),
            title: "t".into(),
            statement: "use token=abc".into(),
            sources: vec!["/home/alice/plan.md:1".into()],
            evidence: "clean".into(),
            options: vec![choice("A", "ok"), choice("B", "sk-abcdefghijklmnop1234")],
            ..Decision::default()
        }],
        ..Session::default()
    };
    let warns = mask_session(&mut s, "/home/alice");
    assert_eq!(s.input, "~/plan.md");
    assert_eq!(s.decisions[0].sources[0], "~/plan.md:1");
    assert!(!s.decisions[0].statement.contains("abc"));
    assert!(!s.decisions[0].options[1].summary.contains("sk-"));
    // source.cwd never goes to the ledger, so it stays.
    assert_eq!(s.source.as_ref().unwrap().cwd, "/home/alice/p");
    assert_eq!(warns.len(), 4, "one for each masked field: {warns:?}");
    assert!(warns.iter().all(|w| !w.contains("abc")), "{warns:?}");
    assert!(mask_session(&mut s, "/home/alice").is_empty());
}
