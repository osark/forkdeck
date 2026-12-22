//! The typed confirmation of a one-way option.

use forkdeck_core::model::Choice;
use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::components::modal::Modal;
use crate::logic::text;

#[component]
pub fn ConfirmOneWay(
    option: Choice,
    on_confirm: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let wrong = RwSignal::new(false);
    let key = StoredValue::new(option.key.clone());
    let prompt = text::confirm::prompt(&option.key);
    let pick = format!("{} {}", text::options::PICK, option.key);
    let lines = option
        .irreversible
        .iter()
        .map(|line| view! { <li>{line.clone()}</li> })
        .collect_view();
    let error = prompt.clone();

    view! {
        <div class="fd-confirm-one-way fd-contents">
            <Modal
                title=text::confirm::TITLE
                icon="lock"
                tone="danger"
                on_close=on_close
                actions=Box::new(move || {
                    view! {
                        <button type="button" on:click=move |_| on_close.run(())>
                            {text::confirm_dialog::CANCEL}
                        </button>
                        <button type="submit" form="confirm-form" class="primary danger">
                            {pick}
                        </button>
                    }
                        .into_any()
                })
            >
                <form
                    id="confirm-form"
                    on:submit=move |e| {
                        e.prevent_default();
                        if typed.get_untracked().trim().to_uppercase() == key.get_value() {
                            on_confirm.run(());
                        } else {
                            wrong.set(true);
                        }
                    }
                >
                    <p class="opt">
                        <span class="letter">{option.key.clone()}</span>
                        " "
                        {option.label.clone()}
                    </p>
                    <p class="warn">{text::confirm_dialog::IRREVERSIBLE}</p>
                    <ul>{lines}</ul>
                    <label>
                        <span>{prompt}</span>
                        <input
                            type="text"
                            prop:value=move || typed.get()
                            on:input=move |e| typed.set(event_target_value(&e))
                            autofocus=true
                            autocomplete="off"
                            aria-label=text::confirm_dialog::INPUT
                            aria-invalid=move || wrong.get().to_string()
                            class:bad=move || wrong.get()
                        />
                    </label>
                    {move || {
                        wrong
                            .get()
                            .then(|| {
                                view! {
                                    <p class="err" role="alert">
                                        <Icon name="warn" size=16 />
                                        " "
                                        {error.clone()}
                                    </p>
                                }
                            })
                    }}
                </form>
            </Modal>
        </div>
    }
}
