# Native window contract

The native window is a separate process: `forkdeck window <id>`. The CLI starts it. The user does not run it.
The page in the window is the same page that a browser tab shows.

## Start and handshake

1. The CLI makes sure that the server runs (001 `cli.md`, `open` steps 4 and 5).
2. The CLI starts `forkdeck window <id>` (or `forkdeck window --empty`) with a pipe on stdout, and with stdin and stderr on `/dev/null`. The token never goes into the arguments.
3. The window process calls `setsid`, then asks the server for the URL with `register`. For `--empty`, it uses the port from `ping`.
4. It opens one Tauri window on that URL.
5. When the first page load finishes, it prints the line `ready` on stdout. It writes nothing after that, because the CLI closes the pipe.
6. The CLI reads `ready` and returns. It does not wait for the window to close.

The window failed if the process ends before `ready`, or if 5 seconds pass. Then the CLI kills the process and opens a browser tab (differences.md, CLI).
A missing display is such a failure: GTK stops the process. The CLI does not test `DISPLAY` first, because GTK can also find a Wayland display with no variable set.

`ready` proves that the page loaded. It does not prove that the graphics driver drew it (plan.md, Risks).

## Window settings

| Setting | Value |
|---|---|
| Title | `Forkdeck - <session title>`. For `--empty`: `Forkdeck`. |
| Size | 1280 x 860, minimum 480 x 600 |
| Tauri capabilities | None. The page has no access to native commands. |
| Navigation | Only `http://127.0.0.1:<port>`. All other navigation is refused. |
| New windows | Refused |
| Clipboard | `enable_clipboard_access`, for the copy buttons |
| Web profile | `$XDG_CACHE_HOME/forkdeck/webview` |
| Application ID and icon | `net.arkdev.Forkdeck` |

## Window socket

A ready window listens on `window-<id>.sock` in the data directory. The envelope, the modes, the peer check, and the deadlines are those of 001 `socket.md`.

| `cmd` | `args` | Effect |
|---|---|---|
| `raise` | `{}` | Restore, show, and focus the window |
| `load` | `{ "url": "..." }` | Load the URL, then do `raise`. The URL must have the host `127.0.0.1` and the path `/s/<id>`. |

Both reply `{ "ok": true }`.

## One window for each session

If a window process starts and `window-<id>.sock` answers, it sends `load` with the new URL, prints `ready`, and ends. The user sees the first window come to the front.
If the socket file exists but refuses the connection, the process deletes the file and continues.

A `--empty` window has no session ID. It creates no socket.

## `forkdeck focus <id>`

1. Start the server if it does not run, then send `focus` to it (baseline).
2. If the reply is `listening: true`, also send `raise` to the window socket. If no window listens there, a browser tab holds the page: ignore the error. Print `focused <id>`.
3. If the reply is `listening: false`, start the window as `open` does.

## Tests

- The handshake runs against small fake programs: one prints `ready`, one exits, one waits. No display is necessary.
- The socket tests use a fake window object.
- The real window is a manual check in [quickstart.md](../quickstart.md).
