//! The page: the state screens, the app bar, the rail, and the main area.

use forkdeck_core::api::AnswerReq;
use forkdeck_core::model::Choice;
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys;
use wasm_bindgen::JsCast;

use crate::components::app_bar::AppBar;
use crate::components::ask_panel::{AskCmd, AskPanel};
use crate::components::card::Card;
use crate::components::close_screen::CloseScreen;
use crate::components::closed_banner::ClosedBanner;
use crate::components::confirm_one_way::ConfirmOneWay;
use crate::components::defer_form::DeferForm;
use crate::components::help::Help;
use crate::components::icon::Icon;
use crate::components::rail::Rail;
use crate::components::state_card::{CardKind, StateCard};
use crate::components::toast::Toast;
use crate::logic::glossary::Term;
use crate::logic::keys::{Action, Goto, KeyContext, action_for, goto_step};
use crate::logic::rail::State;
use crate::logic::status::{FailKind, Screen, focus_command, screen_of};
use crate::logic::text;
use crate::store::{Store, use_store};

/// The state of the page that the store does not hold.
#[derive(Clone, Copy)]
struct Ui {
    closing: RwSignal<bool>,
    help: RwSignal<bool>,
    deferring: RwSignal<bool>,
    confirming: RwSignal<Option<Choice>>,
    chord: RwSignal<Goto>,
    /// The next action of the Ask AI panel.
    ask_cmd: RwSignal<Option<AskCmd>>,
}

impl Ui {
    fn modal(self) -> bool {
        self.help.get_untracked()
            || self.deferring.get_untracked()
            || self.confirming.with_untracked(Option::is_some)
    }
}

fn locked(store: Store) -> bool {
    !store.fatal.with(String::is_empty) || store.closed()
}

fn request(decision: String, action: &str) -> AnswerReq {
    AnswerReq {
        decision,
        action: action.to_string(),
        ..Default::default()
    }
}

fn answer(store: Store, req: AnswerReq) {
    spawn_local(async move {
        store.send(req).await;
    });
}

fn pick(store: Store, ui: Ui, o: Choice) {
    let Some(item) = store.current_item() else {
        return;
    };
    if locked(store) {
        return;
    }
    if o.reversibility == "one-way" {
        ui.confirming.set(Some(o));
    } else {
        let mut req = request(item.id, "pick");
        req.option = o.key;
        answer(store, req);
    }
}

fn narrow() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(max-width: 1199px)").ok()?)
        .is_some_and(|m| m.matches())
}

/// Opens the panel, and then gives it `cmd`.
fn open_ask(store: Store, ui: Ui, cmd: AskCmd) {
    if !store.ai_available() {
        return;
    }
    ui.closing.set(false);
    store.ask_open.set(true);
    // Without a card there is no panel to take the command.
    if store.current_decision().is_some() {
        ui.ask_cmd.set(Some(cmd));
    }
}

/// The "t" key moves the focus through the glossary terms of the card.
fn next_term() {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(list) = document.query_selector_all("[data-term]") else {
        return;
    };
    let terms: Vec<web_sys::HtmlElement> = (0..list.length())
        .filter_map(|i| list.get(i)?.dyn_into().ok())
        .collect();
    let active = document.active_element();
    let at = terms
        .iter()
        .position(|t| active.as_ref().is_some_and(|a| a == t.as_ref()));
    let next = at.map_or(0, |at| (at + 1) % terms.len().max(1));
    if let Some(term) = terms.get(next) {
        // The call fails only for an element that is not in the page.
        let _ = term.focus();
    }
}

fn run(store: Store, ui: Ui, action: Action) {
    let item = store.current_item();
    let free = !locked(store);
    let closing = ui.closing.get_untracked();
    match action {
        Action::Pick(key) => {
            let option = store
                .current_decision()
                .and_then(|d| d.options.into_iter().find(|o| o.key == key));
            if let Some(o) = option
                && !closing
            {
                pick(store, ui, o);
            }
        }
        Action::Defer => {
            if item.is_some() && free && !closing {
                ui.deferring.set(true);
            }
        }
        Action::Undo => {
            if let Some(i) = item
                && free
            {
                answer(store, request(i.id, "undo"));
            }
        }
        Action::Accept | Action::Reject => {
            if let Some(i) = item
                && i.state == State::Implied
                && free
            {
                let name = if action == Action::Accept {
                    "accept_implied"
                } else {
                    "reject_implied"
                };
                answer(store, request(i.id, name));
            }
        }
        Action::Prev => {
            ui.closing.set(false);
            store.step(-1);
        }
        Action::Next => {
            ui.closing.set(false);
            store.step(1);
        }
        Action::NextOpen => {
            ui.closing.set(false);
            store.next_open();
        }
        Action::Goto => ui.chord.set(Goto {
            active: true,
            text: String::new(),
        }),
        Action::Close => ui.closing.set(true),
        Action::Theme => store.toggle_theme(),
        Action::Help => ui.help.set(true),
        Action::Escape => {
            ui.closing.set(false);
            if store.ask_open.get_untracked() && narrow() {
                store.ask_open.set(false);
            }
        }
        Action::AskFocus => open_ask(store, ui, AskCmd::Focus),
        Action::Quick(q) => open_ask(store, ui, AskCmd::Quick(q)),
        Action::Term => next_term(),
    }
}

fn on_key(store: Store, ui: Ui, e: &web_sys::KeyboardEvent) {
    if ui.modal() || !store.fatal.with_untracked(String::is_empty) {
        return;
    }
    let in_text_field = e
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        .is_some_and(|t| {
            matches!(t.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
                || t.is_content_editable()
        });
    let chord = ui.chord.get_untracked();
    if chord.active {
        e.prevent_default();
        let (next, target) = goto_step(&chord, &e.key());
        ui.chord.set(next);
        if let Some(target) = target.filter(|t| !t.is_empty()) {
            if store.go(&target) {
                ui.closing.set(false);
            } else {
                store.toast(text::goto::unknown(&target), None);
            }
        }
        return;
    }
    let context = KeyContext {
        in_text_field,
        ctrl: e.ctrl_key(),
        meta: e.meta_key(),
        alt: e.alt_key(),
    };
    let Some(action) = action_for(&e.key(), context) else {
        return;
    };
    // Space and Enter keep their button meaning. Other mapped keys do not scroll.
    e.prevent_default();
    run(store, ui, action);
}

#[component]
pub fn App() -> impl IntoView {
    let store = Store::new();
    provide_context(store);
    store.init();
    let ui = Ui {
        closing: RwSignal::new(false),
        help: RwSignal::new(false),
        deferring: RwSignal::new(false),
        confirming: RwSignal::new(None),
        chord: RwSignal::new(Goto::default()),
        ask_cmd: RwSignal::new(None),
    };
    // The listener lives as long as the page.
    let _keys = window_event_listener(ev::keydown, move |e| on_key(store, ui, &e));

    Effect::new(move || {
        let theme = store.theme.get().as_str();
        if let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            // The call fails only for a bad attribute name.
            let _ = root.set_attribute("data-theme", theme);
        }
    });

    // Scroll the new card to the top.
    Effect::new(move || {
        store.current_id.track();
        if let Some(window) = web_sys::window() {
            window.scroll_to_with_x_and_y(0.0, 0.0);
        }
    });

    let screen = Memo::new(move |_| {
        screen_of(
            store.view.with(Option::is_some),
            store.items.with(Vec::len),
            store.fatal_kind.get(),
        )
    });

    view! {
        <div class="fd-shell fd-contents">
            <a class="skip" href="#main">{text::nav::SKIP}</a>
            {move || match screen.get() {
                Screen::Ready => view! { <Ready ui=ui /> }.into_any(),
                Screen::Empty => view! { <main><StateCard kind=CardKind::Empty /></main> }.into_any(),
                Screen::Error => {
                    let fail = store.fatal_kind.get().unwrap_or(FailKind::Server);
                    let message = store.fatal.get();
                    let id = store.session_id.get();
                    view! {
                        <main>
                            <StateCard kind=CardKind::Error fail=fail message=message id=id />
                        </main>
                    }
                    .into_any()
                }
                Screen::Loading => {
                    view! { <main><StateCard kind=CardKind::Loading /></main> }.into_any()
                }
            }}
        </div>
    }
}

#[component]
fn Ready(ui: Ui) -> impl IntoView {
    let store = use_store();
    let Ui {
        closing,
        help,
        deferring,
        confirming,
        chord,
        ask_cmd,
    } = ui;
    let item = Memo::new(move |_| store.current_item().unwrap_or_default());
    let decision = Memo::new(move |_| store.current_decision().unwrap_or_default());
    let has_item = Memo::new(move |_| store.current_item().is_some());
    let has_card = Memo::new(move |_| has_item.get() && store.current_decision().is_some());
    let show_card = Memo::new(move |_| !closing.get() && has_card.get());
    let ai_available = Signal::derive(move || store.ai_available());
    let sheet_shown =
        Signal::derive(move || ai_available.get() && store.ask_open.get() && show_card.get());
    let disabled = Signal::derive(move || locked(store));
    let act = move |action: Action| Callback::new(move |()| run(store, ui, action));
    let card = move || {
        show_card.get().then(|| {
            view! {
                <Card
                    decision=decision
                    item=item
                    disabled=disabled
                    ai_available=ai_available
                    ask_open=sheet_shown
                    on_pick=Callback::new(move |o| pick(store, ui, o))
                    on_defer=Callback::new(move |()| deferring.set(true))
                    on_undo=act(Action::Undo)
                    on_accept=act(Action::Accept)
                    on_reject=act(Action::Reject)
                    on_prev=act(Action::Prev)
                    on_next_open=act(Action::NextOpen)
                    on_ask=Callback::new(move |()| {
                        if store.ask_open.get_untracked() {
                            store.ask_open.set(false);
                        } else {
                            open_ask(store, ui, AskCmd::Focus);
                        }
                    })
                    on_term=Callback::new(move |t: Term| {
                        open_ask(store, ui, AskCmd::Term(t.term));
                    })
                />
            }
        })
    };
    let finishing = Memo::new(move |_| closing.get());
    let close_screen = move || {
        finishing.get().then(|| {
            view! { <CloseScreen on_back=Callback::new(move |()| closing.set(false)) /> }
        })
    };
    // The chat history of the card that shows.
    Effect::new(move || {
        if ai_available.get() {
            spawn_local(store.load_chat(store.current_id.get()));
        }
    });
    let sheet = Memo::new(move |_| sheet_shown.get());
    let asked = Memo::new(move |_| decision.with(|d| d.id.clone()));
    let choices = Memo::new(move |_| decision.with(|d| d.options.clone()));
    let close_ask = Callback::new(move |()| store.ask_open.set(false));
    let ask_sheet = move || {
        sheet.get().then(|| {
            view! {
                <div class="scrim" on:click=move |_| close_ask.run(())></div>
                <div class="sheet" id="ask-panel">
                    <span class="handle" aria-hidden="true"></span>
                    <AskPanel decision=asked options=choices cmd=ask_cmd on_close=close_ask />
                </div>
            }
        })
    };
    let keys = move || {
        help.get()
            .then(|| view! { <Help on_close=Callback::new(move |()| help.set(false)) /> })
    };
    let blocks = Memo::new(move |_| item.with(|i| i.downstream.join(", ")));
    let show_defer = Memo::new(move |_| deferring.get() && has_item.get());
    let defer_form = move || {
        show_defer.get().then(|| {
            view! {
                <DeferForm
                    blocks=blocks
                    on_submit=Callback::new(move |(owner, blocks)| {
                        deferring.set(false);
                        if let Some(i) = store.current_item() {
                            let mut req = request(i.id, "defer");
                            req.owner = owner;
                            req.blocks = blocks;
                            answer(store, req);
                        }
                    })
                    on_close=Callback::new(move |()| deferring.set(false))
                />
            }
        })
    };
    let confirm = move || {
        confirming.get().map(|o| {
            let key = o.key.clone();
            view! {
                <ConfirmOneWay
                    option=o
                    on_confirm=Callback::new(move |()| {
                        confirming.set(None);
                        if let Some(i) = store.current_item() {
                            let mut req = request(i.id, "pick");
                            req.option = key.clone();
                            req.confirm = key.clone();
                            answer(store, req);
                        }
                    })
                    on_close=Callback::new(move |()| confirming.set(None))
                />
            }
        })
    };
    let prompt = move || {
        chord.with(|c| {
            c.active.then(|| {
                view! {
                    <div class="chord" role="status">
                        {text::goto::PROMPT}": " <strong>{c.text.clone()}</strong> "▌"
                    </div>
                }
            })
        })
    };

    let fatal = move || {
        let message = store.fatal.get();
        if message.is_empty() {
            return None;
        }
        let command = matches!(
            store.fatal_kind.get(),
            Some(FailKind::Network | FailKind::Auth)
        )
        .then(|| focus_command(&store.session_id.get()));
        Some(view! {
            <div class="fatal" role="alert">
                <Icon name="warn" size=20 />
                " "
                <strong>{text::FATAL}"."</strong>
                " "
                {message}
                {command.map(|c| view! { " " <code>{c}</code> })}
            </div>
        })
    };

    view! {
        <AppBar
            on_help=Callback::new(move |()| help.set(true))
            on_finish=Callback::new(move |()| closing.set(true))
            finishing=closing
        />
        <Rail />
        <div class="shell" class:withsheet=move || sheet.get()>
            <main id="main" tabindex="-1">
                {fatal}
                {move || store.closed().then(|| view! { <ClosedBanner /> })}
                {close_screen}
                {card}
                {move || {
                    (closing.get() || !has_item.get())
                        .then(|| view! { <p class="hint muted">{text::help::HINT}</p> })
                }}
            </main>
            {ask_sheet}
        </div>
        {prompt}
        {keys}
        {defer_form}
        {confirm}
        <Toast />
    }
}
