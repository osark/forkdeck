//! Key map (contracts/ui.md). One key, one action.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quick {
    Explain,
    WhatIf,
    WhatBreaks,
    WhoAffected,
    MoreDetail,
}

impl Quick {
    /// The name in the body of `ask`.
    pub fn as_str(self) -> &'static str {
        match self {
            Quick::Explain => "explain",
            Quick::WhatIf => "what_if",
            Quick::WhatBreaks => "what_breaks",
            Quick::WhoAffected => "who_affected",
            Quick::MoreDetail => "more_detail",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Pick(&'static str),
    Defer,
    Undo,
    Prev,
    Next,
    NextOpen,
    Goto,
    Accept,
    Reject,
    AskFocus,
    Quick(Quick),
    Term,
    Close,
    Theme,
    Escape,
    Help,
}

pub struct KeyEntry {
    /// The `KeyboardEvent.key` value, or the first of a range.
    pub key: &'static str,
    /// All keys of a range.
    #[cfg_attr(not(test), allow(dead_code))] // Only the tests use it, as in the Svelte app.
    pub keys: &'static [&'static str],
    /// The text in the key list.
    pub label: &'static str,
    pub help: &'static str,
    /// `None` for a range.
    pub action: Option<Action>,
}

const OPTIONS: [&str; 9] = ["A", "B", "C", "D", "E", "F", "G", "H", "I"];

pub fn option_key(n: usize) -> &'static str {
    n.checked_sub(1)
        .and_then(|i| OPTIONS.get(i))
        .copied()
        .unwrap_or("")
}

const fn entry(
    key: &'static str,
    label: &'static str,
    help: &'static str,
    action: Action,
) -> KeyEntry {
    KeyEntry {
        key,
        keys: &[],
        label,
        help,
        action: Some(action),
    }
}

pub const KEY_MAP: &[KeyEntry] = &[
    KeyEntry {
        key: "1",
        keys: &["1", "2", "3", "4", "5", "6", "7", "8", "9"],
        label: "1 to 9",
        help: "Pick option A to I",
        action: None,
    },
    entry("d", "d", "Defer", Action::Defer),
    entry("u", "u", "Undo the answer of this item", Action::Undo),
    entry("ArrowLeft", "←", "Previous item", Action::Prev),
    entry("ArrowRight", "→", "Next item", Action::Next),
    entry("n", "n", "Next item that needs an answer", Action::NextOpen),
    entry(
        "g",
        "g",
        "Go to an item: g, the ID, then Enter",
        Action::Goto,
    ),
    entry("a", "a", "Accept the implied answer", Action::Accept),
    entry("r", "r", "Reject the implied answer", Action::Reject),
    entry("q", "q", "Ask AI", Action::AskFocus),
    entry("e", "e", "Explain", Action::Quick(Quick::Explain)),
    entry("w", "w", "What if", Action::Quick(Quick::WhatIf)),
    entry("b", "b", "What breaks", Action::Quick(Quick::WhatBreaks)),
    entry(
        "o",
        "o",
        "Who is affected",
        Action::Quick(Quick::WhoAffected),
    ),
    entry("m", "m", "More detail", Action::Quick(Quick::MoreDetail)),
    entry("t", "t", "Move through glossary terms", Action::Term),
    entry("c", "c", "Open the close screen", Action::Close),
    entry("T", "T", "Switch theme", Action::Theme),
    entry(
        "Escape",
        "Esc",
        "Close a dialog or a popover",
        Action::Escape,
    ),
    entry("?", "?", "Show the key list", Action::Help),
];

#[derive(Debug, Clone, Copy, Default)]
pub struct KeyContext {
    pub in_text_field: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
}

/// The action for one key press, or `None` if the key does nothing.
pub fn action_for(key: &str, ctx: KeyContext) -> Option<Action> {
    if ctx.ctrl || ctx.meta || ctx.alt || (ctx.in_text_field && key != "Escape") {
        return None;
    }
    if let [d @ b'1'..=b'9'] = key.as_bytes() {
        return Some(Action::Pick(option_key(usize::from(d - b'0'))));
    }
    KEY_MAP.iter().find(|k| k.key == key)?.action
}

/// The state of the "g" then ID chord.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Goto {
    pub active: bool,
    pub text: String,
}

/// The new state of the chord, and the ID to go to after Enter.
pub fn goto_step(s: &Goto, key: &str) -> (Goto, Option<String>) {
    let typed = |text: String| Goto { active: true, text };
    match key {
        "Escape" => (Goto::default(), None),
        "Enter" => (Goto::default(), Some(s.text.to_uppercase())),
        "Backspace" => {
            let mut text = s.text.clone();
            text.pop();
            (typed(text), None)
        }
        k if k.chars().count() == 1 => (typed(format!("{}{k}", s.text)), None),
        _ => (s.clone(), None),
    }
}
