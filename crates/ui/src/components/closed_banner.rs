//! The banner of a closed session.

use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::logic::text;

#[component]
pub fn ClosedBanner() -> impl IntoView {
    view! {
        <aside class="fd-closed-banner closed" role="status">
            <span class="chip-closed">
                <Icon name="lock" size=18 />
                " "
                {text::state::CLOSED_CHIP}
            </span>
            <p>{text::state::CLOSED_BODY}</p>
        </aside>
    }
}
