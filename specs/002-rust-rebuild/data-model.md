# Data model: Forkdeck rebuild

The entities, the answer log, the rail states, and the cascade rules do not change. See [001 data-model.md](../001-decidemux/data-model.md).
If that file and the Go code disagree, the Go code wins. This file lists only the differences.

## Files

```text
$FORKDECK_DATA_DIR, else $XDG_DATA_HOME/forkdeck, else ~/.local/share/forkdeck   (mode 0700)
├── forkdeck.sock                # server socket (001 contracts/socket.md)
├── window-<id>.sock             # one for each open native window (contracts/window.md)
└── sessions/<id>/               # same layout as 001

$XDG_CACHE_HOME/forkdeck/webview # WebKitGTK profile. Holds no decision state.
```

The 001 `browser/` directory does not exist. The code never used it.

## Format identifiers that keep the old name

These values are file formats, not product names. A change breaks old files (FR-014).

| Value | Where | Rule |
|---|---|---|
| `decidemux/v1` | `schema` field of `session.json` and of the input | The only accepted value. Unchanged. |

The `$id`, `title`, and `description` of the JSON Schema use the new name. No session file holds them.

## Shared Rust types

`crates/core` holds the types. The server and the UI use the same types, so the JSON shape has one source.

| Go type | Rust module |
|---|---|
| `session.Session`, `Decision`, `Option`, `Answer`, `ChatEntry` | `core::model` |
| `cascade.ItemState`, `Change`, `Counts` | `core::cascade` |
| `server.stateView`, `answerReq`, `answerResp`, `askReq`, event payloads | `core::api` |

Rules for the serde attributes:

1. Each `omitempty` field in Go gets `skip_serializing_if` in Rust, with the same empty test.
2. Each field has a default. A JSON `null` gives the default, as in Go. The validator reports a missing value, not the parser.
3. `parse` refuses an unknown field in the input. `load_session` ignores one in a stored file, as in Go.
4. Field order in the struct is the field order in the file.

For rule 3, both readers use one type. `parse` finds the unknown fields with `serde_ignored`.

## Bundle

| Path in the bundle | Content |
|---|---|
| `.forkdeck-bundle` | Ownership marker. One line: `forkdeck`. |
| `.forkdeck-release` | Version and git commit |
| `bin/forkdeck` | The binary |
| `install` | The install script (contracts/package.md) |
| `share/applications/net.arkdev.Forkdeck.desktop` | Desktop entry |
| `share/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg` | Icon |
| `share/forkdeck/skill/SKILL.md` | Agent skill wrapper |

## Native window states

| State | Meaning | Next |
|---|---|---|
| starting | The process runs. It has not printed `ready`. | ready, or failed |
| ready | The page finished its first load. The process printed `ready` A session window then listens on `window-<id>.sock`. | closed |
| failed | The process ended, or 5 seconds passed. The CLI stops the process and opens a browser tab. | none |
| closed | The user closed the window. The process deletes its socket and ends. | none |
