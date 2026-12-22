//! The shape of an item state.

use leptos::prelude::*;

use crate::logic::rail::{State, state_shape};

#[component]
pub fn Shape(state: State, #[prop(default = 22)] size: u32) -> impl IntoView {
    let body = match state_shape(state) {
        "hollow-circle" => view! {
            <circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5"></circle>
        }
        .into_any(),
        "filled-circle" => view! {
            <circle cx="12" cy="12" r="9" fill="currentColor"></circle>
        }
        .into_any(),
        "filled-check" => view! {
            <circle cx="12" cy="12" r="9" fill="currentColor"></circle>
            <path d="M7.5 12.5l3 3 6-6.5" fill="none" stroke="var(--shape-ink, var(--md-surface))" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"></path>
        }
        .into_any(),
        "hatched-person" => view! {
            <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2"></circle>
            <circle cx="12" cy="9.5" r="2.6" fill="currentColor"></circle>
            <path d="M6.8 17.5c.8-3 3-4 5.2-4s4.4 1 5.2 4" fill="currentColor"></path>
        }
        .into_any(),
        "struck-dim" => view! {
            <circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2" opacity="0.6"></circle>
            <path d="M4 20L20 4" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"></path>
        }
        .into_any(),
        "dotted-circle" => view! {
            <circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5" stroke-dasharray="2.5 3.3" stroke-linecap="round"></circle>
        }
        .into_any(),
        "filled-clock" => view! {
            <circle cx="12" cy="12" r="9" fill="currentColor"></circle>
            <path d="M12 6.5V12l3.6 2.2" fill="none" stroke="var(--shape-ink, var(--md-surface))" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"></path>
        }
        .into_any(),
        _ => view! {
            <path d="M12 3L22 20H2z" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"></path>
            <path d="M12 9.5v5M12 16.8v.6" stroke="var(--shape-ink, var(--md-surface))" stroke-width="2.4" stroke-linecap="round"></path>
        }
        .into_any(),
    };
    view! {
        <svg
            class=format!("fd-shape shape {}", state.as_str())
            width=size
            height=size
            viewBox="0 0 24 24"
            aria-hidden="true"
            focusable="false"
        >
            {body}
        </svg>
    }
}
