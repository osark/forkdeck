//! Fans events out to the open pages of each session.

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use futures_util::stream;
use serde::Serialize;
use tokio::sync::mpsc;
use tokio::time::{Instant, Interval, interval_at};

use super::{Server, lock};

const PING_EVERY: Duration = Duration::from_secs(15);

pub struct Event {
    pub name: String,
    pub data: String,
}

#[derive(Default)]
pub struct Hub {
    subs: Mutex<Subs>,
}

#[derive(Default)]
struct Subs {
    last: u64,
    by_id: HashMap<String, HashMap<u64, mpsc::Sender<Event>>>,
}

/// One open page. A drop ends the subscription.
pub struct Subscription {
    hub: Arc<Hub>,
    id: String,
    key: u64,
    pub events: mpsc::Receiver<Event>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let mut subs = lock(&self.hub.subs);
        if let Some(m) = subs.by_id.get_mut(&self.id) {
            m.remove(&self.key);
            if m.is_empty() {
                subs.by_id.remove(&self.id);
            }
        }
    }
}

impl Hub {
    pub fn subscribe(self: &Arc<Self>, id: &str) -> Subscription {
        let (tx, events) = mpsc::channel(32);
        let mut subs = lock(&self.subs);
        subs.last += 1;
        let key = subs.last;
        subs.by_id
            .entry(id.to_string())
            .or_default()
            .insert(key, tx);
        Subscription {
            hub: self.clone(),
            id: id.to_string(),
            key,
            events,
        }
    }

    /// Never blocks. A slow page loses events. It fetches the state again on the next one.
    pub fn publish(&self, id: &str, name: &str, data: &impl Serialize) {
        let Ok(data) = serde_json::to_string(data) else {
            return;
        };
        if let Some(m) = lock(&self.subs).by_id.get(id) {
            for tx in m.values() {
                let _ = tx.try_send(Event {
                    name: name.to_string(),
                    data: data.clone(),
                });
            }
        }
    }

    pub fn listening(&self, id: &str) -> bool {
        lock(&self.subs).by_id.contains_key(id)
    }

    pub fn total(&self) -> usize {
        lock(&self.subs).by_id.values().map(HashMap::len).sum()
    }
}

/// The next text of a stream, or `None` when the server stops.
async fn next_chunk(
    sub: &mut Subscription,
    tick: &mut Interval,
    stop: &mut tokio::sync::watch::Receiver<bool>,
) -> Option<String> {
    tokio::select! {
        _ = stop.wait_for(|s| *s) => None,
        _ = tick.tick() => Some(": ping\n\n".into()),
        ev = sub.events.recv() => ev.map(|e| format!("event: {}\ndata: {}\n\n", e.name, e.data)),
    }
}

/// `GET /api/s/{id}/events`
pub async fn handle(State(server): State<Arc<Server>>, Path(id): Path<String>) -> Response {
    // The handler subscribes before it sends headers.
    let sub = server.hub.subscribe(&id);
    let tick = interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    let stop = server.stop.subscribe();
    let rest = stream::unfold((sub, tick, stop), |(mut sub, mut tick, mut stop)| async {
        let chunk = next_chunk(&mut sub, &mut tick, &mut stop).await?;
        Some((Ok::<_, Infallible>(chunk), (sub, tick, stop)))
    });
    let first = stream::iter([Ok(": ok\n\n".to_string())]);
    let body = Body::from_stream(futures_util::StreamExt::chain(first, rest));
    ([(header::CONTENT_TYPE, "text/event-stream")], body).into_response()
}
