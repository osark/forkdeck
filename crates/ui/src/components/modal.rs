//! A modal dialog. Esc and the browser close it.

use leptos::html;
use leptos::prelude::*;

use crate::components::icon::Icon;

#[component]
pub fn Modal(
    title: &'static str,
    on_close: Callback<()>,
    icon: &'static str,
    #[prop(default = "neutral")] tone: &'static str,
    #[prop(optional)] wide: bool,
    children: Children,
    actions: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    Effect::new(move || {
        if let Some(el) = dialog.get()
            && !el.open()
        {
            // The call fails only for a dialog that is not in the page.
            let _ = el.show_modal();
        }
    });
    on_cleanup(move || {
        if let Some(el) = dialog.try_get_untracked().flatten() {
            el.close();
        }
    });

    view! {
        <dialog
            node_ref=dialog
            class=format!("fd-modal {tone}{}", if wide { " wide" } else { "" })
            aria-labelledby="modal-title"
            // The event also comes after the dialog left the page.
            on:close=move |_| {
                on_close.try_run(());
            }
        >
            <div class="ico">
                <Icon name=icon size=24 />
            </div>
            <h2 id="modal-title">{title}</h2>
            <div class="body">{children()}</div>
            <div class="actions">{actions()}</div>
        </dialog>
    }
}
