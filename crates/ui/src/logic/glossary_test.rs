use super::glossary::*;

fn term(term: &str, definition: &str) -> Term {
    Term {
        term: term.into(),
        definition: definition.into(),
    }
}

fn g() -> [Term; 2] {
    [
        term("on-call", "A person who answers alerts."),
        term("WIP", "Work in progress."),
    ]
}

fn marked(parts: &[Part]) -> Vec<&Term> {
    parts.iter().filter_map(|p| p.term.as_ref()).collect()
}

#[test]
fn one_plain_part_with_no_glossary() {
    assert_eq!(
        split_terms("Hello world", &[]),
        [Part {
            text: "Hello world".into(),
            term: None
        }]
    );
}

#[test]
fn marks_each_term_and_keeps_the_other_text() {
    let p = split_terms("An on-call page hurts WIP.", &g());
    let all: String = p.iter().map(|x| x.text.as_str()).collect();
    assert_eq!(all, "An on-call page hurts WIP.");
    let names: Vec<&str> = marked(&p).iter().map(|t| t.term.as_str()).collect();
    assert_eq!(names, ["on-call", "WIP"]);
}

#[test]
fn ignores_case_but_keeps_the_text() {
    let p = split_terms("On-Call work", &g());
    assert_eq!(p[0].text, "On-Call");
    assert_eq!(p[0].term.as_ref().unwrap().term, "on-call");
}

#[test]
fn does_not_match_inside_a_longer_word() {
    assert!(marked(&split_terms("The wipe and WIPs", &g())).is_empty());
}

#[test]
fn a_term_is_plain_text() {
    let p = split_terms("Use a+b (now)", &[term("a+b", "d")]);
    assert_eq!(marked(&p).len(), 1);
}

#[test]
fn prefers_the_longer_term() {
    let glossary = [term("work", "short"), term("work in progress", "long")];
    let p = split_terms("work in progress limit", &glossary);
    let defs: Vec<&str> = marked(&p).iter().map(|t| t.definition.as_str()).collect();
    assert_eq!(defs, ["long"]);
}

#[test]
fn marks_each_occurrence() {
    assert_eq!(marked(&split_terms("WIP and WIP", &g())).len(), 2);
}

#[test]
fn lists_the_terms_once_each_in_order() {
    let t = terms_of("WIP and on-call and WIP", &g());
    let names: Vec<&str> = t.iter().map(|t| t.term.as_str()).collect();
    assert_eq!(names, ["WIP", "on-call"]);
    assert!(terms_of("anything", &[]).is_empty());
}
