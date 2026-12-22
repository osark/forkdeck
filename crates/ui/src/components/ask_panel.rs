//! The Ask AI panel: the chat of one decision, the quick questions, and the input.

use forkdeck_core::model::Choice;
use leptos::html;
use leptos::prelude::*;
use leptos::task::{spawn_local, tick};
use leptos::web_sys;
use wasm_bindgen::JsCast;

use crate::components::icon::Icon;
use crate::logic::chat::{Msg, Role, flag_warning};
use crate::logic::keys::{Quick, option_key};
use crate::logic::text;
use crate::store::{Question, use_store};

/// What the page asks the panel to do. The panel takes it when it is on the page.
#[derive(Debug, Clone, PartialEq)]
pub enum AskCmd {
    Focus,
    Quick(Quick),
    Term(String),
}

const CHIPS: [(Quick, &str); 5] = [
    (Quick::Explain, "e"),
    (Quick::WhatIf, "w"),
    (Quick::WhatBreaks, "b"),
    (Quick::WhoAffected, "o"),
    (Quick::MoreDetail, "m"),
];

fn quick_label(q: Quick) -> &'static str {
    text::ask::quick(q.as_str()).unwrap_or_default()
}

#[component]
pub fn AskPanel(
    decision: Memo<String>,
    options: Memo<Vec<Choice>>,
    cmd: RwSignal<Option<AskCmd>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let store = use_store();
    let draft = RwSignal::new(String::new());
    let what_if = RwSignal::new(false);
    let last = RwSignal::new(None::<Question>);
    let input = NodeRef::<html::Textarea>::new();
    let log = NodeRef::<html::Div>::new();

    let msgs = Memo::new(move |_| {
        decision.with(|d| {
            store
                .chat
                .with(|c| c.by_decision.get(d).cloned().unwrap_or_default())
        })
    });
    let card_only = Memo::new(move |_| {
        decision.with(|d| {
            store
                .chat
                .with(|c| c.modes.get(d).is_some_and(|m| m == "card-only"))
        })
    });
    let busy = Memo::new(move |_| store.ai_busy());

    // A new card starts with the chooser closed and an empty field. This effect must
    // stay before the command effect, so a command on a new panel is not cleared.
    Effect::new(move || {
        decision.track();
        what_if.set(false);
        draft.set(String::new());
        last.set(None);
    });

    // Keep the newest text in view while a reply streams.
    Effect::new(move || {
        msgs.track();
        spawn_local(async move {
            tick().await;
            if let Some(el) = log.try_get_untracked().flatten() {
                el.set_scroll_top(el.scroll_height());
            }
        });
    });

    let submit = move |q: Question| {
        if busy.get_untracked() {
            return;
        }
        last.set(Some(q.clone()));
        let typed = !q.text.is_empty();
        let id = decision.get_untracked();
        spawn_local(async move {
            if store.ask(id, q).await && typed {
                // The panel can be gone when the reply comes.
                draft.try_set(String::new());
            }
        });
    };

    // Send a quick question. "What if" first asks which option.
    let quick = move |q: Quick| {
        if q == Quick::WhatIf {
            what_if.set(true);
            spawn_local(async move {
                tick().await;
                let button = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.query_selector(".whatif button").ok()?)
                    .and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok());
                if let Some(button) = button {
                    let _ = button.focus();
                }
            });
            return;
        }
        what_if.set(false);
        submit(Question {
            quick: q.as_str().to_string(),
            label: quick_label(q).to_string(),
            ..Default::default()
        });
    };

    Effect::new(move || {
        let Some(el) = input.get() else {
            return;
        };
        let Some(next) = cmd.get() else {
            return;
        };
        cmd.set(None);
        untrack(|| match next {
            AskCmd::Focus => {
                let _ = el.focus();
            }
            AskCmd::Quick(q) => quick(q),
            AskCmd::Term(term) => submit(Question {
                quick: "term".to_string(),
                label: text::ask::term_title(&term),
                term,
                ..Default::default()
            }),
        });
    });

    let send = move || {
        let t = draft.with_untracked(|d| d.trim().to_string());
        if t.is_empty() || busy.get_untracked() {
            return;
        }
        what_if.set(false);
        submit(Question {
            label: t.clone(),
            text: t,
            ..Default::default()
        });
    };

    let choose = move |o: Choice| {
        what_if.set(false);
        submit(Question {
            quick: Quick::WhatIf.as_str().to_string(),
            label: format!("{} {}: {}", quick_label(Quick::WhatIf), o.key, o.label),
            option: o.key,
            ..Default::default()
        });
    };

    let retry = move || {
        if let Some(q) = last.get_untracked() {
            submit(q);
        }
    };
    let has_last = Memo::new(move |_| last.with(Option::is_some));

    let message = move |turn: i64, role: Role| {
        let m = Memo::new(move |_| {
            msgs.with(|l| {
                l.iter()
                    .find(|m| m.turn == turn && m.role == role)
                    .cloned()
                    .unwrap_or_default()
            })
        });
        // The kind of the bubble. The text changes without a new bubble.
        let thinking =
            Memo::new(move |_| m.with(|m| m.role == Role::Ai && m.streaming && m.text.is_empty()));
        let error = Memo::new(move |_| m.with(|m| m.role == Role::Ai && !m.error.is_empty()));
        let warning = Memo::new(move |_| m.with(flag_warning));
        let streaming = Memo::new(move |_| m.with(|m| m.streaming));
        let body = move || m.with(|m: &Msg| m.text.clone());
        let who = if role == Role::User {
            text::ask::YOU
        } else {
            text::ask::AI
        };
        let content = move || {
            if thinking.get() {
                view! {
                    <div class="bubble" aria-label=text::ask::THINKING>
                        <span class="dots" aria-hidden="true">
                            <i></i>
                            <i></i>
                            <i></i>
                        </span>
                        <span class="sr-only">{text::ask::THINKING}</span>
                    </div>
                }
                .into_any()
            } else if error.get() {
                view! {
                    <div class="bubble errorbox" role="alert">
                        <p class="etitle">
                            <Icon name="warn" size=18 />
                            " "
                            {text::ask::FAILED}
                        </p>
                        {move || {
                            let partial = body();
                            (!partial.is_empty())
                                .then(|| view! { <p class="partial">{partial}</p> })
                        }}
                        <p class="emsg">{move || m.with(|m| m.error.clone())}</p>
                        {move || {
                            has_last
                                .get()
                                .then(|| {
                                    view! {
                                        <button
                                            class="retry"
                                            on:click=move |_| retry()
                                            disabled=move || busy.get()
                                        >
                                            <Icon name="refresh" size=18 />
                                            {text::ask::RETRY}
                                        </button>
                                    }
                                })
                        }}
                    </div>
                }
                .into_any()
            } else {
                view! {
                    {move || {
                        warning
                            .get()
                            .map(|w| {
                                view! {
                                    <div class="flagbar" role="alert">
                                        <Icon name="warn" size=20 />
                                        <div>
                                            <strong>{text::ask::FLAG_TITLE}"."</strong>
                                            " "
                                            {w}
                                        </div>
                                    </div>
                                }
                            })
                    }}
                    <div class="bubble" class:flagged=move || warning.with(Option::is_some)>
                        <span class="body">{body}</span>
                        " "
                        {move || {
                            streaming
                                .get()
                                .then(|| view! { <span class="caret" aria-hidden="true"></span> })
                        }}
                    </div>
                    {move || {
                        streaming
                            .get()
                            .then(|| {
                                view! {
                                    <span class="stream" role="status">
                                        <span class="dots" aria-hidden="true">
                                            <i></i>
                                            <i></i>
                                            <i></i>
                                        </span>
                                        {text::ai::CHECKING}
                                    </span>
                                }
                            })
                    }}
                }
                .into_any()
            }
        };
        let class = if role == Role::User {
            "msg user"
        } else {
            "msg ai"
        };
        view! {
            <div class=class>
                <span class="who">{who}</span>
                {content}
            </div>
        }
    };

    let chooser = move || {
        what_if.get().then(|| {
            view! {
                <div class="whatif" role="group" aria-label=text::ask::WHAT_IF_PICK>
                    <p>{text::ask::WHAT_IF_PICK}</p>
                    <div class="chips">
                        {move || {
                            options
                                .get()
                                .into_iter()
                                .enumerate()
                                .map(|(i, o)| {
                                    let key = match option_key(i + 1) {
                                        "" => o.key.clone(),
                                        k => k.to_string(),
                                    };
                                    let label = o.label.clone();
                                    view! {
                                        <button
                                            class="chip"
                                            on:click=move |_| choose(o.clone())
                                            title=label.clone()
                                        >
                                            <kbd>{key}</kbd>
                                            {label.clone()}
                                        </button>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
                </div>
            }
        })
    };

    let chips = CHIPS
        .into_iter()
        .map(|(q, key)| {
            let is_what_if = q == Quick::WhatIf;
            view! {
                <button
                    class="chip"
                    class:on=move || is_what_if && what_if.get()
                    disabled=move || busy.get()
                    aria-pressed=move || is_what_if.then(|| what_if.get().to_string())
                    on:click=move |_| quick(q)
                >
                    <kbd>{key}</kbd>
                    {quick_label(q)}
                </button>
            }
        })
        .collect_view();

    view! {
        <aside class="fd-ask-panel panel" aria-label=text::ask::TITLE>
            <header>
                <span class="ic">
                    <Icon name="sparkle" size=20 />
                </span>
                <h2>{text::ask::TITLE}</h2>
                <button
                    class="icon-btn collapse"
                    aria-label=text::ask::COLLAPSE
                    on:click=move |_| on_close.run(())
                >
                    <Icon name="close" size=22 />
                </button>
            </header>
            <p class="label">
                <Icon name="info" size=16 />
                " "
                {text::ask::LABEL}
            </p>
            {move || {
                card_only
                    .get()
                    .then(|| view! { <p class="cardonly" role="note">{text::ask::CARD_ONLY}</p> })
            }}

            <div
                class="log"
                node_ref=log
                role="log"
                aria-label=text::ask::HISTORY
                aria-live="polite"
            >
                {move || {
                    msgs.with(Vec::is_empty)
                        .then(|| view! { <p class="empty">{text::ask::EMPTY}</p> })
                }}
                <For
                    each=move || {
                        let d = decision.get();
                        msgs.with(|l| {
                            l.iter().map(|m| (d.clone(), m.turn, m.role)).collect::<Vec<_>>()
                        })
                    }
                    key=|(d, turn, role)| (d.clone(), *turn, *role == Role::Ai)
                    children=move |(_, turn, role)| message(turn, role)
                />
            </div>

            {move || {
                let e = store.ask_error.get();
                (!e.is_empty())
                    .then(|| {
                        view! {
                            <p class="aerr" role="alert">
                                <Icon name="warn" size=18 />
                                " "
                                {e}
                            </p>
                        }
                    })
            }}

            {chooser}

            <div class="chips" role="group" aria-label=text::ask::CHIPS>
                {chips}
            </div>

            <form on:submit=move |e| {
                e.prevent_default();
                send();
            }>
                <label class="sr-only" for="ask-input">
                    {text::ask::INPUT}
                </label>
                <textarea
                    id="ask-input"
                    rows="2"
                    placeholder=text::ask::PLACEHOLDER
                    node_ref=input
                    prop:value=move || draft.get()
                    on:input=move |e| draft.set(event_target_value(&e))
                    on:keydown=move |e| {
                        if e.key() == "Enter" && !e.shift_key() {
                            e.prevent_default();
                            send();
                        } else if e.key() == "Escape" {
                            e.stop_propagation();
                            if let Some(el) = input.get_untracked() {
                                let _ = el.blur();
                            }
                        }
                    }
                ></textarea>
                <button
                    class="primary send"
                    type="submit"
                    disabled=move || busy.get() || draft.with(|d| d.trim().is_empty())
                >
                    <Icon name="send" size=18 />
                    {text::ask::SEND}
                </button>
            </form>
            <p class="keyhint">
                <kbd>"q"</kbd>
                " "
                {text::ask::INPUT}
            </p>
        </aside>
    }
}
