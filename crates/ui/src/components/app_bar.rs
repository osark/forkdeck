//! The top bar: title, progress, legend, help, theme, and Finish.

use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::icon::Icon;
use crate::components::shape::Shape;
use crate::logic::rail::{STATES, State, counter, state_label};
use crate::logic::text;
use crate::store::{is_open, use_store};

#[component]
pub fn AppBar(
    on_help: Callback<()>,
    on_finish: Callback<()>,
    #[prop(into)] finishing: Signal<bool>,
) -> impl IntoView {
    let store = use_store();
    let legend = RwSignal::new(false);
    let wrap = NodeRef::<leptos::html::Div>::new();

    // Esc closes the popover before any other key handler sees it.
    let escape =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
            if legend.try_get_untracked() == Some(true) && e.key() == "Escape" {
                e.stop_propagation();
                legend.set(false);
            }
        });
    if let Some(window) = web_sys::window() {
        // The call fails only for a bad listener. The bar lives as long as the page.
        let _ = window.add_event_listener_with_callback_and_bool(
            "keydown",
            escape.as_ref().unchecked_ref(),
            true,
        );
    }
    escape.forget();

    let outside = window_event_listener(ev::click, move |e| {
        if !legend.get_untracked() {
            return;
        }
        let target = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if let Some(wrap) = wrap.get_untracked()
            && !wrap.contains(target.as_ref())
        {
            legend.set(false);
        }
    });
    on_cleanup(move || outside.remove());

    let title = move || {
        store
            .view
            .with(|v| v.as_ref().map(|v| v.session.title.clone()))
            .unwrap_or_else(|| text::rail::TITLE.to_string())
    };
    let total = move || store.items.with(Vec::len);
    let done = move || {
        store.items.with(|l| {
            l.iter()
                .filter(|i| {
                    matches!(
                        i.state,
                        State::Decided | State::Verified | State::Deferred | State::Moot
                    )
                })
                .count()
        })
    };
    let left = move || {
        store
            .items
            .with(|l| l.iter().filter(|i| is_open(i.state)).count())
    };
    let segments = move || {
        store.items.with(|l| {
            l.iter()
                .map(|i| view! { <span class=format!("seg {}", i.state.as_str())></span> })
                .collect_view()
        })
    };
    let sheet = move || {
        legend.get().then(|| {
            view! {
                <div class="sheet" role="dialog" aria-label=text::rail::LEGEND>
                    <h2>{text::rail::LEGEND}</h2>
                    <ul>
                        {STATES
                            .map(|s| {
                                view! {
                                    <li>
                                        <Shape state=s size=20 />
                                        " "
                                        <span>{state_label(s, "", "")}</span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>
            }
        })
    };

    view! {
        <header class="fd-app-bar bar">
            <div class="brand">
                <span class="mark">
                    <Icon name="mark" size=20 />
                </span>
                <h1 title=title>{title}</h1>
            </div>

            <div class="progress">
                <span class="sr-only" aria-live="polite">
                    {move || store.items.with(|l| counter(l))}
                </span>
                <span class="count" aria-hidden="true">
                    <strong>{done} " " {text::appbar::OF} " " {total}</strong>
                    <span class="left">"· " {left} " " {text::appbar::LEFT}</span>
                </span>
                <div class="segs" aria-hidden="true">
                    {segments}
                </div>
            </div>

            <div class="actions">
                <div class="pop" node_ref=wrap>
                    <button
                        class="icon-btn"
                        aria-label=text::rail::LEGEND
                        aria-expanded=move || legend.get().to_string()
                        aria-haspopup="true"
                        on:click=move |_| legend.update(|l| *l = !*l)
                    >
                        <Icon name="legend" />
                    </button>
                    {sheet}
                </div>
                <button
                    class="icon-btn"
                    aria-label=text::help::TITLE
                    on:click=move |_| on_help.run(())
                >
                    <Icon name="help" />
                </button>
                <button
                    class="icon-btn"
                    aria-label=move || text::appbar::theme(store.theme.get().as_str())
                    on:click=move |_| store.toggle_theme()
                >
                    <Icon name="theme" />
                </button>
                <button
                    class="finish primary"
                    aria-label=text::actions::FINISH_LABEL
                    disabled=move || finishing.get()
                    on:click=move |_| on_finish.run(())
                >
                    <Icon name="finish" size=18 />
                    <span class="word">{text::actions::FINISH}</span>
                </button>
            </div>
        </header>
    }
}
