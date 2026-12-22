# CLI contract: `decidemux`

The CLI follows the shape of a sibling app (constitution, Additional Constraints).
All output is UTF-8. Human output goes to stdout. Errors go to stderr.
With `--json`, stdout holds exactly one JSON document.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Usage error (unknown command or flag) |
| 2 | Input failed validation (`open`) |
| 3 | Session not found |
| 4 | Server did not start or did not answer in 3 seconds |
| 5 | File write failed |

## `decidemux open --input <file> [--window app|tab|none] [--json]`

1. Reads and checks `<file>` against the schema rules (`contracts/session.schema.json` plus data-model.md validation rules).
2. If the check fails, prints one line per problem to stderr and exits `2`. No session directory exists after a failure.
3. Creates `sessions/<id>/` with `session.json`, `token`, and an empty `answers.jsonl`. Writes `ledger.md` with the harvest table.
4. Connects to the socket. If no server answers, starts `decidemux serve` detached and waits up to 3 seconds.
5. Sends `register` (contracts/socket.md). Gets the URL.
6. Opens the window (`--window`, default: app if a Chromium-family browser exists, else tab).
7. Prints and exits. It never waits for the user (FR-001).

Human output:

```text
20261221-1402-k3f9
opened an app window: google-chrome-stable
warning: D04.sources[0]: home path masked in the ledger
```

`--json` output:

```json
{ "id": "20261221-1402-k3f9", "window": "app", "browser": "google-chrome-stable", "warnings": ["D04.sources[0]: home path masked in the ledger"] }
```

Validation error example on stderr, exit `2`:

```text
error: D04.options[1].blast_radius: rows differ from option A (want Cost, Risk; got Cost)
error: D07.depends_on[0].id: unknown decision D99
error: cycle: D02 -> D05 -> D02
```

The URL with the token is never printed. `--window none` is the only exception. It prints the URL on stdout, for a remote or headless test.

`open --resume <id>` opens the window for an existing session. It reads no input file (US3-5).

## `decidemux show <id> [--json]`

Reads the session files directly. It needs no server. It never changes a file (FR-037).

Human output: the handoff line (if any), the counter, then one line per decision.

```text
handoff: run the full conflict scan, then apply (next step: apply)
4 of 10 · 6 left
D01  decided   A. Every renewal request
D02  implied   B (by D01), accept?
D03  pending
D04  deferred  owner: Sam, blocks: D06
D05  moot      (by D02)
```

`--json` output:

```json
{
  "id": "20261221-1402-k3f9",
  "title": "Phase 1 proposed items",
  "ledger": "~/.local/share/decidemux/sessions/20261221-1402-k3f9/ledger.md",
  "counts": { "decided": 1, "verified": 0, "deferred": 1, "moot": 1, "pending": 1, "implied": 1, "stale": 0, "conflict": 0 },
  "done": 4, "left": 6, "closed": false,
  "handoff": { "next_step": "apply", "rescan": true },
  "items": [
    { "id": "D01", "state": "decided", "answer": "A", "label": "Every renewal request", "note": "", "chats": 2, "flagged_replies": 0 },
    { "id": "D02", "state": "implied", "implied_option": "B", "implied_by": ["D01"] },
    { "id": "D04", "state": "deferred", "owner": "Sam", "blocks": "D06" }
  ]
}
```

`handoff` is `null` until the user closes the session. `closed` is `true` after a `handoff` entry.

## `decidemux list [--json]`

Lists sessions, newest first. One line per session: ID, title, counts by state.

```text
20261221-1402-k3f9  Phase 1 proposed items   4 of 10 · 6 left   open
20260303-0930-a7c2  Build pipeline           6 of 6 · 0 left    closed
```

`--json` gives an array of the `show --json` header fields (no `items`).

## `decidemux focus <id>`

Sends `focus` over the socket. If a page of the session listens, the page takes focus. If no page listens, the CLI opens the window again. If the server is down, `focus` starts it like `open` does. Exit `3` if the session does not exist.

## `decidemux skill`

Prints the agent instructions in Markdown to stdout. The `/decidemux` skill runs it with `!`decidemux skill``, like a sibling app. The text covers:

1. How to build the input file. It prints the path of `schema/session.schema.json` and one small example.
2. How to open a session: `decidemux open --input <file> --json`. Keep the ID.
3. Tell the user to answer in the window, then say "done".
4. On "done": run `decidemux show <id> --json`. Read the ledger path from it.
5. If `handoff.rescan` is true, run the full conflict scan of `decision-walkthrough` on the ledger before any next step.
6. Never write to the session files.

## `decidemux serve` (internal)

Starts the server. Not for direct use. `open` and `focus` start it.
It binds `127.0.0.1:0`, listens on the socket, and exits after 30 idle minutes.
If another server already holds the socket, it exits `0` at once.
