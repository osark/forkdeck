//! One card for the loading, empty, and error screens.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys;
use wasm_bindgen_futures::JsFuture;

use crate::components::icon::Icon;
use crate::logic::status::{FailKind, focus_command};
use crate::logic::text;
use crate::logic::text::state::errors;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    Loading,
    Empty,
    Error,
}

fn copy_of(kind: CardKind, fail: FailKind) -> (&'static str, &'static str) {
    match (kind, fail) {
        (CardKind::Loading, _) => (text::state::LOADING, ""),
        (CardKind::Empty, _) => (text::state::empty::TITLE, text::state::empty::BODY),
        (CardKind::Error, FailKind::Auth) => (errors::auth::TITLE, errors::auth::BODY),
        (CardKind::Error, FailKind::Missing) => (errors::missing::TITLE, errors::missing::BODY),
        (CardKind::Error, FailKind::Network) => (errors::network::TITLE, errors::network::BODY),
        (CardKind::Error, FailKind::Server) => (errors::server::TITLE, errors::server::BODY),
    }
}

#[component]
pub fn StateCard(
    kind: CardKind,
    #[prop(default = FailKind::Server)] fail: FailKind,
    #[prop(optional)] message: String,
    #[prop(optional)] id: String,
) -> impl IntoView {
    let (title, body) = copy_of(kind, fail);
    let error = kind == CardKind::Error;
    let show_command = error && fail != FailKind::Server;
    let command = focus_command(&id);
    let copied = RwSignal::new(false);

    let badge = match kind {
        CardKind::Loading => view! { <span class="spin"></span> }.into_any(),
        CardKind::Empty => view! { <Icon name="info" size=32 /> }.into_any(),
        CardKind::Error if fail == FailKind::Auth => {
            view! { <Icon name="lock" size=32 /> }.into_any()
        }
        CardKind::Error => view! { <Icon name="warn" size=32 /> }.into_any(),
    };

    let run = show_command.then(|| {
        let shown = command.clone();
        let copy = move |_| {
            let command = command.clone();
            spawn_local(async move {
                let Some(window) = web_sys::window() else {
                    return;
                };
                let write = window.navigator().clipboard().write_text(&command);
                // With no clipboard, the command stays visible.
                if JsFuture::from(write).await.is_ok() {
                    copied.set(true);
                    set_timeout(move || copied.set(false), Duration::from_millis(1500));
                }
            });
        };
        view! {
            <p class="run">{text::state::RUN_THIS}</p>
            <div class="cmd">
                <code>{shown}</code>
                <button class="icon-btn" aria-label=text::ledger::COPY on:click=copy>
                    {move || {
                        let name = if copied.get() { "check" } else { "copy" };
                        view! { <Icon name=name size=20 /> }
                    }}
                </button>
            </div>
        }
    });

    let reload = error.then(|| {
        let reload = move |_| {
            if let Some(window) = web_sys::window() {
                // There is nothing to do when the reload fails.
                let _ = window.location().reload();
            }
        };
        let saved = !matches!(fail, FailKind::Auth | FailKind::Missing);
        view! {
            <button class="primary" on:click=reload>
                <Icon name="refresh" size=20 />
                " "
                {text::state::RELOAD}
            </button>
            {saved.then(|| view! { <p class="saved">{text::state::SAVED}</p> })}
        }
    });

    view! {
        <section
            class="fd-state-card state"
            class:err=error
            role=if error { "alert" } else { "status" }
            aria-busy=(kind == CardKind::Loading).to_string()
        >
            <span class="badge" aria-hidden="true">{badge}</span>
            <h1>{title}</h1>
            {(!body.is_empty()).then(|| view! { <p>{body}</p> })}
            {(error && !message.is_empty() && fail == FailKind::Server)
                .then(|| view! { <p class="msg">{message}</p> })}
            {run}
            {reload}
        </section>
    }
}
