//! `forkdeck window <id>` or `window --empty`: the window process. The CLI starts it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::thread;

use serde_json::json;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{RunEvent, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tokio::runtime::Builder;

use super::{launch, sock};
use crate::cli::{EXIT_OK, EXIT_SERVER, EXIT_USAGE, client};
use crate::server::sock::listen;
use crate::store::{Store, data_dir};

/// The application ID. The desktop entry and the icon have the same name.
const APP_ID: &str = "net.arkdev.Forkdeck";

pub fn run(args: &[String]) -> u8 {
    // Leave the terminal of the caller. This fails for a process group leader.
    let _ = nix::unistd::setsid();
    let [id] = args else {
        eprintln!("usage: forkdeck window <id> | --empty");
        return EXIT_USAGE;
    };
    let shown = match id.as_str() {
        "--empty" => empty(),
        id => session(id),
    };
    match shown {
        Ok(()) => EXIT_OK,
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_SERVER
        }
    }
}

fn ready() {
    let mut out = std::io::stdout();
    // The CLI can be gone already.
    let _ = writeln!(out, "{}", launch::READY).and_then(|()| out.flush());
}

fn cache_dir() -> Result<PathBuf, String> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty());
    var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|home| Path::new(&home).join(".cache")))
        .map(|dir| dir.join("forkdeck").join("webview"))
        .ok_or_else(|| "no cache directory: set HOME".to_string())
}

/// The Tauri window as the socket sees it.
struct Page {
    window: WebviewWindow,
    /// The only port that navigation can go to.
    port: Arc<AtomicU16>,
    id: String,
}

impl sock::Window for Page {
    /// GNOME on Wayland refuses `set_focus` on a mapped window. A window that maps again
    /// gets the focus, so hide it first (research.md R5).
    fn raise(&self) -> Result<(), String> {
        let w = &self.window;
        w.unminimize()
            .and_then(|()| w.hide())
            .and_then(|()| w.show())
            .and_then(|()| w.set_focus())
            .map_err(|e| e.to_string())
    }

    fn load(&self, url: &str) -> Result<(), String> {
        let port = sock::url_port(url, &self.id).ok_or("bad url")?;
        let url = Url::parse(url).map_err(|e| e.to_string())?;
        self.port.store(port, Ordering::SeqCst);
        self.window.navigate(url).map_err(|e| e.to_string())
    }
}

/// Listens on the window socket in its own thread. It returns after the bind, so the
/// CLI can send `raise` as soon as it reads `ready`.
fn start_socket(path: &Path, page: Page) -> std::io::Result<()> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let listener = runtime.block_on(async { listen(path) })?;
    let id = page.id.clone();
    thread::spawn(move || runtime.block_on(sock::serve(Arc::new(page), id, listener)));
    Ok(())
}

/// What one window shows.
struct Target {
    url: Url,
    title: String,
    port: u16,
    /// The socket path and the session ID. The `--empty` window has none.
    socket: Option<(PathBuf, String)>,
}

/// The `/empty` page. It has no window socket.
fn empty() -> Result<(), String> {
    let data = data_dir().map_err(|e| e.to_string())?;
    let port = client::port(&data)?;
    let url = format!("http://127.0.0.1:{port}/empty")
        .parse()
        .map_err(|_| "bad URL")?;
    show(Target {
        url,
        title: "Forkdeck".to_string(),
        port,
        socket: None,
    })
}

fn session(id: &str) -> Result<(), String> {
    let data = data_dir().map_err(|e| e.to_string())?;
    let url = client::register(&data, id)?;
    let path = sock::path(&data, id);
    // Another window of the session answers: give it the new URL.
    if let Ok(reply) = client::call(&path, "load", json!({"url": url})) {
        if reply["ok"] != true {
            return Err("the open window refused the URL".to_string());
        }
        ready();
        return Ok(());
    }
    let store = Store::new(&data).map_err(|e| e.to_string())?;
    let title = store.load_session(id).map_err(|e| e.to_string())?.title;
    let port = sock::url_port(&url, id).ok_or("the server sent a bad URL")?;
    let start: Url = url.parse().map_err(|_| "the server sent a bad URL")?;
    show(Target {
        url: start,
        title: format!("Forkdeck - {title}"),
        port,
        socket: Some((path, id.to_string())),
    })
}

/// Opens the Tauri window and runs it until the user closes it.
fn show(target: Target) -> Result<(), String> {
    let Target {
        url: start,
        title,
        port,
        socket,
    } = target;
    let profile = cache_dir()?;

    // The Wayland application ID comes from the program name.
    glib::set_prgname(Some(APP_ID));
    let port = Arc::new(AtomicU16::new(port));
    let listening = Arc::new(AtomicBool::new(false));
    let owns_socket = listening.clone();
    let path = socket.as_ref().map(|(path, _)| path.clone());
    let app = tauri::Builder::default()
        .setup(move |app| {
            let allowed = port.clone();
            let loaded = AtomicBool::new(false);
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(start))
                .title(title)
                .inner_size(1280.0, 860.0)
                .min_inner_size(480.0, 600.0)
                .data_directory(profile)
                .enable_clipboard_access()
                .on_navigation(move |url| {
                    url.scheme() == "http"
                        && url.host_str() == Some("127.0.0.1")
                        && url.port() == Some(allowed.load(Ordering::SeqCst))
                })
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .on_page_load(move |window, load| {
                    if load.event() != PageLoadEvent::Finished
                        || loaded.swap(true, Ordering::SeqCst)
                    {
                        return;
                    }
                    if let Some((path, id)) = &socket {
                        let page = Page {
                            window,
                            port: port.clone(),
                            id: id.clone(),
                        };
                        // With no socket, `focus` cannot raise this window. It still works.
                        match start_socket(path, page) {
                            Ok(()) => listening.store(true, Ordering::SeqCst),
                            Err(e) => eprintln!("warning: no window socket: {e}"),
                        }
                    }
                    ready();
                })
                .build()?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|e| e.to_string())?;
    app.run(move |_, event| {
        if let RunEvent::Exit = event
            && owns_socket.load(Ordering::SeqCst)
            && let Some(path) = &path
        {
            // A stale file is removed at the next start too.
            let _ = std::fs::remove_file(path);
        }
    });
    Ok(())
}
