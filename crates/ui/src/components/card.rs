//! The card of one decision.

use forkdeck_core::model::{Choice, Decision};
use leptos::prelude::*;

use crate::components::glossary::Glossary;
use crate::components::icon::Icon;
use crate::components::option_cards::OptionCards;
use crate::components::options_table::OptionsTable;
use crate::components::shape::Shape;
use crate::logic::glossary::Term;
use crate::logic::options::{Mode, evidence_tags};
use crate::logic::rail::{Item, State, item_label};
use crate::logic::text;
use crate::store::use_store;

#[component]
pub fn Card(
    decision: Memo<Decision>,
    item: Memo<Item>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] ai_available: Signal<bool>,
    #[prop(into)] ask_open: Signal<bool>,
    on_pick: Callback<Choice>,
    on_defer: Callback<()>,
    on_undo: Callback<()>,
    on_accept: Callback<()>,
    on_reject: Callback<()>,
    on_prev: Callback<()>,
    on_next_open: Callback<()>,
    on_ask: Callback<()>,
    on_term: Callback<Term>,
) -> impl IntoView {
    let store = use_store();
    let state = Memo::new(move |_| item.with(|i| i.state));
    let can_undo = move || {
        item.with(|i| {
            matches!(
                i.state,
                State::Decided | State::Deferred | State::Stale | State::Conflict
            ) && (!i.answer.is_empty() || !i.owner.is_empty())
        })
    };
    let options = Memo::new(move |_| decision.with(|d| d.options.clone()));
    let answer = Memo::new(move |_| item.with(|i| i.answer.clone()));
    let glossary = Memo::new(move |_| decision.with(|d| d.glossary.clone()));

    let overline = move || decision.with(|d| text::card::overline(&d.id, &d.kind, &d.tier));
    let status = move || {
        view! {
            <span class=format!("status {}", state.get().as_str())>
                <Shape state=state.get() size=18 />
                " "
                {item.with(item_label)}
            </span>
        }
    };
    let evidence = move || {
        let evidence = decision.with(|d| d.evidence.clone());
        (!evidence.is_empty()).then(|| {
            let chips = evidence_tags(&evidence)
                .into_iter()
                .map(|t| {
                    let label = if t == "measured" {
                        text::card::MEASURED
                    } else {
                        text::card::ESTIMATED
                    };
                    view! { <span class=format!("tagchip {t}")>{label}</span> }
                })
                .collect_view();
            view! {
                <p class="evidence">
                    <span class="lbl">{text::card::EVIDENCE}</span>
                    " "
                    {evidence}
                    " "
                    {chips}
                </p>
            }
        })
    };

    // The items that explain a stale, conflict, or moot state. Each button jumps to one.
    let related = move || {
        let ids: Vec<String> = item.with(|i| {
            let ids = match i.state {
                State::Stale => vec![i.stale_by.clone()],
                State::Conflict => i.conflict_with.clone(),
                State::Moot => vec![i.moot_by.clone()],
                _ => Vec::new(),
            };
            ids.into_iter().filter(|id| !id.is_empty()).collect()
        });
        let title = if state.get() == State::Conflict {
            text::cascade::list_title::CONFLICT
        } else {
            text::cascade::list_title::STALE
        };
        (!ids.is_empty()).then(|| {
            view! {
                <ul class="related" aria-label=title>
                    {ids
                        .into_iter()
                        .map(|id| {
                            let to = id.clone();
                            view! {
                                <li>
                                    <button
                                        type="button"
                                        class="chip-link"
                                        on:click=move |_| {
                                            store.go(&to);
                                        }
                                    >
                                        {id}
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            }
        })
    };
    let notice = move || {
        let i = item.get();
        let (class, icon, message) = match i.state {
            State::Implied => (
                "notice",
                "info",
                text::notice::implied(&i.implied_option, &i.implied_by.join(", ")),
            ),
            State::Stale => ("notice", "warn", text::notice::stale(&i.stale_by)),
            State::Conflict => (
                "notice danger",
                "warn",
                text::notice::conflict(&i.conflict_with.join(", ")),
            ),
            State::Moot => ("notice", "info", text::notice::moot(&i.moot_by)),
            State::Deferred => ("notice", "deferIcon", text::notice::deferred(&i.owner)),
            State::Verified => ("notice", "check", text::notice::VERIFIED.to_string()),
            State::Pending | State::Decided => return None,
        };
        let acts = (i.state == State::Implied).then(|| {
            view! {
                <div class="acts">
                    <button class="primary" disabled=disabled on:click=move |_| on_accept.run(())>
                        <kbd>"a"</kbd>
                        " "
                        {text::actions::ACCEPT}
                    </button>
                    <button disabled=disabled on:click=move |_| on_reject.run(())>
                        <kbd>"r"</kbd>
                        " "
                        {text::actions::REJECT}
                    </button>
                </div>
            }
        });
        Some(view! {
            <div class=class role="status">
                <Icon name=icon size=24 />
                <p>{message}</p>
                {acts}
                {related}
            </div>
        })
    };

    let sources = move || {
        let sources = decision.with(|d| d.sources.clone());
        (!sources.is_empty()).then(|| {
            view! {
                <ul class="sources" aria-label=text::card::SOURCE>
                    {sources
                        .into_iter()
                        .map(|s| view! { <li><code>{s}</code></li> })
                        .collect_view()}
                </ul>
            }
        })
    };
    let has_why = Memo::new(move |_| decision.with(|d| !d.why.is_empty()));
    let why = move || {
        has_why.get().then(|| {
            view! {
                <details class="why">
                    <summary>
                        {text::card::WHY_EXISTS}
                        <span class="chev">
                            <Icon name="expand" size=20 />
                        </span>
                    </summary>
                    <p>
                        <Glossary
                            src=Signal::derive(move || decision.with(|d| d.why.clone()))
                            glossary=glossary
                            can_ask=ai_available
                            on_ask=on_term
                        />
                    </p>
                </details>
            }
        })
    };
    let switch = move |mode: Mode, label: &'static str| {
        let on = move || store.opt_mode.get() == mode;
        view! {
            <button
                role="radio"
                aria-checked=move || on().to_string()
                class:on=on
                on:click=move |_| store.opt_mode.set(mode)
            >
                {move || on().then(|| view! { <Icon name="check" size=18 /> })}
                {label}
            </button>
        }
    };
    let choices = move || match store.opt_mode.get() {
        Mode::Cards => view! {
            <OptionCards options=options answer=answer on_pick=on_pick disabled=disabled />
        }
        .into_any(),
        Mode::Table => view! {
            <OptionsTable options=options answer=answer on_pick=on_pick disabled=disabled />
        }
        .into_any(),
    };

    view! {
        <article class="fd-card card" aria-labelledby="card-title">
            <header>
                <div class="titles">
                    <p class="overline">{overline}</p>
                    <h2 id="card-title">{move || decision.with(|d| d.title.clone())}</h2>
                </div>
                {status}
            </header>

            <figure class="quote">
                <Icon name="quote" size=24 />
                <blockquote>
                    <Glossary
                        src=Signal::derive(move || decision.with(|d| d.statement.clone()))
                        glossary=glossary
                        can_ask=ai_available
                        on_ask=on_term
                    />
                </blockquote>
            </figure>

            {evidence}
            {notice}

            <section class="options" aria-label=text::table::SUMMARY>
                <div class="facts">
                    {sources}
                    {why}
                    <div class="seg" role="radiogroup" aria-label=text::options::VIEW>
                        {switch(Mode::Cards, text::options::CARDS)}
                        {switch(Mode::Table, text::options::TABLE)}
                    </div>
                </div>
                {choices}
            </section>

            <nav class="bar" aria-label="Actions">
                <button
                    class="text prev"
                    aria-label=text::nav::PREV
                    on:click=move |_| on_prev.run(())
                >
                    <Icon name="chevronLeft" size=20 />
                    <span class="lab">{text::nav::PREV}</span>
                    " "
                    <kbd>"←"</kbd>
                </button>
                <span class="grow"></span>
                {move || {
                    can_undo()
                        .then(|| {
                            view! {
                                <button
                                    class="text"
                                    disabled=disabled
                                    on:click=move |_| on_undo.run(())
                                >
                                    <kbd>"u"</kbd>
                                    " "
                                    {text::actions::UNDO}
                                </button>
                            }
                        })
                }}
                {move || {
                    ai_available
                        .get()
                        .then(|| {
                            view! {
                                <button
                                    class="text askbtn"
                                    aria-expanded=move || ask_open.get().to_string()
                                    aria-controls="ask-panel"
                                    on:click=move |_| on_ask.run(())
                                >
                                    <Icon name="sparkle" size=20 />
                                    <span class="lab">{text::ask::OPEN}</span>
                                    " "
                                    <kbd>"q"</kbd>
                                </button>
                            }
                        })
                }}
                <button class="tonal" disabled=disabled on:click=move |_| on_defer.run(())>
                    <kbd>"d"</kbd>
                    " "
                    {text::actions::DEFER}
                </button>
                <button class="primary" on:click=move |_| on_next_open.run(())>
                    <span class="long">{text::nav::NEXT_OPEN}</span>
                    <span class="short" aria-hidden="true">{text::nav::NEXT_OPEN_SHORT}</span>
                    " "
                    <kbd>"n"</kbd>
                    <Icon name="chevronRight" size=20 />
                </button>
            </nav>
            {move || {
                (!ai_available.get())
                    .then(|| {
                        view! {
                            <p class="aioff" role="status">
                                <Icon name="info" size=18 />
                                " "
                                {text::ask::UNAVAILABLE}
                            </p>
                        }
                    })
            }}
        </article>
    }
}
