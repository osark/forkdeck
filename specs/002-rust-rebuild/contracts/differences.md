# Differences from the 001 contracts

The files in [001 contracts](../../001-decidemux/contracts/) stay in force: `cli.md`, `http-api.md`, `socket.md`, `ai-backend.md`, `ui.md`, `session.schema.json`.
Read `forkdeck` for `decidemux` in commands, paths, and variables. If a contract and the Go code disagree, the Go code wins.
This file lists every other difference.

## Names

| Old | New |
|---|---|
| `DECIDEMUX_DATA_DIR`, `DECIDEMUX_AI_CMD` | `FORKDECK_DATA_DIR`, `FORKDECK_AI_CMD` |
| `decidemux.sock` | `forkdeck.sock` |
| `pkill -f "decidemux serve"` | `pkill -f "forkdeck serve"` |
| `localStorage` key `decidemux.options` | `forkdeck.options` |
| Schema value `decidemux/v1` | No change (data-model.md) |

## CLI

- **Window mode `app`** (also the default) opens the native window (window.md). Output: `opened an app window: native`. JSON: `"window": "app", "browser": "native"`.
- **Fallback.** If the native window fails, the CLI opens a tab with `xdg-open`. It adds the warning `no native window: <reason>`. The warning is in `warnings` with `--json`, else on stdout like the other warnings.
- If the tab fails too, the baseline applies: a message on stderr, then the URL on stdout.
- **`forkdeck focus <id>`** also brings a native window to the front (window.md).
- **`forkdeck app`** takes no argument. It opens the newest session of `forkdeck list` like `open --resume <id>`, and prints the same output. A closed session counts.
  - If no session exists, it prints `error: no session exists` on stderr, opens the `/empty` page like a session window, and exits `3`.
- **`forkdeck list`** ignores a session directory whose name starts with a dot. An install that stopped can leave one (package.md).
- **`forkdeck window`** is internal, like `serve` (window.md). The usage text does not list it.
- `forkdeck` accepts the flag forms of the Go `flag` package: `-input x`, `--input x`, `--input=x`.

## HTTP

- `Content-Security-Policy` adds `script-src 'self' 'wasm-unsafe-eval'`. WebAssembly needs it. Inline scripts and `eval` stay blocked.
- `GET /empty` returns a static page: no session exists, and how to make one. It needs no token, runs no script, and holds no data. The Host and Origin rules apply.
- `GET /assets/{file}` serves the Trunk output. File names have no hash.

## Ask AI

- If a **card-only** resume fails with `No conversation found`, the backend starts a new card-only conversation. Reason: `claude` can keep conversations by directory, and the install copies sessions to a new directory (FR-014). The baseline has no fallback here.

## Accepted text differences

These texts come from a library, so the words after the prefix can differ. The prefix, the exit code, and the HTTP status stay equal.

- JSON parser errors: `input: ...`, `bad JSON: ...`
- Operating system errors, for example `permission denied`
- Usage text of a bad flag

JSON documents are equal by value, not by byte: Go escapes `<`, `>`, and `&`, and sorts map keys. The ledger is equal by byte (FR-015).
