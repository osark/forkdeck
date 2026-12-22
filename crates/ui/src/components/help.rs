//! The list of keys.

use leptos::prelude::*;

use crate::components::modal::Modal;
use crate::logic::keys::KEY_MAP;
use crate::logic::text;

#[component]
pub fn Help(on_close: Callback<()>) -> impl IntoView {
    let rows = KEY_MAP
        .iter()
        .map(|k| {
            view! {
                <div>
                    <dt>
                        <kbd>{k.label}</kbd>
                    </dt>
                    <dd>{k.help}</dd>
                </div>
            }
        })
        .collect_view();

    view! {
        <div class="fd-help fd-contents">
            <Modal
                title=text::help::TITLE
                icon="help"
                wide=true
                on_close=on_close
                actions=Box::new(move || {
                    view! {
                        <button class="close" autofocus=true on:click=move |_| on_close.run(())>
                            {text::TOAST_CLOSE}
                        </button>
                    }
                        .into_any()
                })
            >
                <dl>{rows}</dl>
            </Modal>
        </div>
    }
}
