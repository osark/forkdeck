//! The options as a grid of cards.

use std::collections::HashSet;

use forkdeck_core::model::Choice;
use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::logic::keys::option_key;
use crate::logic::options::{clamp_rows, grid_columns};
use crate::logic::text;

pub fn reversibility_icon(reversibility: &str) -> &'static str {
    match reversibility {
        "easy" => "undo",
        "costly" => "swap",
        _ => "lock",
    }
}

#[component]
pub fn OptionCards(
    options: Memo<Vec<Choice>>,
    answer: Memo<String>,
    on_pick: Callback<Choice>,
    disabled: Signal<bool>,
) -> impl IntoView {
    let open = RwSignal::new(HashSet::<String>::new());
    let keys = move || {
        options.with(|l| {
            l.iter()
                .enumerate()
                .map(|(n, o)| (n, o.key.clone()))
                .collect::<Vec<_>>()
        })
    };

    view! {
        <div
            class="fd-option-cards grid"
            style=move || format!("--cols: {}", grid_columns(options.with(Vec::len)))
            role="group"
            aria-label=text::options::VIEW
        >
            <For
                each=keys
                key=|k| k.clone()
                children=move |(n, key)| {
                    let o = {
                        let key = key.clone();
                        Memo::new(move |_| {
                            options
                                .with(|l| l.iter().find(|o| o.key == key).cloned())
                                .unwrap_or_default()
                        })
                    };
                    view! { <OptionCard n=n o=o answer=answer open=open on_pick=on_pick disabled=disabled /> }
                }
            />
        </div>
    }
}

#[component]
fn OptionCard(
    n: usize,
    o: Memo<Choice>,
    answer: Memo<String>,
    open: RwSignal<HashSet<String>>,
    on_pick: Callback<Choice>,
    disabled: Signal<bool>,
) -> impl IntoView {
    let chosen = Memo::new(move |_| answer.with(|a| o.with(|o| *a == o.key)));
    let recommended = move || o.with(|o| o.recommended);
    let expanded = move || open.with(|s| o.with(|o| s.contains(&o.key)));
    let ribbons = move || {
        (recommended() || chosen.get()).then(|| {
            view! {
                <div class="ribbons">
                    {chosen
                        .get()
                        .then(|| {
                            view! {
                                <span class="badge mine">
                                    <Icon name="check" size=16 />
                                    " "
                                    {text::options::CHOSEN}
                                </span>
                            }
                        })}
                    {recommended()
                        .then(|| {
                            view! {
                                <span class="badge rec">
                                    <Icon name="star" size=16 />
                                    " "
                                    {text::options::RECOMMENDED}
                                </span>
                            }
                        })}
                </div>
            }
        })
    };
    let badge = move || {
        let rev = o.with(|o| o.reversibility.clone());
        view! {
            <span class=format!("rev {rev}")>
                <Icon name=reversibility_icon(&rev) size=16 />
                " "
                {text::options::rev(&rev).unwrap_or_default()}
            </span>
        }
    };
    let rows = move || {
        let expanded = expanded();
        o.with(|o| {
            let (shown, _) = clamp_rows(o.blast_radius.as_deref().unwrap_or_default(), expanded);
            (!shown.is_empty()).then(|| {
                view! {
                    <dl aria-label=text::options::rows_for(&o.label)>
                        {shown
                            .iter()
                            .map(|r| {
                                let tag = (!r.tag.is_empty())
                                    .then(|| {
                                        let label = text::table::tags(&r.tag)
                                            .map_or_else(|| r.tag.clone(), str::to_string);
                                        view! { <span class="tag">{label}</span> }
                                    });
                                view! {
                                    <div>
                                        <dt>{r.row.clone()}</dt>
                                        " "
                                        <dd>{r.text.clone()} " " {tag}</dd>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </dl>
                }
            })
        })
    };
    let hidden = Memo::new(move |_| {
        o.with(|o| clamp_rows(o.blast_radius.as_deref().unwrap_or_default(), false).1)
    });
    let more = move || {
        let count = hidden.get();
        (count > 0).then(|| {
            view! {
                <button
                    class="more"
                    aria-expanded=move || expanded().to_string()
                    on:click=move |_| {
                        let key = o.with_untracked(|o| o.key.clone());
                        open.update(|s| {
                            if !s.remove(&key) {
                                s.insert(key);
                            }
                        });
                    }
                >
                    {move || {
                        if expanded() {
                            text::options::LESS.to_string()
                        } else {
                            text::options::more(count)
                        }
                    }}
                    <span class="chev" class:up=expanded>
                        <Icon name="expand" size=18 />
                    </span>
                </button>
            }
        })
    };

    view! {
        <article class="opt" class:chosen=move || chosen.get() class:rec=recommended>
            <header>
                <span class="letter" aria-hidden="true">{option_key(n + 1)}</span>
                <h3>
                    <button
                        class="pick"
                        disabled=disabled
                        aria-pressed=move || chosen.get().to_string()
                        aria-label=move || {
                            o.with(|o| format!("{} {}: {}", text::table::PICK, o.key, o.label))
                        }
                        on:click=move |_| on_pick.run(o.get_untracked())
                    >
                        {move || o.with(|o| o.label.clone())}
                    </button>
                </h3>
                <kbd aria-hidden="true">{n + 1}</kbd>
            </header>
            <p class="sum">{move || o.with(|o| o.summary.clone())}</p>
            {ribbons}
            <div class="badges">{badge}</div>
            <div class="rest">{rows} {more}</div>
        </article>
    }
}
