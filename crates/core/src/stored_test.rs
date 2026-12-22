use crate::model::{Answer, ChatEntry, ChatFlag};
use crate::stored::{indented, line, read};

#[test]
fn go_escapes() {
    let a = Answer {
        note: "a<b>&c\u{2028}\u{2029}\"é".into(),
        ..Answer::default()
    };
    let out = String::from_utf8(line(&a).unwrap()).unwrap();
    assert_eq!(
        out,
        "{\"seq\":0,\"at\":\"\",\"decision\":\"\",\"action\":\"\",\
         \"note\":\"a\\u003cb\\u003e\\u0026c\\u2028\\u2029\\\"é\"}\n"
    );
    assert_eq!(read::<Answer>(out.as_bytes()).unwrap(), a);
    let pretty = String::from_utf8(indented(&a).unwrap()).unwrap();
    assert!(pretty.starts_with("{\n  \"seq\": 0,\n"), "{pretty}");
}

#[test]
fn reads_names_in_any_case() {
    let a: Answer = read(br#"{"SEQ":2,"Decision":"D01","extra":1}"#).unwrap();
    assert_eq!((a.seq, a.decision.as_str()), (2, "D01"));
    let c: ChatEntry = read(br#"{"Flag":{"KIND":"pick","Match":"x"},"Turn":1}"#).unwrap();
    let flag = ChatFlag {
        kind: "pick".into(),
        matched: "x".into(),
    };
    assert_eq!((c.turn, c.flag), (1, Some(flag)));
    let c: ChatEntry = read(br#"{"flag":{"kind":"pick"},"flag":null}"#).unwrap();
    assert_eq!(c.flag, None);
    assert_eq!(read::<Answer>(b"null").unwrap(), Answer::default());
}
