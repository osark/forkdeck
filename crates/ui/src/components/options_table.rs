//! The options side by side in a table.

use forkdeck_core::model::Choice;
use leptos::prelude::*;

use crate::components::icon::Icon;
use crate::components::option_cards::reversibility_icon;
use crate::logic::keys::option_key;
use crate::logic::text;

#[component]
pub fn OptionsTable(
    options: Memo<Vec<Choice>>,
    answer: Memo<String>,
    on_pick: Callback<Choice>,
    disabled: Signal<bool>,
) -> impl IntoView {
    let keys = move || {
        options.with(|l| {
            l.iter()
                .enumerate()
                .map(|(n, o)| (n, o.key.clone()))
                .collect::<Vec<_>>()
        })
    };
    let head = move |(n, key): (usize, String)| {
        let o = {
            let key = key.clone();
            Memo::new(move |_| {
                options
                    .with(|l| l.iter().find(|o| o.key == key).cloned())
                    .unwrap_or_default()
            })
        };
        let chosen = Memo::new(move |_| answer.with(|a| *a == key));
        view! {
            <th scope="col" class:chosen=move || chosen.get()>
                <button
                    class="tbtn"
                    class:primary=move || chosen.get()
                    disabled=disabled
                    aria-pressed=move || chosen.get().to_string()
                    on:click=move |_| on_pick.run(o.get_untracked())
                    aria-label=move || {
                        o.with(|o| format!("{} {}: {}", text::table::PICK, o.key, o.label))
                    }
                >
                    <kbd>{n + 1}</kbd>
                    " "
                    {option_key(n + 1)}
                    " · "
                    {move || o.with(|o| o.label.clone())}
                </button>
                {move || {
                    o.with(|o| o.recommended)
                        .then(|| {
                            view! {
                                <div class="tag rec">
                                    <Icon name="star" size=14 />
                                    " "
                                    {text::table::RECOMMENDED}
                                </div>
                            }
                        })
                }}
                {move || {
                    chosen
                        .get()
                        .then(|| {
                            view! {
                                <div class="tag mine">
                                    <Icon name="check" size=14 />
                                    " "
                                    {text::table::CHOSEN}
                                </div>
                            }
                        })
                }}
            </th>
        }
    };
    let body = move || {
        let list = options.get();
        // Every option has the same rows in the same order (the validator checks it).
        let names: Vec<String> = list
            .first()
            .and_then(|o| o.blast_radius.as_ref())
            .map(|rows| rows.iter().map(|r| r.row.clone()).collect())
            .unwrap_or_default();
        let summary = list
            .iter()
            .map(|o| view! { <td>{o.summary.clone()}</td> })
            .collect_view();
        let rows = names
            .into_iter()
            .enumerate()
            .map(|(r, name)| {
                let cells = list
                    .iter()
                    .map(|o| {
                        let cell = o.blast_radius.as_ref().and_then(|rows| rows.get(r));
                        let value = cell.map(|c| c.text.clone()).unwrap_or_default();
                        let tag = cell.filter(|c| !c.tag.is_empty()).map(|c| {
                            let label = text::table::tags(&c.tag)
                                .map_or_else(|| c.tag.clone(), str::to_string);
                            view! { <span class="muted tagtxt">"[" {label} "]"</span> }
                        });
                        view! { <td>{value} " " {tag}</td> }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <th scope="row">{name}</th>
                        {cells}
                    </tr>
                }
            })
            .collect_view();
        let reversibility = list
            .iter()
            .map(|o| {
                let rev = o.reversibility.clone();
                let irreversible = (rev == "one-way" && !o.irreversible.is_empty()).then(|| {
                    view! {
                        <ul class="irr">
                            {o
                                .irreversible
                                .iter()
                                .map(|line| view! { <li>{line.clone()}</li> })
                                .collect_view()}
                        </ul>
                    }
                });
                view! {
                    <td>
                        <span class=format!("chip {rev}")>
                            <Icon name=reversibility_icon(&rev) size=16 />
                            " "
                            {text::table::reversible(&rev).unwrap_or_default()}
                        </span>
                        {irreversible}
                    </td>
                }
            })
            .collect_view();
        let against = list
            .iter()
            .any(|o| o.recommended && !o.against.is_empty())
            .then(|| {
                view! {
                    <tr>
                        <th scope="row">{text::table::AGAINST}</th>
                        {list
                            .iter()
                            .map(|o| {
                                let against = o.recommended.then(|| o.against.clone());
                                view! { <td>{against}</td> }
                            })
                            .collect_view()}
                    </tr>
                }
            });
        view! {
            <tr>
                <th scope="row">{text::table::SUMMARY}</th>
                {summary}
            </tr>
            {rows}
            <tr>
                <th scope="row">{text::table::REVERSIBILITY}</th>
                {reversibility}
            </tr>
            {against}
        }
    };

    view! {
        <div class="fd-options-table wrap" tabindex="-1">
            <table>
                <caption class="sr-only">"Options"</caption>
                <thead>
                    <tr>
                        <td class="corner"></td>
                        <For each=keys key=|k| k.clone() children=head />
                    </tr>
                </thead>
                <tbody>{body}</tbody>
            </table>
        </div>
    }
}
