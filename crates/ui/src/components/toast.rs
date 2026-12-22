//! The short messages at the bottom of the page.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::icon::Icon;
use crate::logic::text;
use crate::store::use_store;

#[component]
pub fn Toast() -> impl IntoView {
    let store = use_store();
    view! {
        <div class="fd-toast snacks" role="status" aria-live="polite">
            <For
                each=move || store.toasts.get()
                key=|t| t.id
                children=move |t| {
                    let id = t.id;
                    let undo = t
                        .undo
                        .map(|decision| {
                            view! {
                                <button
                                    class="undo"
                                    on:click=move |_| {
                                        store.dismiss(id);
                                        spawn_local(store.undo_answer(decision.clone()));
                                    }
                                >
                                    {text::actions::UNDO}
                                </button>
                            }
                        });
                    view! {
                        <div class="snack">
                            <span class="msg">{t.text}</span>
                            {undo}
                            <button
                                class="close"
                                on:click=move |_| store.dismiss(id)
                                aria-label=text::TOAST_CLOSE
                            >
                                <Icon name="close" size=20 />
                            </button>
                        </div>
                    }
                }
            />
        </div>
    }
}
