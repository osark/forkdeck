//! A text with glossary terms. A term opens a popover with its definition.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::web_sys;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::icon::Icon;
use crate::logic::glossary::{Term, split_terms};
use crate::logic::text;

/// The open popover: its term and its place.
#[derive(Clone)]
struct Open {
    term: Term,
    left: f64,
    top: f64,
}

#[component]
pub fn Glossary(
    #[prop(into)] src: Signal<String>,
    #[prop(into)] glossary: Signal<Vec<Term>>,
    #[prop(into)] can_ask: Signal<bool>,
    on_ask: Callback<Term>,
) -> impl IntoView {
    let open = RwSignal::new(None::<Open>);
    let opener = StoredValue::new_local(None::<web_sys::HtmlElement>);
    let pop = NodeRef::<html::Div>::new();

    let close = move || {
        open.set(None);
        if let Some(el) = opener.get_value() {
            // The call fails only for an element that is not in the page.
            let _ = el.focus();
        }
    };

    // Esc closes the popover before any other key handler sees it.
    let esc = StoredValue::new_local(Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(
        move |e: web_sys::KeyboardEvent| {
            if open.with_untracked(Option::is_some) && e.key() == "Escape" {
                e.stop_propagation();
                close();
            }
        },
    ));
    if let Some(window) = web_sys::window() {
        esc.with_value(|f| {
            // The call fails only for a bad event name.
            let _ = window.add_event_listener_with_callback_and_bool(
                "keydown",
                f.as_ref().unchecked_ref(),
                true,
            );
        });
    }
    let outside = window_event_listener(ev::click, move |e| {
        if open.with_untracked(Option::is_none) {
            return;
        }
        let node = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        let in_pop = pop
            .get_untracked()
            .is_some_and(|p| p.contains(node.as_ref()));
        let in_opener =
            opener.with_value(|o| o.as_ref().is_some_and(|o| o.contains(node.as_ref())));
        if !in_pop && !in_opener {
            open.set(None);
        }
    });
    on_cleanup(move || {
        outside.remove();
        if let Some(window) = web_sys::window() {
            esc.try_with_value(|f| {
                let _ = window.remove_event_listener_with_callback_and_bool(
                    "keydown",
                    f.as_ref().unchecked_ref(),
                    true,
                );
            });
        }
    });

    Effect::new(move || {
        if open.with(Option::is_some)
            && let Some(p) = pop.get()
            && let Ok(Some(button)) = p.query_selector("button")
            && let Ok(button) = button.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = button.focus();
        }
    });

    let show = move |e: web_sys::MouseEvent, term: Term| {
        let Some(el) = e
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let rect = el.get_bounding_client_rect();
        let width = web_sys::window()
            .and_then(|w| w.inner_width().ok()?.as_f64())
            .unwrap_or_default();
        opener.set_value(Some(el));
        open.set(Some(Open {
            term,
            left: rect.left().min(width - 304.0).max(8.0),
            top: rect.bottom() + 6.0,
        }));
    };

    let parts = move || {
        glossary
            .with(|g| src.with(|s| split_terms(s, g)))
            .into_iter()
            .map(|p| {
                let Some(term) = p.term else {
                    return p.text.into_any();
                };
                let label = format!("{}. {}", p.text, text::ask::TERM_HINT);
                view! {
                    <button
                        type="button"
                        class="term"
                        data-term=""
                        aria-haspopup="dialog"
                        // The Go app keeps this value: a second click opens the popover again.
                        aria-expanded="false"
                        aria-label=label
                        on:click=move |e| show(e, term.clone())
                    >
                        {p.text}
                    </button>
                }
                .into_any()
            })
            .collect_view()
    };

    let popover = move || {
        open.get().map(|o| {
            let term = o.term.clone();
            view! {
                <div
                    class="pop"
                    role="dialog"
                    aria-label=text::ask::term_title(&o.term.term)
                    node_ref=pop
                    style:left=format!("{}px", o.left)
                    style:top=format!("{}px", o.top)
                >
                    <p class="ttl">
                        <Icon name="info" size=18 />
                        " "
                        {o.term.term.clone()}
                    </p>
                    <p class="def">{o.term.definition.clone()}</p>
                    <div class="row">
                        <button class="text" type="button" on:click=move |_| close()>
                            {text::ask::TERM_CLOSE}
                        </button>
                        {move || {
                            let term = term.clone();
                            can_ask
                                .get()
                                .then(|| {
                                    view! {
                                        <button
                                            class="primary"
                                            type="button"
                                            on:click=move |_| {
                                                open.set(None);
                                                on_ask.run(term.clone());
                                            }
                                        >
                                            <Icon name="sparkle" size=18 />
                                            {text::ask::TERM_ASK}
                                        </button>
                                    }
                                })
                        }}
                    </div>
                </div>
            }
        })
    };

    view! {
        <span class="fd-glossary fd-contents">{parts}" "{popover}</span>
    }
}
