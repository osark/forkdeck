//! The close screen: the recap, the deferred items, and the next step.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::components::icon::Icon;
use crate::components::shape::Shape;
use crate::logic::rail::{Item, State, item_label};
use crate::logic::text;
use crate::store::{Store, use_store};

const STEPS: [&str; 3] = ["apply", "amender", "ledger-only"];

#[derive(Clone, Copy, PartialEq)]
enum Group {
    Decided,
    Deferred,
    Other,
    Open,
}

impl Group {
    fn class(self) -> &'static str {
        match self {
            Group::Decided => "stat decided",
            Group::Deferred => "stat deferred",
            Group::Other => "stat other",
            Group::Open => "stat open",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Group::Decided => text::groups::DECIDED,
            Group::Deferred => text::groups::DEFERRED,
            Group::Other => text::groups::OTHER,
            Group::Open => text::groups::OPEN,
        }
    }

    fn holds(self, s: State) -> bool {
        match self {
            Group::Decided => matches!(s, State::Decided | State::Verified),
            Group::Deferred => s == State::Deferred,
            Group::Other => matches!(s, State::Moot | State::Implied),
            Group::Open => matches!(s, State::Pending | State::Stale | State::Conflict),
        }
    }

    fn list(self, items: &[Item]) -> Vec<Item> {
        items
            .iter()
            .filter(|i| self.holds(i.state))
            .cloned()
            .collect()
    }
}

fn title(store: Store, id: &str) -> String {
    store.decision(id).map(|d| d.title).unwrap_or_default()
}

// Name the chosen option in the sub line. A decided group needs no status word.
fn sub(store: Store, i: &Item, group: Group) -> String {
    if group != Group::Decided {
        return item_label(i);
    }
    store
        .decision(&i.id)
        .and_then(|d| d.options.into_iter().find(|o| o.key == i.answer))
        .map(|o| o.label)
        .unwrap_or_default()
}

fn chosen(i: &Item) -> String {
    if !i.answer.is_empty() {
        i.answer.clone()
    } else if i.state == State::Implied {
        i.implied_option.clone()
    } else {
        String::new()
    }
}

/// The name of an item: its ID and the title of its decision.
fn name(store: Store, id: &str) -> impl IntoView + use<> {
    view! {
        <span class="id">{id.to_string()}</span>
        " "
        {title(store, id)}
    }
}

fn copy(store: Store, ledger: String) {
    spawn_local(async move {
        let clipboard = web_sys::window().map(|w| w.navigator().clipboard());
        // The browser gives no clipboard to a page that is not secure.
        let written = match clipboard.filter(|c| !AsRef::<JsValue>::as_ref(c).is_undefined()) {
            Some(c) => JsFuture::from(c.write_text(&ledger)).await.is_ok(),
            None => false,
        };
        if written {
            store.toast(text::ledger::COPIED, None);
        } else {
            store.toast(ledger, None);
        }
    });
}

#[component]
pub fn CloseScreen(on_back: Callback<()>) -> impl IntoView {
    let store = use_store();
    let next = RwSignal::new(STEPS[0]);
    let rescan = RwSignal::new(false);
    let busy = RwSignal::new(false);

    let items = store.items;
    let closed = Memo::new(move |_| store.closed());
    let ledger = Memo::new(move |_| {
        store.view.with(|v| {
            v.as_ref()
                .map(|v| v.session.ledger_path.clone())
                .unwrap_or_default()
        })
    });
    let count = move |s: State| items.with(|l| l.iter().filter(|i| i.state == s).count());
    let implied = Memo::new(move |_| count(State::Implied));
    let conflicts = Memo::new(move |_| count(State::Conflict));

    let stats = move || {
        [Group::Decided, Group::Deferred, Group::Other]
            .into_iter()
            .map(|g| {
                view! {
                    <div class=g.class()>
                        <span class="num">{move || items.with(|l| g.list(l).len())}</span>
                        <span class="cap">{g.label()}</span>
                    </div>
                }
            })
            .collect_view()
    };

    let attention = move || {
        // The titles come from the view, so a new view draws the list again.
        let list: Vec<Item> = items.with(|l| {
            l.iter()
                .filter(|i| matches!(i.state, State::Stale | State::Conflict))
                .cloned()
                .collect()
        });
        (!list.is_empty()).then(|| {
            let n = list.len();
            let rows = list
                .into_iter()
                .map(|i| {
                    let note = if i.state == State::Conflict {
                        text::notice::conflict(&i.conflict_with.join(", "))
                    } else {
                        text::notice::stale(&i.stale_by)
                    };
                    let id = i.id.clone();
                    view! {
                        <li>
                            <span class="lead">
                                <Shape state=i.state size=24 />
                            </span>
                            <span class="txt">
                                <span class="line">{name(store, &i.id)}</span>
                                <span class="sub">{note}</span>
                            </span>
                            <button
                                type="button"
                                disabled=move || closed.get()
                                on:click=move |_| {
                                    if store.go(&id) {
                                        on_back.run(());
                                    }
                                }
                            >
                                {text::close::REVIEW}
                            </button>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <section class="attention" aria-label=text::close::ATTENTION>
                    <h4>{text::close::ATTENTION} " " <span class="count">{n}</span></h4>
                    <ul>{rows}</ul>
                </section>
            }
        })
    };

    let recap = move || {
        [Group::Decided, Group::Other, Group::Open]
            .into_iter()
            .filter_map(|g| {
                let list = items.with(|l| g.list(l));
                if list.is_empty() {
                    return None;
                }
                let n = list.len();
                let rows = list
                    .into_iter()
                    .map(|i| {
                        let line = sub(store, &i, g);
                        let answer = chosen(&i);
                        let pill = if answer.is_empty() {
                            view! { <span class="pill none">{text::close_screen::NO_ANSWER}</span> }
                                .into_any()
                        } else {
                            view! { <span class="pill">{answer}</span> }.into_any()
                        };
                        view! {
                            <li>
                                <span class="lead">
                                    <Shape state=i.state size=24 />
                                </span>
                                <span class="txt">
                                    <span class="line">{name(store, &i.id)}</span>
                                    {(!line.is_empty())
                                        .then(|| view! { <span class="sub">{line}</span> })}
                                </span>
                                {pill}
                            </li>
                        }
                    })
                    .collect_view();
                Some(view! {
                    <section class="group" aria-label=g.label()>
                        <h4>{g.label()} " " <span class="count">{n}</span></h4>
                        <ul>{rows}</ul>
                    </section>
                })
            })
            .collect_view()
    };

    let deferred = move || {
        let list = items.with(|l| Group::Deferred.list(l));
        if list.is_empty() {
            return view! { <p class="muted">{text::close_screen::NONE}</p> }.into_any();
        }
        let cards = list
            .into_iter()
            .map(|i| {
                let blocks = if i.downstream.is_empty() {
                    text::rail::NONE.to_string()
                } else {
                    i.downstream.join(", ")
                };
                view! {
                    <article class="dcard">
                        <p class="dt">{name(store, &i.id)}</p>
                        <p class="meta">
                            <Icon name="deferIcon" size=16 />
                            " "
                            {i.owner}
                        </p>
                        <p class="meta">{text::close_screen::BLOCKS}": "{blocks}</p>
                    </article>
                }
            })
            .collect_view();
        view! { <div class="defers">{cards}</div> }.into_any()
    };

    let steps = STEPS
        .into_iter()
        .map(|s| {
            view! {
                <label class="radio">
                    <input
                        type="radio"
                        name="next"
                        value=s
                        prop:checked=move || next.get() == s
                        on:change=move |_| next.set(s)
                    />
                    <span class="dot" aria-hidden="true"></span>
                    <span>{text::close::steps(s)}</span>
                </label>
            }
        })
        .collect_view();

    let path = move || {
        let full = ledger.get();
        if full.is_empty() {
            return None;
        }
        let at = full.rfind('/').map_or(0, |k| k + 1);
        let (dir, base) = full.split_at(at);
        let (dir, base) = (dir.to_string(), base.to_string());
        Some(view! {
            <div class="path">
                <span class="plabel">{text::ledger::LABEL}</span>
                <code title=full.clone()>
                    <span class="dir">{dir}</span>
                    <span class="base">{base}</span>
                </code>
                <button
                    class="icon-btn"
                    aria-label=text::ledger::COPY
                    title=text::ledger::COPY
                    on:click=move |_| copy(store, full.clone())
                >
                    <Icon name="copy" size=20 />
                </button>
            </div>
        })
    };

    let submit = move |_| {
        busy.set(true);
        let (step, again) = (next.get_untracked(), rescan.get_untracked());
        spawn_local(async move {
            store.close_session(step, again).await;
            // The screen can be gone when the reply comes.
            busy.try_set(false);
        });
    };

    view! {
        <section class="fd-close-screen close" aria-labelledby="close-title">
            <h2 id="close-title">{text::close::TITLE}</h2>
            {move || {
                closed
                    .get()
                    .then(|| {
                        view! {
                            <p class="done" role="status">
                                <Icon name="check" size=20 />
                                " "
                                {text::close_screen::CLOSED}
                            </p>
                        }
                    })
            }}

            <div class="stats">{stats}</div>

            {move || {
                (conflicts.get() > 0)
                    .then(|| {
                        view! {
                            <p class="warn" role="alert">
                                <Icon name="warn" size=20 />
                                " "
                                {text::close::CONFLICTS}
                            </p>
                        }
                    })
            }}
            {attention}
            {move || {
                let n = implied.get();
                (n > 0)
                    .then(|| {
                        view! {
                            <div>
                                <button
                                    disabled=move || closed.get()
                                    on:click=move |_| spawn_local(store.accept_all())
                                >
                                    {format!("{} ({n})", text::close::ACCEPT_ALL)}
                                </button>
                            </div>
                        }
                    })
            }}

            <h3>{text::close::RECAP}</h3>
            {recap}

            <h3>{text::close::DEFERRED}</h3>
            {deferred}

            <fieldset disabled=move || closed.get()>
                <legend>{text::close::NEXT_STEP}</legend>
                {steps}
                <label class="radio check">
                    <input
                        type="checkbox"
                        prop:checked=move || rescan.get()
                        on:change=move |e| rescan.set(event_target_checked(&e))
                    />
                    <span class="box" aria-hidden="true">
                        <Icon name="check" size=16 />
                    </span>
                    <span>{text::close::RESCAN}</span>
                </label>
            </fieldset>

            {path}

            <div class="row">
                <button class="text" on:click=move |_| on_back.run(())>
                    {text::close_screen::BACK}
                </button>
                <button
                    class="primary"
                    disabled=move || { closed.get() || busy.get() || conflicts.get() > 0 }
                    on:click=submit
                >
                    {text::close_screen::CLOSE}
                </button>
            </div>
        </section>
    }
}
