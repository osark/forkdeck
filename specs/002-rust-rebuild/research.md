# Research: Forkdeck rebuild

Phase 0 output of `/speckit-plan`. Each entry gives the decision, the reason, and the rejected options.
The 001 decisions (R1 to R16 in [001 research.md](../001-decidemux/research.md)) stay in force, except the language, the web build, and the window.

Versions on 2026-12-22: Rust 1.100.1, tauri 2.13.1, leptos 0.8.23, axum 0.8.9, tokio 1.55, trunk 0.22.3. System: GNOME 46 on Wayland, WebKitGTK 2.52.

## R1. Workspace of three crates

**Decision**: `crates/core` (pure rules and types), `crates/ui` (Leptos), `crates/forkdeck` (the binary: CLI, server, AI, window, files).
**Reason**: `core` compiles to native code and to WebAssembly. The server and the UI share one definition of the JSON types.

| Rejected | Reason |
|---|---|
| One crate with feature flags | One wrong flag pulls Tauri into the WebAssembly build. |
| One crate for each Go package | Seven manifests for about 4,000 lines (rule VII). |
| `src-tauri` layout of the Tauri CLI | The window is one mode of the binary, not the app itself. |

## R2. Dependencies

Each entry has a reason (rule VII). An entry not in this table needs a new row first.

| Crate | Used by | Reason |
|---|---|---|
| `serde`, `serde_json` | all | JSON |
| `serde_ignored` | (removed) | `core::fold` finds unknown fields and reads field names in any case, as Go does. |
| `regex` | core | Masks, reply check, and ID rules are regular expressions in the Go code. |
| `chrono` | core, forkdeck | Local time and RFC 3339 with offset. The ledger prints both. |
| `leptos` (`csr`) | ui | Fixed decision |
| `web-sys`, `js-sys`, `wasm-bindgen`, `wasm-bindgen-futures` | ui | Fetch, the event stream reader, focus, `showModal`. Leptos already uses them. |
| `tokio`, `axum` | forkdeck | HTTP, event stream, socket, child process. Fixed decision. |
| `tauri` (and `tauri-build`) | forkdeck | Fixed decision |
| `futures-util` | forkdeck | The event stream body with exact bytes. Already in the tree through `axum`. |
| `subtle` | forkdeck | Constant-time compare of the token |
| `getrandom` | forkdeck | Token, session ID, and UUID. Already in the tree. |
| `nix` (`signal`, `process`, `user`) | forkdeck | `killpg`, `setsid`, and `getuid` with no `unsafe` in our code |
| `tempfile` (dev) | all | Test directories |
| `jsonschema` (dev, no default features) | core | Replaces `ajv` in the schema parity test. No default features: it must not get files from the network. |

| Rejected | Reason |
|---|---|
| `clap` | It refuses `-input`, exits `2` on a usage error, and changes the usage text. Parity needs exit `1`. A parser of about 60 lines is enough. |
| `time` | It can refuse to read the local offset in a process with threads. |
| `rust-embed`, `include_dir` | `build.rs` writes a table of `include_bytes!` lines in about 30 lines. It also fails with a clear text if the UI is not built. |
| `gloo-net`, `reqwest` | The UI has one small fetch wrapper. The binary makes no HTTP request. |
| `anyhow`, `thiserror` | Exit codes and HTTP codes need typed errors. A few small enums are enough. |
| `uuid`, `base64`, `data-encoding` | Three encoders of a few lines each |
| `stylance`, Tailwind | See R7. |

## R3. Native window as a separate process of the same binary

**Decision**: The CLI starts `forkdeck window <id>`. The window loads the local HTTP server. Details: [contracts/window.md](contracts/window.md).
**Reason**: `open` must return at once. A GTK failure must not stop the server or the CLI. All window modes show the same page from the same server.

| Rejected | Reason |
|---|---|
| Tauri inside `forkdeck serve` | A GTK panic stops the server and all browser tabs. The server also needs the display of its first caller. |
| Tauri IPC in place of HTTP | Two API paths to keep equal. `tab` mode needs HTTP in any case. |
| UI files through the Tauri asset protocol | The origin changes to `tauri://localhost`. The Origin check would need an exception (rule III). |
| Two binaries | Breaks rule IV. |
| URL in the process arguments | Other users can read the arguments. The URL holds the token. |

**Checked on this machine** with a small Tauri program and a hidden window:

| Question | Result |
|---|---|
| Does WebKitGTK run WebAssembly with the baseline policy? | No. `CompileError`. It runs with `script-src 'self' 'wasm-unsafe-eval'`. |
| Are the fragment, `localStorage`, `navigator.clipboard`, `<dialog>`, and CSS nesting available on `http://127.0.0.1`? | Yes |
| Time from start to page loaded | 1.2 s on the first run, 0.35 s after it |
| No usable display | GTK panics. Exit code `101`. |
| `DISPLAY` and `WAYLAND_DISPLAY` both unset on this desktop | The window still opens. A test of the variables would be wrong. |
| Size of the binary, dynamic libraries | 11 MB, 129 libraries |

## R4. Failure of the window: handshake with a 5-second limit

**Decision**: The window prints `ready` after the first page load. No `ready` in 5 seconds means failure, and the CLI opens a tab.
**Reason**: FR-006 needs a real signal. Page load also proves that the server answers.

| Rejected | Reason |
|---|---|
| Start the process and assume success (baseline for Chromium) | A missing display would show nothing. |
| Test `DISPLAY` first | Wrong on this desktop (R3). |
| Signal at window creation | Earlier by about 0.1 s, but it misses a failed page load. |

## R5. `focus` for the native window

**Decision**: Each window process listens on its own socket. The CLI sends `raise`. The server protocol does not change.
**Reason**: `window.focus()` in the page cannot raise a native window. The CLI already knows the session ID.

| Rejected | Reason |
|---|---|
| Page calls a Tauri command on the `focus` event | Gives a page from an HTTP origin access to native functions (rule III). |
| Window process reads the event stream | The server would count it as an open page. The idle stop and `listening` would be wrong. |
| Single-instance plugin | A dependency on D-Bus for one message |

**Open check**: GNOME on Wayland can refuse a focus request and show "is ready" instead. A headless test gave no result, because it has no input device.
The window phase must test this order on the real desktop, and keep the first one that works: (1) `unminimize`, `show`, `set_focus`. (2) `hide`, `show`, `set_focus`. (3) keep-above on, focus, keep-above off. (4) `GDK_BACKEND=x11` for the window process.

**Result** (2026-12-22, GNOME Wayland, seen in the `WAYLAND_DEBUG` log): method (1) sends `xdg_activation_v1.activate` and gets no keyboard focus. Method (2) gets keyboard focus on a new surface, in 3 of 3 runs. The code uses method (2). Methods (3) and (4) were not tried. No person looked at the screen.

**Blank window**: with `GDK_BACKEND=x11`, a test page drew correctly (captured with `xwd`). The Wayland window was not captured. The code does not set `WEBKIT_DISABLE_DMABUF_RENDERER`.

## R6. UI build: fixed file names and one external start script

**Decision**: Trunk with `filehash = false`, `inject_scripts = false`, and `public_url = "/assets/"`. `boot.js` loads the module. `index.html` holds no inline script.
**Reason**: Trunk normally writes an inline start script. The security policy blocks inline scripts. Hashed names give no benefit: each server start uses a new port, so no old cache applies.

| Rejected | Reason |
|---|---|
| `script-src 'unsafe-inline'` | Weakens the policy (rule III). |
| Nonce for each response | The server would have to change the HTML on each request. |
| `wasm-bindgen` CLI without Trunk | Trunk is a fixed decision. It also copies the CSS. |
| `wasm-opt` step | One more download. The file comes from the loopback device, so size matters little. `opt-level = "z"` and LTO are enough. |

The build downloads crates and one `wasm-bindgen` tool. The versions are pinned. After that, `make build OFFLINE=1` works with no network. Trunk 0.22.3 offline does not look in its own cache, so the Makefile puts the cached `wasm-bindgen` on `PATH`. The binary never uses the network (rule III).

## R7. CSS: keep the rules, replace the Svelte scope

**Decision**: Copy `tokens.css` and `app.css` with no change. Move each Svelte `<style>` block to `styles/<component>.css`. Wrap it in the root class of the component with CSS nesting.
**Reason**: Svelte adds a scope to each block. Plain CSS would mix equal class names, for example `.row`. WebKitGTK and Chromium both support nesting.

| Rejected | Reason |
|---|---|
| One global file with new class names | Each rule and each template line changes. Errors are hard to see. |
| `@scope` | Newer than nesting. No benefit here. |
| CSS-in-Rust crates | A dependency for a solved problem |

The nine `:global(...)` uses go to `app.css`, or lose the wrapper inside the nested block.

## R8. UI logic as pure modules, tested on the host

**Decision**: `rail`, `keys`, `cascade_view`, `chat`, `glossary`, `options`, `status`, `text`, and the event parser are pure Rust modules in `crates/ui/src/logic/`. `cargo test` runs them natively.
**Reason**: The Vitest files test the same pure modules. No browser is necessary.

| Rejected | Reason |
|---|---|
| `wasm-bindgen-test` with a headless browser | Slow, and it needs a driver. The Go app has no component tests either. |
| Move the logic to `core` | Only the UI uses it. |

## R9. Byte parity of the ledger

**Decision**: Port `render.go` line by line. Three checks prove it: the golden files, the prefix test, and `make parity` (plan.md, Test reuse).

Places where Rust and Go differ. Each needs a test:

1. `clip` cuts at 200 **bytes**. Go can cut in a character. JSON encoding then writes U+FFFD for each bad byte. Rust must give the same text.
2. In Go, `\b`, `\w`, `\d`, and `\s` match ASCII only. Write `(?-u:\b)` and the like, or explicit classes.
3. Title limits count characters, not bytes.
4. `%-28s` pads by characters. So does `{:<28}` in Rust.
5. `%q` quotes in the Go way. Rust `{:?}` differs for some characters. Use one small `quote` function.
6. Local time: `chrono::Local`. The session ID uses local time. Chat times are UTC with `Z`, not `+00:00`.
7. `strings.Fields` and `TrimSpace` split on Unicode space, as `split_whitespace` and `trim` do.
8. A duration prints as `3m0s`.

| Rejected | Reason |
|---|---|
| Accept a small difference in white space | FR-015 says 0 bytes. |
| Call the Go binary for the render | Keeps the old app in the product. |

## R10. Schema value stays `decidemux/v1`

**Decision**: The `schema` field keeps its value.
**Reason**: It names a file format. Old files hold it (FR-014), and a skill that writes it still works. FR-001 covers the product and the text for the user.

| Rejected | Reason |
|---|---|
| `forkdeck/v1` only | Old sessions do not load. |
| Both values | Two names for one format, with no benefit |
| Change old files at install | The copy would differ from the original. |

## R11. Processes and sockets

**Decision**: `serve` and `window` call `setsid` as their first step. The AI child uses `process_group(0)`, and a timeout calls `killpg`. The CLI commands use blocking `std` sockets. Only `serve` starts tokio.
**Reason**: No `unsafe` block. `open` and `show` start fast.

| Rejected | Reason |
|---|---|
| `pre_exec` with `setsid` | Needs `unsafe`. The CLI waits for `ping` or `ready`, so the child is detached before the CLI ends. |
| tokio in all commands | No benefit for one request and one reply |

## R12. No session: a page from the server

**Decision**: `GET /empty` is a static page. `forkdeck app` opens it like a session.
**Reason**: One code path for the window and the tab fallback. The user can read it with no terminal (US3).

| Rejected | Reason |
|---|---|
| GTK or Tauri message dialog | One more plugin. No fallback in a browser. |
| `notify-send` | It disappears, and it can be missing. |

## R13. Bundle by a script, not by the Tauri bundler

**Decision**: `make package` and a Bash `install`, on the model of a sibling app ([contracts/package.md](contracts/package.md)).

| Rejected | Reason |
|---|---|
| `cargo tauri build` (deb, rpm, AppImage) | Not the fixed shape. deb needs `sudo`. The AppImage tool needs a download. |
| `forkdeck install` command | More code in the binary. a sibling app uses a script. |

`tauri-cli` is not necessary for any step. Plain `cargo build` with the `custom-protocol` feature is enough.

## R14. Old conversations of Ask AI after the copy

**Decision**: If a card-only resume finds no conversation, start a new one (contracts/differences.md).
**Reason**: `claude` can keep conversations by working directory. The card-only directory is in the session directory, and the install changes its path.

| Rejected | Reason |
|---|---|
| Run in the old directory | It breaks when the user removes the old data. |
| No change | Ask AI fails for each old card-only conversation (FR-014). |

## R15. Line budget

Production code only. A test file ends in `_test.rs` or is in a `tests/` directory.

| Part | Now | Budget |
|---|---|---|
| `core`: model, validate, mask, cascade, ledger, reply check, API types | Go: about 1,500 | 1,700 |
| `forkdeck`: store, server, socket, AI, CLI | Go: about 2,700 | 3,100 |
| `forkdeck`: window, `/empty`, `app`, `build.rs` | Go: 94 | 500 |
| `ui`: Rust | TypeScript 1,200 and Svelte 1,390 | 3,300 |
| `ui`: CSS and HTML | 2,600 | 2,700 |
| Package and parity scripts | 19 | 300 |
| **Total** | about 9,500 | **11,600**, limit 12,000 |

The reserve is small. If a phase passes its budget by 15%, the implementer must say so in the commit.
