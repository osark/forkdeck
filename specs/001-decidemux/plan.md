# Implementation Plan: decidemux

**Branch**: `master` (feature `001-decidemux`, no branch hook) | **Date**: 2026-12-21 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-decidemux/spec.md`

## Summary

decidemux is one static Go binary with an embedded Svelte web app. A skill runs `decidemux open --input <file>`. The command checks the JSON input, creates a session directory, starts the local server if needed, opens an app window, and prints the session ID at once.

The user walks the decisions on a rail of status chips and one card at a time. Each answer goes to an append-only `answers.jsonl`. Then the app renders `ledger.md` in the layout of the `decision-walkthrough` ledger template. A pure Go cascade function replays the log to derive the rail states.

Ask AI runs `claude -p` on a forked copy of the source session with the read tools only. A reply check flags replies that pick or rank an option. The skill reads the result with `decidemux show <id> --json`.

Design sources: the approved plan (kept outside this repository), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md).

## Technical Context

**Language/Version**: Go 1.22 or newer (`go.mod`: `go 1.22`). TypeScript 5 with Svelte 5 for the web app. Node LTS 24 pinned in `.nvmrc`, build only.

**Primary Dependencies**: Go standard library only (`net/http`, `embed`, `encoding/json`, `crypto/rand`, `crypto/subtle`, `os/exec`). Web: `svelte`. Dev: `vite`, `@sveltejs/vite-plugin-svelte`, `typescript`, `svelte-check`, `vitest`, `ajv`. Reasons in research.md R2, dependency table.

**Storage**: files only, under `$XDG_DATA_HOME/decidemux/sessions/<id>/`. No database (IV). Layout in data-model.md.

**Testing**: `go test` with table tests and golden files. Vitest for pure TS modules (`rail.ts`, `status.ts`, `cascadeView.ts`, `keys.ts`, `chat.ts`, `glossary.ts`, `options.ts`). `ajv` parity test for the schema. Manual walk with the `run` skill (quickstart.md).

**Target Platform**: Linux desktop (the user machine), amd64. `CGO_ENABLED=0`. macOS can work later. It is not a v1 target.

**Project Type**: CLI plus local web app in one binary.

**Performance Goals**: `open` returns in under 1 second. `show` in under 2 seconds (SC-009). A pick round trip (append, render, reply) in under 100 ms for 60 items. The rail renders 60 items with no visible delay.

**Constraints**: loopback only, token and Origin and Host checks (III). No network call by the app (III). Ledger has no secrets and no home paths (III). About 3,000 lines of production code (VII, research.md R16).

**Scale/Scope**: one user, a few sessions a month, up to 60 items per session.

## Constitution Check

*GATE: checked before Phase 0 and again after Phase 1.*

| Principle | How the design meets it | Pre | Post |
|---|---|---|---|
| I. The ledger is the record | `ledger.md` uses the template layout (data-model.md, Ledger mapping). It renders from `session.json`, `answers.jsonl`, and `chat/`. Old log entries never change: the renderer is a pure function of an append-only log, and a prefix test proves it (R8). Undo adds a superseding entry. | Pass | Pass |
| II. The app shows, the agent thinks | The app applies only `depends_on` and `implies` (R9). The full conflict scan stays with the agent. The ledger says so in `Conflict scan:`. Re-scan writes a handoff note only (R14). The AI is told not to recommend, and a reply check flags replies that do (R11). | Pass | Pass |
| III. Local only | `127.0.0.1:0`, per-session token, Host and Origin checks, CSP (R7, contracts/http-api.md). The app makes no network call. Masking of home paths and secret patterns (R8). Constitution 1.0.1 lets the CLI start the server and the browser window (Complexity Tracking, row 1). | Pass | Pass |
| IV. One binary | `go:embed` of the Vite build into `internal/webdist`. `CGO_ENABLED=0`. `.nvmrc` pins Node. No database. | Pass | Pass |
| V. Test-first for the core | Tests first for `internal/session` (validate, store), `internal/cascade`, `internal/ledger` (golden against the two sample ledgers), `internal/server/auth`. Vitest for `rail.ts` and `cascadeView.ts`. | Pass | Pass |
| VI. Keyboard first, never color alone | Key map in contracts/ui.md. Each rail state has a shape and a label (data-model.md). Reduced motion and WCAG AA checks in quickstart.md A. | Pass | Pass |
| VII. Small on purpose | Go uses the standard library only. Eight web packages, each with a reason (R2). Line budget per part (R16). Constitution 1.0.1 counts production code only. | Pass | Pass |
| Constraint: CLI shape | `open`, `show`, `list`, `focus`, `skill`. `open` returns at once (contracts/cli.md). | Pass | Pass |
| Constraint: Simple English | UI strings in one file, `web/src/lib/text.ts`. | Pass | Pass |

Gate result: pass. Constitution 1.0.1 closed the two notes. Complexity Tracking keeps them as history.

## Project Structure

### Documentation (this feature)

```text
specs/001-decidemux/
├── plan.md              # This file
├── research.md          # Phase 0: decisions and rejected options
├── data-model.md        # Phase 1: entities, files, rail states, cascade rules
├── quickstart.md        # Phase 1: build, run, and check scenarios
├── contracts/
│   ├── session.schema.json   # input schema (JSON Schema 2020-12)
│   ├── cli.md                # CLI commands, output, exit codes
│   ├── socket.md             # Unix socket protocol
│   ├── http-api.md           # HTTP and event-stream API, access rules
│   ├── ai-backend.md         # Go interface and claude command lines
│   └── ui.md                 # key map, dialogs, rail, motion
└── tasks.md             # Phase 2 (/speckit-tasks, not created here)
```

### Source Code (repository root)

```text
cmd/decidemux/
└── main.go                  # flag parsing, dispatch to internal/cli
internal/
├── cli/                     # open, show, list, focus, skill, serve; skill.md embedded
├── session/                 # model.go, validate.go, store.go (dirs, jsonl, fsync), mask.go
├── cascade/                 # derive.go: pure Derive(session, answers) -> []ItemState
├── ledger/                  # render.go: pure Render(session, answers, chats) -> []byte
├── server/                  # http.go (routes), auth.go, events.go (SSE hub), sock.go
├── ai/                      # backend.go (interface), claude.go, prompt.go, replycheck.go
├── browser/                 # find.go: Chromium search, --app or xdg-open
└── webdist/                 # embed.go: //go:embed all:dist (dist/ is built, git-ignored)
web/
├── package.json, vite.config.ts, tsconfig.json, svelte.config.js
├── src/
│   ├── main.ts, App.svelte
│   ├── components/          # AppBar, Rail (chips, group picker), Card, OptionCards,
│   │                        # OptionsTable, Glossary, AskPanel, ConfirmOneWay, DeferForm,
│   │                        # CloseScreen, ClosedBanner, StateCard, Help, Modal, Toast,
│   │                        # Shape, icons/
│   ├── styles/tokens.css    # Material 3 color, type, shape, and motion tokens
│   └── lib/                 # api.ts (fetch, SSE reader), store.ts, rail.ts, status.ts,
│                            # cascadeView.ts, keys.ts, options.ts, chat.ts, glossary.ts,
│                            # model.ts, text.ts
└── tests/                   # one *.test.ts file for each pure module, plus schema and contrast
schema/
└── session.schema.json      # copy of contracts/session.schema.json; a test checks equality
testdata/
├── phase1.json              # 10 items, from a sample ledger
├── agents.json              # 6 items, from a sample ledger
├── cascade.json             # depends_on, implies, one-way
├── thirty.json              # 30 items in 4 levels
├── invalid/                 # one file per validation rule
├── ledgers/                 # the two sample ledgers, home paths removed
└── replies/                 # 20 or more recorded AI replies with expected flags
.nvmrc                       # 24
Makefile                     # web, build, test, vet, clean
```

**Structure Decision**: one Go module with `internal/` packages and one `web/` Vite project. The Vite `outDir` is `../internal/webdist/dist`. `go:embed` cannot reach a parent directory, so the build output lands inside the Go package. `make test` builds the web app first, because `go vet ./...` compiles `internal/webdist`.

### Makefile targets

| Target | Commands |
|---|---|
| `web` | `cd web && npm ci && npm run build` |
| `build` | `web`, then `CGO_ENABLED=0 go build -trimpath -o bin/decidemux ./cmd/decidemux` |
| `test` | `web`, then `go vet ./...`, `go test ./...`, `cd web && npm test` |
| `clean` | `rm -rf bin internal/webdist/dist web/node_modules` |

## Implementation order (input for `/speckit-tasks`)

Each phase ends with `go vet`, `go test`, and the web tests green (constitution, Development Workflow).

1. **Setup**: `go.mod`, `.nvmrc`, `Makefile`, `web/` skeleton, `internal/webdist`, `.gitignore`.
2. **Core model (test-first)**: `session` model and validator with `testdata/invalid/`. `schema/` copy and the `ajv` parity test. `store` with fsync, partial-line recovery, and masking.
3. **Cascade (test-first)**: `Derive` with the 10 rules of data-model.md. Undo replay tests. `changes[]` diff.
4. **Ledger (test-first)**: `Render`, golden files, skeleton test against the sample ledgers, prefix test.
5. **Server and auth (test-first)**: auth tests from contracts/http-api.md, then routes, SSE hub, socket.
6. **CLI and window**: `open`, `show`, `list`, `focus`, `serve`, `skill`. Browser search.
7. **Web P1**: rail, card, options table, keys, defer form, one-way dialog, close screen. Vitest for `rail.ts`, `keys.ts`, `cascadeView.ts`.
8. **Ask AI**: run quickstart V1 to V7 first. Then `ai` package, reply check with `testdata/replies/`, glossary popover, Ask panel.
9. **Skill and dogfood**: `decidemux skill` text, `~/.claude/skills/decidemux/SKILL.md` as a thin wrapper. The skill file is outside this repo. It needs the approval of the user. Walk quickstart S1 to A.

## Risks the user must know

1. **The reply check misses quiet advice.** Lopsided framing with no keyword passes the check (R11, known misses). The instruction is the first guard. The check is the second. Neither is a proof.
2. **The forked session reads the source project.** The fork has the full context of the agent and the read tools. It can quote any file in the project of the source session. This is by design (FR-029), but the reply can show content that the card does not.
3. **`claude` flags can change.** The invocation uses flags of Claude Code 2.1.353. Quickstart V1 to V7 must pass before phase 8. A failed check blocks Ask AI only, not the core flow.
4. **Cost per question.** A resumed fork sends the full source context each time. A long source session makes each question cost more than a fresh one.
5. **Ledger reasons for rejected options.** The template expects a reason per rejected option. The app writes the option summary (R8). The text is less precise than a reason from the skill.

## Complexity Tracking

| Item | Why needed | Simpler option rejected because |
|---|---|---|
| III says "The only child process it starts is the configured AI backend." The CLI also starts `decidemux serve` and the browser. | `open` must return at once and open a window (FR-001, FR-006a). The server process starts only the AI backend. | No window and no detached server breaks FR-001 and FR-006a. Proposed PATCH amendment 1.0.1: "The server process starts only the configured AI backend. The CLI can start the server and the browser." The user must approve it. |
| VII says "about 3,000 lines in total." The plan counts production code only (3,010 lines, R16). Tests add about 1,500 lines. | Constitution V asks for test-first core and golden tests. Tests in the budget would cut them. | Fewer tests break V. Proposed clarification in the same PATCH: "The target is about 3,000 lines of production code." |
| A `token` file per session outside the ledger. | `focus` and `open --resume` must rebuild the URL after a server restart. | A new token per server start breaks open windows on restart. The file holds no decision state, so I holds. |
