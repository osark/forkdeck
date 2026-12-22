//! The form that defers one item to an owner.

use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::components::modal::Modal;
use crate::logic::text;

#[component]
pub fn DeferForm(
    /// The items that depend on this one. The blocks field starts with them.
    blocks: Memo<String>,
    on_submit: Callback<(String, String)>,
    on_close: Callback<()>,
) -> impl IntoView {
    let owner = RwSignal::new(String::new());
    let blk = RwSignal::new(blocks.get_untracked());
    let tried = RwSignal::new(false);
    Effect::new(move || blk.set(blocks.get()));
    let missing = Memo::new(move |_| tried.get() && owner.with(|o| o.trim().is_empty()));

    view! {
        <div class="fd-defer-form fd-contents">
            <Modal
                title=text::actions::DEFER
                icon="deferIcon"
                on_close=on_close
                actions=Box::new(move || {
                    view! {
                        <button type="button" on:click=move |_| on_close.run(())>
                            {text::confirm_dialog::CANCEL}
                        </button>
                        <button type="submit" form="defer-form" class="primary">
                            {text::defer::SUBMIT}
                        </button>
                    }
                        .into_any()
                })
            >
                <form
                    id="defer-form"
                    on:submit=move |e| {
                        e.prevent_default();
                        tried.set(true);
                        let name = owner.get_untracked().trim().to_string();
                        if !name.is_empty() {
                            on_submit.run((name, blk.get_untracked().trim().to_string()));
                        }
                    }
                >
                    <label>
                        <span>{text::defer::OWNER}</span>
                        <input
                            type="text"
                            prop:value=move || owner.get()
                            on:input=move |e| owner.set(event_target_value(&e))
                            autofocus=true
                            class:bad=move || missing.get()
                            aria-invalid=move || missing.get().to_string()
                            aria-describedby=move || missing.get().then_some("owner-err")
                        />
                    </label>
                    {move || {
                        missing
                            .get()
                            .then(|| {
                                view! {
                                    <p id="owner-err" class="err" role="alert">
                                        <Icon name="warn" size=16 />
                                        " "
                                        {text::defer::OWNER_MISSING}
                                    </p>
                                }
                            })
                    }}
                    <label>
                        <span>{text::defer::BLOCKS}</span>
                        <input
                            type="text"
                            prop:value=move || blk.get()
                            on:input=move |e| blk.set(event_target_value(&e))
                        />
                    </label>
                </form>
            </Modal>
        </div>
    }
}
