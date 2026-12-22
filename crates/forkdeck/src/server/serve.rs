//! A running server: the HTTP listener, the socket, and the idle stop.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;

use super::{Server, auth, http, listener, sock};
use crate::store::{self, Store};

pub struct Options {
    /// The root of the session store.
    pub data_dir: PathBuf,
    /// The default is `<data_dir>/forkdeck.sock`.
    pub sock_path: Option<PathBuf>,
    pub version: String,
    /// Stop after this long with no request and no open page. Zero means never.
    pub idle_timeout: Duration,
}

/// A started server. A drop stops it.
pub struct Running {
    server: Arc<Server>,
    pub addr: String,
    sock_path: PathBuf,
    tasks: Vec<JoinHandle<()>>,
}

/// Opens the store, the socket, and the loopback listener, and serves in the background.
pub async fn start(o: Options) -> store::Result<Running> {
    let store = Store::new(&o.data_dir)?;
    let sock_path = o
        .sock_path
        .unwrap_or_else(|| o.data_dir.join(sock::SOCK_NAME));
    let socket = sock::listen(&sock_path)?;
    // From here, a drop of `running` removes the socket file.
    let mut running = Running {
        server: Server::new(store, o.version),
        addr: String::new(),
        sock_path,
        tasks: Vec::new(),
    };
    let tcp = auth::listen_loopback().await?;
    running.addr = tcp.local_addr()?.to_string();
    let server = running.server.clone();
    server.set_addr(&running.addr);
    let app = http::router(server.clone());
    running.tasks.push(tokio::spawn(async move {
        // `serve` of axum has no error to report.
        let tcp = listener::Timed::new(tcp, listener::HEADER_TIMEOUT);
        let _ = axum::serve(tcp, listener::service(app)).await;
    }));
    running
        .tasks
        .push(tokio::spawn(sock::serve(server.clone(), socket)));
    if !o.idle_timeout.is_zero() {
        running
            .tasks
            .push(tokio::spawn(watch_idle(server, o.idle_timeout)));
    }
    Ok(running)
}

async fn watch_idle(server: Arc<Server>, timeout: Duration) {
    let step = (timeout / 4).min(Duration::from_secs(30));
    loop {
        tokio::time::sleep(step).await;
        if server.hub.total() == 0 && server.idle() > timeout {
            server.stop.send_replace(true);
            return;
        }
    }
}

impl Running {
    /// Returns when the server is idle.
    pub async fn done(&self) {
        // The sender lives in `self`, so the wait cannot fail.
        let _ = self.server.stop.subscribe().wait_for(|s| *s).await;
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.server.stop.send_replace(true);
        for task in &self.tasks {
            task.abort();
        }
        // tokio does not remove the socket file.
        let _ = fs::remove_file(&self.sock_path);
    }
}

/// Runs until `shutdown` ends or the server is idle.
pub async fn serve(o: Options, shutdown: impl Future<Output = ()>) -> store::Result<()> {
    let running = start(o).await?;
    tokio::select! {
        () = shutdown => {}
        () = running.done() => {}
    }
    Ok(())
}

#[cfg(test)]
#[path = "serve_test.rs"]
mod tests;
