//! The signals of the page and the actions on them. Components read and call these.

use std::collections::{BTreeSet, HashSet};
use std::time::Duration;

use forkdeck_core::api::{AnswerReq, AskReq, CloseReq, StateView};
use forkdeck_core::cascade::{Change, ItemState};
use forkdeck_core::model::Decision;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys;
use wasm_bindgen::JsValue;

use crate::api::{Api, Error};
use crate::logic::cascade_view::toast_for;
use crate::logic::chat::{self, ChatState};
use crate::logic::events::take_token;
use crate::logic::options::{Mode, STORAGE_KEY, parse_mode};
use crate::logic::rail::{self, Rail, State};
use crate::logic::status::{FailKind, fail_kind};
use crate::logic::text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }
}

/// One toast. `undo` names the decision that the Undo button takes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub id: u32,
    pub text: String,
    pub undo: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Question {
    pub quick: String,
    pub term: String,
    pub option: String,
    pub text: String,
    pub label: String,
}

pub fn is_open(s: State) -> bool {
    matches!(
        s,
        State::Pending | State::Implied | State::Stale | State::Conflict
    )
}

fn first_open(list: &[ItemState]) -> String {
    list.iter()
        .find(|i| is_open(i.state))
        .or_else(|| list.first())
        .map(|i| i.id.clone())
        .unwrap_or_default()
}

fn fail_message(e: &Error) -> String {
    match e {
        Error::Status(e) if e.status == 403 => text::errors::FORBIDDEN.to_string(),
        Error::Status(e) if e.status >= 500 && e.message.contains("space") => {
            text::errors::DISK_FULL.to_string()
        }
        Error::Status(e) if e.status >= 500 => text::errors::LEDGER_WRITE.to_string(),
        Error::Status(e) => e.message.clone(),
        Error::Network => text::errors::NETWORK.to_string(),
    }
}

/// The status of an error reply that only this action failed on.
fn client_status(e: &Error) -> Option<u16> {
    match e {
        Error::Status(e) if (400..500).contains(&e.status) => Some(e.status),
        _ => None,
    }
}

fn start_theme() -> Theme {
    let light = web_sys::window()
        .and_then(|w| w.match_media("(prefers-color-scheme: light)").ok()?)
        .is_some_and(|m| m.matches());
    if light { Theme::Light } else { Theme::Dark }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

// The sheet is open on wide screens at the start, and closed on narrow ones.
fn wide() -> bool {
    web_sys::window()
        .and_then(|w| w.inner_width().ok()?.as_f64())
        .is_some_and(|w| w >= 1200.0)
}

#[derive(Clone, Copy)]
pub struct Store {
    pub view: RwSignal<Option<StateView>>,
    pub current_id: RwSignal<String>,
    pub fatal: RwSignal<String>,
    pub fatal_kind: RwSignal<Option<FailKind>>,
    pub session_id: RwSignal<String>,
    pub pulsing: RwSignal<BTreeSet<String>>,
    pub toasts: RwSignal<Vec<Toast>>,
    pub theme: RwSignal<Theme>,
    pub opt_mode: RwSignal<Mode>,
    pub chat: RwSignal<ChatState>,
    pub ask_error: RwSignal<String>,
    pub ask_open: RwSignal<bool>,
    pub items: Memo<Vec<ItemState>>,
    pub rail: Memo<Rail>,
    api: StoredValue<Option<Api>>,
    toast_seq: StoredValue<u32>,
    loaded: StoredValue<HashSet<String>>,
}

impl Store {
    pub fn new() -> Store {
        let view = RwSignal::new(None::<StateView>);
        let current_id = RwSignal::new(String::new());
        let items = Memo::new(move |_| {
            view.with(|v| v.as_ref().map(|v| v.items.clone()).unwrap_or_default())
        });
        let rail = Memo::new(move |_| items.with(|i| current_id.with(|c| rail::build_rail(i, c))));
        let saved = storage().and_then(|s| s.get_item(STORAGE_KEY).ok()?);
        let opt_mode = RwSignal::new(parse_mode(saved.as_deref()));
        Effect::new(move || {
            let mode = opt_mode.get();
            if let Some(s) = storage() {
                // Storage can be off. The switch still works for this page.
                let _ = s.set_item(STORAGE_KEY, mode.as_str());
            }
        });
        Store {
            view,
            current_id,
            fatal: RwSignal::new(String::new()),
            fatal_kind: RwSignal::new(None),
            session_id: RwSignal::new(String::new()),
            pulsing: RwSignal::new(BTreeSet::new()),
            toasts: RwSignal::new(Vec::new()),
            theme: RwSignal::new(start_theme()),
            opt_mode,
            chat: RwSignal::new(ChatState::default()),
            ask_error: RwSignal::new(String::new()),
            ask_open: RwSignal::new(wide()),
            items,
            rail,
            api: StoredValue::new(None),
            toast_seq: StoredValue::new(0),
            loaded: StoredValue::new(HashSet::new()),
        }
    }

    pub fn ai_available(self) -> bool {
        self.view
            .with(|v| v.as_ref().is_some_and(|v| v.ai.available))
    }

    pub fn ai_busy(self) -> bool {
        self.view.with(|v| v.as_ref().is_some_and(|v| v.ai.busy))
            || self.chat.with(|c| c.active.is_some())
    }

    pub fn closed(self) -> bool {
        self.view.with(|v| v.as_ref().is_some_and(|v| v.closed))
    }

    pub fn item(self, id: &str) -> Option<ItemState> {
        self.items.with(|l| l.iter().find(|i| i.id == id).cloned())
    }

    pub fn decision(self, id: &str) -> Option<Decision> {
        self.view
            .with(|v| v.as_ref()?.decisions.iter().find(|d| d.id == id).cloned())
    }

    pub fn current_item(self) -> Option<ItemState> {
        self.current_id.with(|c| self.item(c))
    }

    pub fn current_decision(self) -> Option<Decision> {
        self.current_id.with(|c| self.decision(c))
    }

    pub fn toast(self, msg: impl Into<String>, undo: Option<String>) {
        self.toast_seq.update_value(|n| *n += 1);
        let id = self.toast_seq.get_value();
        let text = msg.into();
        self.toasts.update(|t| t.push(Toast { id, text, undo }));
        set_timeout(move || self.dismiss(id), Duration::from_secs(6));
    }

    pub fn dismiss(self, id: u32) {
        self.toasts.update(|t| t.retain(|x| x.id != id));
    }

    fn apply(self, v: StateView) {
        let current = self.current_id.get_untracked();
        let next = (current.is_empty() || !v.items.iter().any(|i| i.id == current))
            .then(|| first_open(&v.items));
        self.view.set(Some(v));
        if let Some(next) = next {
            self.current_id.set(next);
        }
    }

    pub fn fail(self, e: &Error) {
        let reply = match e {
            Error::Status(e) => Some(e),
            Error::Network => None,
        };
        self.fatal_kind.set(Some(fail_kind(reply)));
        self.fatal.set(fail_message(e));
    }

    /// The API, while no error stopped the page.
    fn api(self) -> Option<Api> {
        if self.fatal.with_untracked(|f| !f.is_empty()) {
            return None;
        }
        self.api.get_value()
    }

    /// Reads the token from the address bar, loads the session, and reads the events.
    pub fn init(self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let location = window.location();
        let pathname = location.pathname().unwrap_or_default();
        let (id, token) = take_token(&location.hash().unwrap_or_default(), &pathname);
        if let Ok(history) = window.history() {
            // The address bar must not keep the token.
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&pathname));
        }
        self.session_id.set(id.clone());
        let api = Api::new(id, token);
        self.api.set_value(Some(api.clone()));
        spawn_local(async move {
            match api.state().await {
                Ok(v) => {
                    self.apply(v);
                    self.listen(api).await;
                }
                Err(e) => self.fail(&e),
            }
        });
    }

    async fn listen(self, api: Api) {
        // The page still works without the stream.
        let _ = api
            .events(|e| {
                if e.event == "state" {
                    spawn_local(self.refresh());
                } else if e.event.starts_with("ai.") {
                    self.on_ai_event(&e.event, &e.data);
                }
            })
            .await;
    }

    fn on_ai_event(self, event: &str, data: &str) {
        self.chat.update(|c| chat::apply_event(c, event, data));
        // The server frees the AI after the last event. Read the state again for the busy flag.
        if event == "ai.done" || event == "ai.error" {
            spawn_local(self.refresh());
        }
    }

    /// Reads the chat history of one decision once. Later turns come from the event stream.
    pub async fn load_chat(self, id: String) {
        let Some(api) = self.api.get_value() else {
            return;
        };
        if id.is_empty() || self.loaded.with_value(|l| l.contains(&id)) {
            return;
        }
        self.loaded.update_value(|l| {
            l.insert(id.clone());
        });
        match api.chat(&id).await {
            Ok(lines) => self.chat.update(|c| {
                chat::set_history(c, &id, chat::from_lines(&lines));
                chat::set_mode(c, &id, chat::mode_of(&lines));
            }),
            Err(_) => self.loaded.update_value(|l| {
                l.remove(&id);
            }),
        }
    }

    /// Sends one question. The reply comes on the event stream.
    pub async fn ask(self, decision: String, q: Question) -> bool {
        let Some(api) = self.api() else {
            return false;
        };
        self.ask_error.set(String::new());
        let req = AskReq {
            decision: decision.clone(),
            quick: q.quick.clone(),
            term: q.term.clone(),
            option: q.option,
            text: q.text,
        };
        match api.ask(&req).await {
            Ok(r) => {
                self.chat
                    .update(|c| chat::add_user(c, &decision, r.turn, &q.label, &q.quick, &q.term));
                true
            }
            Err(Error::Status(e)) if e.status == 409 => {
                self.ask_error.set(text::ask::BUSY.to_string());
                false
            }
            Err(Error::Status(e)) => {
                self.ask_error.set(e.message);
                false
            }
            Err(Error::Network) => {
                self.ask_error.set(text::errors::NETWORK.to_string());
                false
            }
        }
    }

    pub async fn refresh(self) {
        let Some(api) = self.api() else {
            return;
        };
        match api.state().await {
            Ok(v) => self.apply(v),
            Err(e) => self.fail(&e),
        }
    }

    fn pulse(self, changes: &[Change]) {
        self.pulsing
            .set(changes.iter().map(|c| c.id.clone()).collect());
        set_timeout(
            move || self.pulsing.set(BTreeSet::new()),
            Duration::from_millis(400),
        );
    }

    /// Sends one answer. A 4xx shows a toast and the page goes on. Any other error
    /// stops the page.
    pub async fn send(self, req: AnswerReq) -> bool {
        let Some(api) = self.api() else {
            return false;
        };
        match api.answer(&req).await {
            Ok(r) => {
                let moves = req.action == "pick" || req.action == "defer";
                // A pick or a defer moves to the next open card (FR-016, US1-3).
                let next = moves.then(|| rail::next_open_id(&r.state.items, &req.decision));
                self.apply(r.state);
                if self.current_id.get_untracked() == req.decision
                    && let Some(n) = next.filter(|n| !n.is_empty())
                {
                    self.current_id.set(n);
                }
                let msg = toast_for(&req.decision, &req.action, &r.changes);
                self.toast(msg, moves.then(|| req.decision.clone()));
                self.pulse(&r.changes);
                true
            }
            Err(e) => {
                match (client_status(&e), &e) {
                    (Some(status), Error::Status(reply)) if status != 403 => {
                        self.toast(reply.message.clone(), None);
                        // A closed session answers 409. Read the state again so the
                        // closed banner shows.
                        if status == 409 {
                            spawn_local(self.refresh());
                        }
                    }
                    _ => self.fail(&e),
                }
                false
            }
        }
    }

    /// Undo from the toast: goes back to the item and takes back its active answer.
    pub async fn undo_answer(self, id: String) {
        self.current_id.set(id.clone());
        let req = AnswerReq {
            decision: id,
            action: "undo".to_string(),
            ..Default::default()
        };
        self.send(req).await;
    }

    pub async fn accept_all(self) {
        let Some(api) = self.api() else {
            return;
        };
        match api.accept_all().await {
            Ok(r) => {
                self.apply(r.state);
                self.pulse(&r.changes);
                self.toast(text::toast::changed(r.changes.len()), None);
            }
            Err(e) => self.fail(&e),
        }
    }

    pub async fn close_session(self, next_step: &'static str, rescan: bool) -> bool {
        let Some(api) = self.api() else {
            return false;
        };
        let req = CloseReq {
            next_step: next_step.to_string(),
            rescan,
        };
        match api.close(&req).await {
            Ok(_) => {
                self.refresh().await;
                true
            }
            Err(e) => {
                match &e {
                    Error::Status(reply) if client_status(&e).is_some() => {
                        self.toast(reply.message.clone(), None);
                    }
                    _ => self.fail(&e),
                }
                false
            }
        }
    }

    pub fn go(self, id: &str) -> bool {
        if self.item(id).is_none() {
            return false;
        }
        self.current_id.set(id.to_string());
        true
    }

    pub fn step(self, delta: isize) {
        let next = self.items.with_untracked(|list| {
            let current = self.current_id.get_untracked();
            // With no current item, `at` is -1, so a step of 1 goes to the first item.
            let at = list
                .iter()
                .position(|i| i.id == current)
                .map_or(-1, |at| at as isize);
            let to = usize::try_from(at + delta).ok()?;
            list.get(to).map(|i| i.id.clone())
        });
        if let Some(next) = next {
            self.current_id.set(next);
        }
    }

    pub fn next_open(self) {
        let hit = self
            .items
            .with_untracked(|l| rail::next_open_id(l, &self.current_id.get_untracked()));
        if !hit.is_empty() {
            self.current_id.set(hit);
        }
    }

    pub fn toggle_theme(self) {
        self.theme.update(|t| {
            *t = match *t {
                Theme::Dark => Theme::Light,
                Theme::Light => Theme::Dark,
            }
        });
    }
}

pub fn use_store() -> Store {
    expect_context::<Store>()
}
