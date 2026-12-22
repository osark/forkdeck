//! The web page of Forkdeck.

mod api;
mod app;
mod components;
mod logic;
mod store;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
