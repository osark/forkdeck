# HTTP and event-stream API

The server listens on `127.0.0.1:<random port>`. It uses the Go 1.22 `ServeMux` patterns below. All JSON is UTF-8.

## Access rules (FR-006, constitution III)

Each rule runs on every request, in this order. Any failure returns `403` with the body `forbidden`. The server logs no token.

1. **Host**: the `Host` header must equal `127.0.0.1:<port>`. This rule stops DNS rebinding.
2. **Origin**: if the `Origin` header exists, it must equal `http://127.0.0.1:<port>`. A `POST` must carry `Origin`.
3. **Token**: every path under `/api/` must carry `Authorization: Bearer <token>`. The token must match `sessions/{id}/token` of the `{id}` in the path. The compare uses `crypto/subtle.ConstantTimeCompare`.
4. **Body**: a `POST` must have `Content-Type: application/json`. The body limit is 64 KiB.

Headers on every response:

```text
Content-Security-Policy: default-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'
X-Content-Type-Options: nosniff
Referrer-Policy: no-referrer
Cache-Control: no-store            (API responses only)
```

The token reaches the page in the URL fragment: `/s/{id}#<token>`. The page removes the fragment with `history.replaceState` and keeps the token in memory. See research.md R7.

## Static routes (no token)

| Method and path | Response |
|---|---|
| `GET /s/{id}` | `index.html`. Holds no session data. |
| `GET /assets/{file}` | Built JS and CSS from the embedded `dist/` |

## API routes (token required)

### `GET /api/s/{id}/state`

Returns the full view model.

```json
{
  "session": { "id": "…", "title": "…", "mode": "triage", "source_mode": "fork" },
  "decisions": [ { "...": "input fields of one decision, home paths masked" } ],
  "items": [ { "id": "D01", "state": "decided", "answer": "A", "level": 0, "upstream": [], "downstream": ["D02"], "implied_option": "", "implied_by": [], "moot_by": "", "stale_by": "", "conflict_with": [] } ],
  "counts": { "decided": 1, "pending": 9 },
  "done": 1, "left": 9,
  "chats": { "D01": 2 },
  "closed": false,
  "ai": { "available": true, "busy": false }
}
```

`source_mode` is `fork` when the input names a source session, else `card-only`.

### `POST /api/s/{id}/answers`

One user action. The server appends to `answers.jsonl`, renders the ledger, and then replies (FR-016).

Request:

```json
{ "decision": "D03", "action": "pick", "option": "B", "note": "", "confirm": "B" }
```

| `action` | Required fields | Rule |
|---|---|---|
| `pick` | `option` | If the option is `one-way`, `confirm` must equal the option key (FR-033) |
| `defer` | `owner` | `blocks` is optional |
| `undo` | none | The item must have an active answer |
| `accept_implied` | none | The item must be in state `implied` |
| `reject_implied` | none | The item must be in state `implied` |

Response `200`:

```json
{ "seq": 7, "changes": [ { "id": "D05", "from": "pending", "to": "implied", "by": "D03" } ], "state": { "...": "same shape as GET state" } }
```

Errors:

| Code | When | Body |
|---|---|---|
| `400` | Unknown decision, option, or action. Missing field. | `{ "error": "D03: unknown option Z" }` |
| `409` | One-way pick with no valid `confirm`. Undo with nothing to undo. Session closed. | `{ "error": "…", "irreversible": ["…"] }` |
| `500` | Ledger render or write failed | `{ "error": "ledger write failed: <reason>" }` |
| `507` | Disk full on append | `{ "error": "disk full" }` |

On `500` or `507`, the UI shows a blocking message and stays on the card.

### `POST /api/s/{id}/implied/accept-all`

Writes one `accept_implied` entry per item in state `implied`. Skips items in `conflict`. Response as for `answers`, with `seq` of the last entry.

### `POST /api/s/{id}/close`

Request: `{ "next_step": "apply" | "amender" | "ledger-only", "rescan": true }`.
Writes a `handoff` entry and the `## Handoff` ledger section (R14). It starts no agent.
Response `200`: `{ "seq": 12 }`. A second close adds a new `handoff` entry. `show` uses the last one.

### `POST /api/s/{id}/ask`

Request:

```json
{ "decision": "D03", "quick": "what_breaks", "term": "", "text": "What breaks if I pick B?" }
```

`quick` is optional: `explain`, `what_if`, `what_breaks`, `who_affected`, `more_detail`, `term`. If `quick` is set, `text` can be empty. The server builds the question from a fixed template.

Response `202`: `{ "turn": 3 }`. The reply streams on the event stream.

Errors: `409` if a question already runs in this session. `503` if the backend command is missing (`{ "error": "AI is not available: claude not found" }`). Answers still work (spec edge case).

### `GET /api/s/{id}/chat/{decision}`

Returns all lines of `chat/<decision>.jsonl` as an array. Used when the user opens a card.

### `GET /api/s/{id}/events`

`Content-Type: text/event-stream`. The page reads it with `fetch`, because `EventSource` cannot send the `Authorization` header. The server sends a comment line `: ping` every 15 seconds.

| Event | Data | When |
|---|---|---|
| `ai.start` | `{ "decision": "D03", "turn": 3, "mode": "fork" }` | The backend process started |
| `ai.delta` | `{ "turn": 3, "text": "…" }` | A text chunk arrived |
| `ai.done` | `{ "turn": 3, "flag": null }` or `{ "turn": 3, "flag": { "kind": "pick", "match": "I recommend B" } }` | The reply is complete and checked (R11) |
| `ai.error` | `{ "turn": 3, "error": "timeout after 3m" }` | The backend failed or timed out |
| `state` | `{ "seq": 8 }` | Another page or tab wrote an answer. The page fetches `state` again. |
| `focus` | `{}` | `decidemux focus <id>` ran |

The panel shows the label "AI output, checking…" during `ai.delta`. It shows the warning bar, if any, at `ai.done`.

## Test cases (SC-007)

`internal/server/auth_test.go` must cover, before the handler code exists (V):

1. No `Authorization` header: `403`.
2. Token of another session: `403`.
3. Right token, `Host: localhost:<port>`: `403`.
4. Right token, `Host: evil.example:<port>`: `403`.
5. Right token, `Origin: http://evil.example`: `403`.
6. `POST` with right token and no `Origin`: `403`.
7. `POST` with right token and right `Origin`: `200`.
8. A listener check: the server address is `127.0.0.1`, never `0.0.0.0` or `[::]`.
