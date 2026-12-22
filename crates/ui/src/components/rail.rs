//! The rail of items. A long list shows as groups by level.

use std::collections::BTreeMap;

use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys;
use wasm_bindgen::JsCast;

use crate::components::icon::Icon;
use crate::components::shape::Shape;
use crate::logic::rail::{self as logic, Group, STATES, aria_label, group_target, item_label};
use crate::logic::text;
use crate::store::use_store;

/// The key of a group: its label and its place in the list.
type Key = (String, usize);

fn title_of(id: &str) -> String {
    use_store()
        .decision(id)
        .map(|d| d.title)
        .unwrap_or_default()
}

fn open_count(g: &Group) -> usize {
    ["pending", "implied", "stale", "conflict"]
        .iter()
        .filter_map(|s| g.counts.get(s))
        .sum()
}

fn summary(counts: &BTreeMap<&'static str, usize>) -> String {
    STATES
        .iter()
        .filter_map(|&s| {
            let n = counts.get(s.as_str())?;
            let label = logic::state_label(s, "", "").to_lowercase();
            Some(format!("{n} {label}"))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn query(selector: &str) -> Option<web_sys::Element> {
    web_sys::window()?
        .document()?
        .query_selector(selector)
        .ok()?
}

#[component]
pub fn Rail() -> impl IntoView {
    let store = use_store();
    // The item under the pointer or with the focus.
    let hover = RwSignal::new(None::<String>);
    let open = RwSignal::new(BTreeMap::<Key, bool>::new());
    let menu = RwSignal::new(false);

    let outside = window_event_listener(ev::click, move |e| {
        if !menu.get_untracked() {
            return;
        }
        let inside = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|t| matches!(t.closest(".picker"), Ok(Some(_))));
        if !inside {
            menu.set(false);
        }
    });
    on_cleanup(move || outside.remove());

    // Keep the current chip in view when the user moves.
    Effect::new(move || {
        store.current_id.track();
        store.rail.track();
        queue_microtask(|| {
            if let Some(chip) = query(".fd-rail .track [aria-current=\"step\"]") {
                let options = web_sys::ScrollIntoViewOptions::new();
                options.set_inline(web_sys::ScrollLogicalPosition::Nearest);
                options.set_block(web_sys::ScrollLogicalPosition::Nearest);
                chip.scroll_into_view_with_scroll_into_view_options(&options);
            }
        });
    });

    let grouped = Memo::new(move |_| store.rail.with(|r| matches!(r, logic::Rail::Groups(_))));
    let ids = move || {
        store.rail.with(|r| match r {
            logic::Rail::Items(s) => s.iter().map(|s| s.item.id.clone()).collect(),
            logic::Rail::Groups(_) => Vec::new(),
        })
    };
    let keys = Memo::new(move |_| {
        store.rail.with(|r| match r {
            logic::Rail::Groups(g) => g
                .iter()
                .enumerate()
                .map(|(k, g)| (g.label.clone(), k))
                .collect(),
            logic::Rail::Items(_) => Vec::<Key>::new(),
        })
    });

    // The group picker opens a group and moves to its first open item.
    let jump = move |key: Key, target: String| {
        open.update(|o| {
            o.insert(key, true);
        });
        menu.set(false);
        store.go(&target);
    };

    let menu_key = move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            e.stop_propagation();
            menu.set(false);
            if let Some(button) = query(".fd-rail .picker .icon-btn")
                .and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok())
            {
                // The focus stays where it is when the call fails.
                let _ = button.focus();
            }
        }
    };

    let menu_items = move || {
        store.rail.with(|r| match r {
            logic::Rail::Items(_) => Vec::new(),
            logic::Rail::Groups(groups) => groups
                .iter()
                .enumerate()
                .map(|(k, g)| {
                    let key = (g.label.clone(), k);
                    let target = group_target(g);
                    let first = g.items.first().map(|i| i.id.clone()).unwrap_or_default();
                    let last = g.items.last().map(|i| i.id.clone()).unwrap_or_default();
                    let count = open_count(g);
                    view! {
                        <button role="menuitem" on:click=move |_| jump(key.clone(), target.clone())>
                            <span class="id">{g.label.clone()}</span>
                            <span class="sum">{first} " to " {last}</span>
                            <span class="badge" class:zero=count == 0>
                                {text::rail::open_count(count)}
                            </span>
                        </button>
                    }
                })
                .collect_view(),
        })
    };

    let picker = move || {
        grouped.get().then(|| {
            view! {
                <div class="picker">
                    <button
                        class="icon-btn"
                        aria-haspopup="menu"
                        aria-expanded=move || menu.get().to_string()
                        aria-label=text::rail::JUMP
                        on:click=move |_| menu.update(|m| *m = !*m)
                    >
                        <Icon name="legend" size=22 />
                    </button>
                    {move || {
                        menu.get()
                            .then(|| {
                                view! {
                                    <div class="menu" role="menu" tabindex="-1" on:keydown=menu_key>
                                        {menu_items}
                                    </div>
                                }
                            })
                    }}
                </div>
            }
        })
    };

    let tip = move || {
        let item = hover.get().and_then(|id| store.item(&id))?;
        let list = |ids: &[String]| {
            if ids.is_empty() {
                text::rail::NONE.to_string()
            } else {
                ids.join(", ")
            }
        };
        let sub = format!(
            "{} · {}: {} · {}: {}",
            item_label(&item),
            text::rail::UPSTREAM,
            list(&item.upstream),
            text::rail::DOWNSTREAM,
            list(&item.downstream),
        );
        let title = title_of(&item.id);
        Some(view! {
            <div class="tip" role="status">
                <strong>{item.id}</strong>
                " "
                {title}
                <span class="sub">{sub}</span>
            </div>
        })
    };

    view! {
        <nav class="fd-rail rail" aria-label=text::rail::TITLE>
            {picker}
            <div class="track">
                <For each=ids key=|id| id.clone() let(id)>
                    <Chip id=id hover=hover />
                </For>
                <For each=move || keys.get() key=|k| k.clone() let(key)>
                    <ChipGroup key=key open=open hover=hover />
                </For>
            </div>
            {tip}
        </nav>
    }
}

/// One item. The button stays when the state changes, so it keeps the focus.
#[component]
fn Chip(id: String, hover: RwSignal<Option<String>>) -> impl IntoView {
    let store = use_store();
    let id = StoredValue::new(id);
    let item = Memo::new(move |_| id.with_value(|id| store.item(id)).unwrap_or_default());
    let current = Memo::new(move |_| id.with_value(|id| store.current_id.with(|c| c == id)));
    let title = move || {
        store.view.track();
        id.with_value(|id| title_of(id))
    };
    // The item under the pointer marks its upstream and its downstream.
    let related = move |upstream: bool| {
        hover.get().and_then(|h| store.item(&h)).is_some_and(|h| {
            let ids = if upstream { h.upstream } else { h.downstream };
            id.with_value(|id| ids.contains(id))
        })
    };
    let label = move || {
        let current = current.get();
        let item = item.get();
        let label = aria_label(&item, current);
        if current {
            label.replacen(&item.id, &format!("{} {}", item.id, title()), 1)
        } else {
            label
        }
    };
    let enter = move || hover.set(Some(id.get_value()));
    let leave = move || hover.set(None);
    view! {
        <button
            class="chip"
            class:current=move || current.get()
            class:up=move || related(true)
            class:down=move || related(false)
            class:pulse=move || id.with_value(|id| store.pulsing.with(|p| p.contains(id)))
            data-state=move || item.with(|i| i.state.as_str())
            aria-label=label
            aria-current=move || current.get().then_some("step")
            on:click=move |_| {
                store.go(&id.get_value());
            }
            on:mouseenter=move |_| enter()
            on:mouseleave=move |_| leave()
            on:focus=move |_| enter()
            on:blur=move |_| leave()
        >
            {move || view! { <Shape state=item.with(|i| i.state) size=20 /> }}
            <span class="id">{id.get_value()}</span>
            {move || current.get().then(|| view! { <span class="ttl">{title()}</span> })}
        </button>
    }
}

#[component]
fn ChipGroup(
    key: Key,
    open: RwSignal<BTreeMap<Key, bool>>,
    hover: RwSignal<Option<String>>,
) -> impl IntoView {
    let store = use_store();
    let key = StoredValue::new(key);
    let group = Memo::new(move |_| {
        store.rail.with(|r| match r {
            logic::Rail::Groups(g) => key.with_value(|k| g.get(k.1).cloned()),
            logic::Rail::Items(_) => None,
        })
    });
    // With no click yet, the group of the current item is open.
    let is_open = Memo::new(move |_| {
        key.with_value(|k| open.with(|o| o.get(k).copied()))
            .unwrap_or_else(|| group.with(|g| g.as_ref().is_some_and(|g| g.expanded)))
    });
    let label = move || key.with_value(|k| k.0.clone());
    let size = move || group.with(|g| g.as_ref().map_or(0, |g| g.items.len()));
    let name = move || {
        let counts = group.with(|g| g.as_ref().map(|g| summary(&g.counts)));
        format!(
            "{}, {}",
            text::rail::group(&label(), size()),
            counts.unwrap_or_default()
        )
    };
    let ids = move || {
        if !is_open.get() {
            return Vec::new();
        }
        group.with(|g| {
            g.iter()
                .flat_map(|g| g.items.iter().map(|i| i.id.clone()))
                .collect()
        })
    };
    view! {
        <div class="grp">
            <button
                class="chip group"
                class:open=move || is_open.get()
                aria-expanded=move || is_open.get().to_string()
                aria-label=name
                on:click=move |_| {
                    let next = !is_open.get_untracked();
                    open.update(|o| {
                        o.insert(key.get_value(), next);
                    });
                }
            >
                <span class="chev" class:flip=move || is_open.get()>
                    <Icon name="expand" size=18 />
                </span>
                <span class="id">{label}</span>
                <span class="badge">{size}</span>
            </button>
            <For each=ids key=|id| id.clone() let(id)>
                <Chip id=id hover=hover />
            </For>
            <span class="divider" aria-hidden="true"></span>
        </div>
    }
}
