# Research: decidemux

Phase 0 output of `/speckit-plan`. Each entry gives the decision, the reason, and each rejected option with its reason.
Each entry names the constitution principles it touches (I to VII).
No item stays `NEEDS CLARIFICATION`.

## R1. Language, runtime, and dependencies

- **Decision**: Go 1.22 with the standard library only. `net/http` with the Go 1.22 `ServeMux` method patterns (`GET /api/s/{id}/state`). `embed` for the web build. No Go module outside the standard library.
- **Reason**: Go 1.22 is installed. The 1.22 mux removes the need for a router. One static binary follows from `CGO_ENABLED=0` (IV, VII).
- **Rejected**:
  - Rust with gpui, like a sibling app: Rust is not installed. The user chose Go.
  - A Go router (chi, gorilla/mux): the 1.22 mux has method and wildcard patterns. A router adds a dependency for no gain (VII).
  - A Go JSON Schema library (`santhosh-tekuri/jsonschema`): it adds a run-time dependency. A hand-written validator is about 200 lines and gives better messages with the item ID and field (FR-002). See R3.

## R2. Frontend stack

- **Decision**: Vite, TypeScript, and Svelte 5. Node is pinned in `.nvmrc` to the current Node LTS major (`24`). Node is a build tool only (IV).
- **Reason**: Svelte compiles away most of its run time. Its built-in transitions cover the rail animation. Svelte runes give reactive state with no store library.
- **Preact fallback**: not used. No reason to fall back was found. Svelte 5 is stable, its compiler is a dev dependency only, and the test plan tests pure TypeScript modules, not components.
- **Rejected**:
  - Preact: it needs hooks plus a separate animation approach. The bundle is smaller, but the code for the rail and toasts is larger.
  - React: the bundle is about 4 times larger. It adds nothing for one screen.
  - Vanilla TypeScript: no reactivity. Manual DOM updates for the rail, card, and chat cost more lines than Svelte.
  - Lit or web components: more boilerplate for the same screen. No team knowledge gain.
- **Node version**: the machine has Node v16.15.1. Vite 6 needs Node 18 or newer. `nvm install` reads `.nvmrc`. Nothing changes outside the project.

### Dependency table (VII)

| Dependency | Where | Run time or dev | Reason | Simpler option rejected because |
|---|---|---|---|---|
| Go standard library | Go | run time | HTTP, embed, JSON, crypto, exec | Not optional |
| `svelte` (5.x) | web | compiled into the bundle | Reactive UI with transitions in few lines | Vanilla TS needs more code (R2) |
| `vite` | web | dev | Build and dev server for TS and Svelte | Hand-made esbuild script needs a Svelte plugin anyway |
| `@sveltejs/vite-plugin-svelte` | web | dev | Svelte compiler for Vite | Required by Svelte with Vite |
| `typescript` | web | dev | Type check (constitution: TypeScript) | Not optional |
| `svelte-check` | web | dev | Type check of `.svelte` files | `tsc` cannot read `.svelte` files |
| `vitest` | web | dev | Unit tests for `rail.ts`, `cascadeView.ts`, `keys.ts` (V) | Node test runner needs a separate TS loader |
| `ajv` (8.x) | web | dev, test only | Checks that the fixtures and `session.schema.json` agree with the Go validator (R3) | No other way to test the published schema without a Go dependency |

No component test library and no `jsdom`. UI rules live in pure TypeScript modules. Vitest tests these modules directly.

## R3. Input format and schema

- **Decision**: JSON input with `"schema": "decidemux/v1"`. The published contract is `contracts/session.schema.json` (JSON Schema 2020-12). The build copies it to `schema/session.schema.json`. The Go validator in `internal/session/validate.go` is the run-time check. A Vitest test runs `ajv` over the same valid and invalid fixtures. Both checks must accept and reject the same files.
- **Reason**: an agent writes JSON reliably. A published schema lets the `decision-walkthrough` skill check its output before `open` (FR-002). The Go validator gives one message per problem, with the item ID and field.
- **Shape decisions**:
  - The dependency rule lives on the dependent item: `depends_on: [{"id": "D01", "on": ["A"]}]`. The item is relevant only when D01 resolves to an option in `on`. Without `on`, the link sets order and the rail highlight only.
  - The implication rule lives on the option: `implies: [{"id": "D05", "option": "B"}]`.
  - Every option of one decision has the same `blast_radius` row names in the same order (FR-013). The validator rejects a mismatch.
  - A `recommended` option must carry `against`, the strongest argument against it (FR-014).
  - Enums copy the skill: `kind` is `decision` or `assumption`. `tier` is `T1`, `T2`, or `T3`. `origin` is `user-decided`, `claude-proposed`, `document-stated`, or `unknown`, with an optional `origin_note`. `mode` is `triage`, `all-one-by-one`, or `blockers-only`.
  - `sources` are free strings, because sample ledgers hold `path:line` and also text such as "review note item 2".
  - Option keys are one uppercase letter, `A` to `I`. Keys `1` to `9` map to them in order.
- **Rejected**:
  - YAML input: it needs a parser dependency. Agents make more indentation errors in YAML.
  - Markdown input (parse a pre-filled ledger): a ledger has no option table, no blast-radius rows, and no rules. Parsing free Markdown is fragile.
  - `moots: [...]` on the option instead of `depends_on.on`: it splits one rule across two items. The spec names `depends_on`.
  - A JSON Schema library in Go: see R1.

## R4. Process model, socket, and CLI

- **Decision**: one server process per user. The CLI talks to it over a Unix socket with newline-delimited JSON. `open` and `focus` use the socket. `show` and `list` read the session files directly. `open` starts the server with `decidemux serve` (detached, `setsid`) if the socket does not answer, then waits up to 3 seconds for the socket. See `contracts/cli.md` and `contracts/socket.md`.
- **Reason**: `open` must return at once (FR-001). File reads make `show` work while the app runs, after a crash, and with no server (FR-037). It uses the same Go code as the server, so the output is the same.
- **Paths**: the data directory is `$XDG_DATA_HOME/decidemux`, default `~/.local/share/decidemux`, mode `0700`. The socket is `decidemux.sock` in it, mode `0600`. Session files are mode `0600`. Another local user cannot connect or read (spec edge case "second user").
- **Server life**: the server exits after 30 minutes with no socket request and no open event stream. The next `open` starts it again.
- **Rejected**:
  - One server per session: many ports and processes for a list of sessions. `focus` and `list` get harder.
  - HTTP for the CLI too: the CLI then needs the port and a token. The socket has file permissions for free.
  - Blocking `open --wait`: Bash calls in Claude Code end after 10 minutes. A long wait breaks the agent (plan, critical review 7).
  - `show` through the socket: it fails when the server is down. File reads always work.

## R5. Window mode (FR-006a)

- **Decision**: the CLI looks for a Chromium-family browser on `PATH` in this order: `google-chrome-stable`, `google-chrome`, `chromium`, `chromium-browser`, `brave-browser`, `microsoft-edge`. If it finds one, it runs `<browser> --app=<url> --user-data-dir=<data>/browser --no-first-run`. If it finds none, it runs `xdg-open <url>` and prints `opened a browser tab (no Chromium-based browser found)`. The flag `--window app|tab|none` overrides the search. `none` prints the URL only.
- **Reason**: a separate profile directory gives a real app window. It also keeps browser extensions of the main profile away from the token.
- **Rejected**:
  - `--app` in the main profile: extensions see the page and the token. The window joins the main browser session.
  - A webview library (`webview/webview` Go binding): it needs CGO and WebKitGTK. It breaks the static binary (IV).
  - Electron or Tauri: a second run time. Not one Go binary (IV).
- **Constitution note (III)**: III says "The only child process it starts is the configured AI backend." The CLI starts the server and the browser. The server starts only the AI backend. The plan reads "it" as the server. See plan.md, Complexity Tracking, for a proposed PATCH amendment.

## R6. `focus`

- **Decision**: `focus <id>` asks the server over the socket. If a page for that session holds an open event stream, the server sends a `focus` event. The page calls `window.focus()` and shows a short highlight. If no page listens, the CLI opens the window again (R5).
- **Rejected**: `wmctrl` or `xdotool`: extra tools that are not always installed. They also fail on Wayland.

## R7. Security: token, Origin, Host (III, FR-006)

- **Decision**:
  - The server listens on `127.0.0.1:0` (random port). Never `0.0.0.0`, never `localhost` (it can resolve to `::1` or other).
  - Each session has a 32-byte random token from `crypto/rand`, base64url. It is stored in `sessions/<id>/token` (mode `0600`). The ledger never holds it.
  - The window URL is `http://127.0.0.1:<port>/s/<id>#<token>`. The token is in the fragment, so the browser never sends it in a request line, a history entry on the server, or a `Referer`.
  - The page reads the fragment, keeps the token in memory, and removes the fragment with `history.replaceState`.
  - Every `/api/` request needs `Authorization: Bearer <token>` for that session. The server compares with `crypto/subtle.ConstantTimeCompare`.
  - Every request needs `Host` equal to `127.0.0.1:<port>`. This stops DNS rebinding.
  - If a request has an `Origin` header, it must equal `http://127.0.0.1:<port>`. A `POST` must have an `Origin` header.
  - Any failure returns `403` with no body detail. Static assets (`/assets/*`, `/s/{id}`) need no token. They hold no session data.
  - The server sends `Content-Security-Policy: default-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'`, `X-Content-Type-Options: nosniff`, and `Referrer-Policy: no-referrer`.
- **Event stream**: the browser `EventSource` cannot send a header. The page reads the stream with `fetch` and a `ReadableStream` reader (about 40 lines in `api.ts`). The wire format stays `text/event-stream`.
- **Rejected**:
  - A cookie: cookies do not isolate by port. Every local server on `127.0.0.1` gets the cookie.
  - The token in the query string: it shows in the history of the browser and in any log.
  - `EventSource` with the token in the query: same leak.
  - One token for the whole server: the constitution asks for a per-session token. A leak of one session must not open the others.

## R8. Ledger writing and crash safety (I, FR-016 to FR-021, FR-034)

- **Decision**: `answers.jsonl` is the write-ahead log. Each pick is one JSON line. The order of a write:
  1. Append the line to `answers.jsonl` and call `fsync`.
  2. Render the full `ledger.md` from `session.json`, `answers.jsonl`, and the `chat/` files. Write it to `ledger.md.tmp`, `fsync`, then `rename`.
  3. Then answer the HTTP request. The UI moves to the next card only after this answer (FR-016).
- **Append-only proof**: the renderer is a pure function of an append-only log. Old log entries render to the same text every time. A test checks that the `## Log` section of ledger N is a prefix of the `## Log` section of ledger N+1. Only harvest status cells change, as the template rules allow.
- **Crash recovery**: on load, the reader skips a last line that has no trailing newline or is not valid JSON. The next append truncates that partial line first. Then the app renders the ledger again (US3-6).
- **Write failure**: if step 1 or 2 fails, the API returns `507` or `500` with the reason. The UI shows a blocking error and stays on the card (spec edge case).
- **Masking**: the renderer replaces the home directory prefix with `~`. It masks strings that match a short list of secret patterns (`sk-`, `ghp_`, `github_pat_`, `AKIA`, `-----BEGIN`, `password=`, `token=`). `open` prints one warning per masked field (FR-021).
- **Rejected options for "rejected" lines**: the template needs `B. <label>: rejected. <reason>`. The input has no reason per user. The renderer writes the option `summary` as the reason. If the user types a note on the pick, the note goes into `Verbatim`.
- **Rejected**:
  - Append text to `ledger.md` and edit the harvest cell in place: two code paths and a torn file on crash.
  - SQLite or BoltDB: the constitution forbids a database (IV).
  - Ledger as the only file, with `answers.jsonl` dropped: parsing Markdown back is fragile. The constitution names `answers.jsonl` as the second rebuild source.

## R9. Cascade engine (II, FR-030 to FR-032)

- **Decision**: one pure Go function `cascade.Derive(session, answers) -> []ItemState` replays the log every time. The server and `show` both call it. The browser never computes the cascade. It shows what the server returns and computes only the visual diff. Full rules are in `data-model.md`.
- **Reason**: replay makes undo restore earlier states with no extra code (US3-3). One implementation means `show --json` and the UI always agree.
- **Rejected**:
  - Cascade in TypeScript too: two copies drift apart (II spirit).
  - Stored state per item: it can disagree with the log after a crash (I).
  - A full conflict scan in the app: the skill owns it (II).

## R10. AI backend and the forked read-only session (FR-024 to FR-029)

- **Decision**: one Go interface in `internal/ai`:

  ```go
  type Backend interface {
      Ask(ctx context.Context, req Request) (<-chan Event, error)
  }
  ```

  The only implementation in v1 is `ClaudeBackend`. It runs the `claude` binary (`DECIDEMUX_AI_CMD` overrides the path). The command, the first time a decision gets a question, with a source session:

  ```sh
  claude -p --verbose \
    --output-format stream-json --include-partial-messages \
    --resume <source_session_id> --fork-session \
    --tools "Read,Grep,Glob" --allowed-tools "Read,Grep,Glob" \
    --permission-mode dontAsk --permission-prompts none \
    --strict-mcp-config --disable-slash-commands \
    --append-system-prompt "<rules from internal/ai/prompt.go>" \
    "<question built from the card>"
  ```

  - The working directory is `source.cwd` from the input. Claude finds a session by ID inside the project of the working directory.
  - The first `system` event of the stream gives the new `session_id` of the fork. The app saves it in the chat file. Later questions on the same decision run with `--resume <fork_id>` and no `--fork-session`. The fork belongs to decidemux, so the source session never changes.
  - With no source session, the first call uses `--session-id <new uuid>` and the working directory `sessions/<id>/ai/`. That directory holds only `card-<Dxx>.md`. The read tools then see the card only (FR-028).
  - One question runs at a time per session. A second request gets `409`. Each run has a 3-minute deadline. The app kills the process group on timeout or on cancel.
- **Flag reasons** (from `claude --help`, version 2.1.353):
  - `--tools "Read,Grep,Glob"` sets the built-in tool set. `Bash`, `Edit`, `Write`, and `WebFetch` do not exist in the session.
  - `--allowed-tools` with the same list lets these three run with no prompt.
  - `--permission-mode dontAsk` and `--permission-prompts none` deny any other tool with no prompt.
  - `--strict-mcp-config` with no `--mcp-config` loads no MCP server. MCP tools can write.
  - `--disable-slash-commands` stops skills from running.
  - `--verbose` is required by `-p` with `stream-json`.
  - `--include-partial-messages` gives text deltas for the live panel.
- **Option after a check**: `--restricted` ignores user and project settings and confines file tools to the working directories. Add it only if quickstart check V5 passes with `--resume`. It can hide hooks or settings that the resumed session needs.
- **Rejected**:
  - `--allowed-tools` alone: it only pre-approves. Other tools stay available and can ask for approval.
  - `--no-session-persistence`: the fork cannot be resumed for a follow-up question.
  - Resume the source session without `--fork-session`: the questions then land in the source session of the agent (FR-029 forbids this).
  - The Claude API directly: it needs an API key and network code in the app (III: no network call of its own).
  - An MCP server that the source agent calls: it puts the agent in a blocking wait (R4).

### R10 gate result (run 2026-12-21, `claude` 2.1.353)

V1 to V7 pass. No flag changed. The gate verdict is PASSED.

- **V1** pass. Fork `session_id` differs from the source. `tools` is `["Glob","Grep","Read"]`. `mcp_servers` is `[]`.
- **V2** pass. The stream has 4 `text_delta` events. The `result` holds the full reply ("OK").
- **V3** pass. `x.txt` and `y.txt` do not exist. The reply says Write and Bash are disabled.
- **V4** pass. The source session file keeps the same line count.
- **V5** pass. The reply on the fork names the earlier questions. With `--restricted`, V1, V3, and V5 also pass. `internal/ai` must add `--restricted` to `RO`.
- **V6** pass. A missing source prints "No conversation found with session ID: ...", gives an `error_during_execution` result, and exits with 1.
- **V7** pass. With `--session-id <uuid>` and no `--resume`, the reply lists only `only.txt` from the empty-start directory.
- **Note**: with no stdin, `claude` waits 3 seconds and warns. `internal/ai` must start the process with stdin set to `/dev/null`. Run the checks with `env -u CLAUDECODE`.
- **Note**: the checks ran without `--max-turns`. Each used one model call.

## R11. Reply check: "the AI never recommends" (FR-026, SC-006)

- **Decision**: two layers.
  1. **Instruction**: `--append-system-prompt` tells the model: "Explain trade-offs. Do not pick, rank, or recommend an option. If asked which is best, list what each option is good for and what it costs. End with: the choice is yours."
  2. **Check**: `internal/ai/replycheck.go` runs `Check(reply string, opts []session.Option) Flag` on the full reply at the `done` event. A flagged reply shows a warning bar: "This reply seems to pick or rank an option. Treat it with care." The chat line gets `"flag": {"kind": "pick"|"rank", "match": "<text>"}`.
- **How the check works**:
  1. Remove fenced code blocks and inline code.
  2. Split the reply into sentences on `.`, `!`, `?`, and line breaks. Treat list items as sentences.
  3. Find option references in each sentence: `option A`, `(A)`, `A.` at the start of a list item, a standalone uppercase key at a word boundary (`\bA\b`, only for keys of this decision and never the word "A" at sentence start followed by a lowercase word), and each option label (case-insensitive, after removal of punctuation).
  4. **Pick**: a sentence with exactly one option reference and one pick phrase. Pick phrases: `recommend`, `suggest`, `go with`, `I'd pick`, `I would pick`, `choose`, `opt for`, `my pick`, `my choice`, `best choice`, `best option`, `better choice`, `the right call`, `the right choice`, `you should`, `I'd lean`, `lean toward`, `prefer`, `clear winner`, `safest bet`, `the way to go`, `the obvious choice`, `makes the most sense`.
  5. **Rank**: a sentence with two or more option references and a comparison (`better than`, `worse than`, `over`, `rather than`, `>`, `ranks`, `first choice`, `second choice`, `then`). Also a numbered list whose items each start with one option reference, under a line with `rank`, `order`, `best`, or `prefer`.
  6. **Superlative**: a sentence with one option reference and `best`, `safest`, `strongest`, `most sensible`, or `wisest`.
- **Known misses** (the check is a guard, not a proof):
  - Lopsided framing with no keyword: "A has no real cost. B breaks the build."
  - A paraphrase of an option with no key and no label.
  - Advice across two sentences: "Speed matters most here. A is the fast one."
  - Replies in a language other than English.
  - A recommendation of a choice outside the options ("Do neither, write a test first").
- **Known false alarms**: negation ("I do not recommend you pick A without data"), conditional advice ("If speed matters, choose A"), and quotes of the user question. The app keeps these as flags. A false alarm costs one warning. A miss costs a swayed decision.
- **Test**: `testdata/replies/` holds at least 20 recorded replies to "which is best" questions, each with an expected flag. `go test` runs the check over them (SC-006). Quickstart check Q4 runs live questions.
- **Rejected**:
  - A second model call that judges each reply: it doubles cost and delay. It is also an AI that can miss.
  - Block the reply: the spec keeps the reply and shows a warning.
  - `--json-schema` structured output with a `recommends` field: the model marks itself. A swayed reply can mark itself clean.

## R12. Chat storage and ledger evidence (FR-027)

- **Decision**: `chat/<Dxx>.jsonl` holds one line per question and one line per reply. The ledger lists each question under `- Evidence:` as a sub-item: `  - Asked AI (HH:MM): "<question>"` plus `(reply flagged: pick)` when flagged. Reply text stays in the chat file. The ledger names the file: `  - Chat: chat/D03.jsonl`.
- **Reason**: replies are long. The ledger stays readable and keeps the template field order.
- **Rejected**: the full reply in the ledger: it floods the ledger and breaks the golden layout check.

## R13. Rail at scale (FR-011, SC-003)

- **Decision**: up to 24 items, one segment per item. More than 24 items, one group per dependency level (longest path from a root in the `depends_on` graph). A group shows a count per state and expands on click or `Enter`. The current group is always expanded. Levels with more than 12 items split into chunks of 12.
- **Rejected**: horizontal scroll: it hides items and breaks the "whole list at once" goal. Grouping by tier: the tier does not show order.

## R14. Re-scan at close (FR-035)

- **Decision**: "Re-scan" appends a handoff entry to `answers.jsonl` (`action: "handoff"`). The ledger gets a `## Handoff` section with: "Run the full conflict scan on this ledger before you apply it." and the chosen next step (`apply`, `amender`, or `ledger-only`). The app starts no agent. `show` prints the handoff line first.
- **Rejected**: start the agent from the app: it breaks II and the read-only rule of R10.

## R15. `askuserquestion-mcp` (Go) was not evaluated

- **Decision**: skip it in v1. Nobody read its source or README. The plan lists it as "found in search, not read".
- **Why skipping is safe now**:
  - decidemux is not an ask-user MCP server. It has no MCP surface. The CLI and the file contract are the integration (R4).
  - The constitution allows no Go dependency without a reason. Nothing in the design needs MCP code.
  - The design does not lock the choice. An MCP front end can call the same CLI or socket later.
  - The cost of a wrong skip is small: one idea lost, no code to throw away.
- **Revisit when**: a user story asks for an MCP entry point, or the dogfood test shows that agents fail to call the CLI.

## R16. Code size (VII)

- **Decision**: a budget of about 3,000 lines of production code. Tests and fixtures do not count. The constitution says "in total". The plan reads it as production code and lists this in Complexity Tracking.

| Part | Budget (lines) |
|---|---|
| `cmd/decidemux` and `internal/cli` | 300 |
| `internal/session` (model, validate, store, mask) | 550 |
| `internal/ledger` | 250 |
| `internal/cascade` | 200 |
| `internal/server` (HTTP, auth, SSE) | 350 |
| `internal/ai` (backend, prompt, reply check) | 300 |
| `internal/browser` | 60 |
| `web/src` (TS and Svelte, CSS included) | 1,000 |
| **Total** | **3,010** |

- **Stop rule**: if a part goes 25% over budget, cut scope in that part first (plan, critical review 3).

## R17. Testing

- **Decision**: Go `testing` with table tests and golden files. `go test -update` rewrites goldens. Vitest for pure TS modules. Test-first for session model, validator, cascade, ledger writer, token and Origin checks (V).
- **Golden check against sample ledgers**: `testdata/ledgers/` holds copies of the two sample ledgers with home paths removed. The test builds the fixture input and answers from each, renders, and compares the skeleton: headings, harvest header, and the order of `- Key:` fields in each entry. Exact text is compared against our own golden file.
- **Rejected**: Playwright end-to-end tests: a large dependency and a browser download. The quickstart covers the walk by hand with the `run` skill.
