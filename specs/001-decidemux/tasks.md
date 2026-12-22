---

description: "Task list for decidemux"
---

# Tasks: decidemux

**Input**: Design documents in `./specs/001-decidemux/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Tests are required for the core (constitution V). Each core phase lists its tests before its code. The tests must fail before the code exists.

**Organization**: Setup, a Claude check gate, and the shared core come first. Then one block of phases per user story, in order P1 to P4. Walks and polish come last.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: The task can run in parallel. It uses different files and has no open dependency.
- **[Story]**: US1 to US4. Setup, gate, core, and polish tasks have no story label.
- Each phase has at most 8 tasks and fits one agent run of under 120K tokens.
- Every phase ends with `make test` green (`go vet`, `go test`, web tests), unless the phase has no code.
- All paths are relative to `./`. Run shell commands from that directory.

## Notes that apply to all phases

- **Skill install needs user approval.** Task T077 writes the skill text to `skill/SKILL.md` inside the repo. No task writes to `~/.claude/skills/`. The user must approve and run the copy to `~/.claude/skills/decidemux/SKILL.md`.
- **No home paths in the repo.** Fixtures and ledgers must hold no absolute home paths (constitution III).
- **Line budget.** Production code targets about 3,000 lines (constitution VII, research.md R16). Tests and fixtures do not count. T079 checks it.
- **UI text.** All user-facing strings live in `web/src/lib/text.ts` and follow Simple English (FR-041).

---

## Phase 1: Setup

**Purpose**: Project skeleton. After this phase `make build` runs with a stub program.

- [x] T001 Create `go.mod` (`module decidemux`, `go 1.22`), `.nvmrc` (`24`), and `.gitignore` (`bin/`, `internal/webdist/dist/*` except `.gitkeep`, `web/node_modules/`)
- [x] T002 Create `Makefile` with targets `web`, `build`, `test`, `clean` as in plan.md (Makefile targets table). `test` must build the web app first.
- [x] T003 [P] Create the web skeleton in `web/`: `package.json` (svelte, vite, `@sveltejs/vite-plugin-svelte`, typescript, svelte-check, vitest, ajv), `vite.config.ts` (`outDir` `../internal/webdist/dist`), `tsconfig.json`, `svelte.config.js`, `src/main.ts`, `src/App.svelte` (empty shell)
- [x] T004 [P] Create `internal/webdist/embed.go` (`//go:embed all:dist`) and `internal/webdist/dist/.gitkeep`
- [x] T005 Create stub `cmd/decidemux/main.go` that prints usage. Create the empty `testdata/` folders from plan.md. Run `nvm use` and `make build`. It must produce `bin/decidemux` with `CGO_ENABLED=0`.

**Checkpoint**: `make build` passes. `ldd bin/decidemux` prints `not a dynamic executable`.

---

## Phase 2: Claude check gate (V1 to V7)

**Purpose**: Prove the `claude` flags work before any AI code. This phase needs only `claude` and a scratch folder. It can run any time after Phase 1 and in parallel with Phases 3 to 10. **Phases 11 and 12 (Ask AI) must not start until T012 passes.**

**Instructions**: Follow `specs/001-decidemux/quickstart.md`, section V. Run each check in a temp folder outside the repo. If `claude` refuses to start, run with `env -u CLAUDECODE`. Each check costs one short model call. Run a check again only once.

- [x] T006 [US2] Set up the V shell variables (`W`, `SRC`, `T`, `BEFORE`, `RO`, `OUT`) and run V1 (fork and tool set). Pass: new `session_id`, tools are only `Read`, `Grep`, `Glob`, `mcp_servers` empty.
- [x] T007 [US2] Run V2 (text deltas): `text_delta` count above 0 and a full `result` reply
- [x] T008 [US2] Run V3 (no file write, no shell command) and V4 (source session file has the same line count)
- [x] T009 [US2] Run V5 (follow-up on the fork). Repeat V1, V3, V5 with `--restricted`. If all pass, note that `internal/ai` must add `--restricted`.
- [x] T010 [P] [US2] Run V6 (missing source session gives a non-zero exit or an error `result`)
- [x] T011 [P] [US2] Run V7 (card-only mode with `--session-id` and no `--resume`)
- [x] T012 [US2] Write the results of V1 to V7 in `specs/001-decidemux/research.md`, section R10. Give the `claude` version and any changed flag. Write "V1 to V7 pass" and the date. If a check fails, stop and report it to the user. Only the Ask AI phases wait. Result: PASSED, no flag changed (2026-12-21, claude 2.1.353).

**Checkpoint**: R10 holds the results. T012 is checked.

---

## Phase 3: Core model, test-first (`internal/session`)

**Purpose**: The input model, the validator, the schema, and the file store.

**Rule**: T013 to T015 must be written first and must fail.

- [x] T013 [P] Write `internal/session/validate_test.go` and the invalid inputs in `testdata/invalid/` (one file per rule in data-model.md "Validation rules beyond the field rules": duplicate ID, unknown ID, cycle, bad option key, row mismatch, missing `against`, missing `irreversible`, missing `preset_answer`, glossary term not in text). Each error must have the form `<id>.<field path>: <problem>` and the test must expect all errors, not the first.
- [x] T014 [P] Write `internal/session/store_test.go`: session ID format, dir mode `0700` and file mode `0600`, append with fsync, partial last line dropped on load, `seq` has no gap, write failure returns an error and leaves the log unchanged (FR-016, SC-005)
- [x] T015 [P] Write `internal/session/mask_test.go`: absolute home paths and secret patterns are masked or removed, and a warning list returns (FR-021, R8)
- [x] T016 Write `internal/session/model.go` and `internal/session/validate.go` from data-model.md. T013 must pass.
- [x] T017 Write `internal/session/mask.go` and `internal/session/store.go` (dirs, `token`, `answers.jsonl`, `chat/<Dxx>.jsonl`, partial-line recovery, ID retry on clash). T014 and T015 must pass.
- [x] T018 [P] Copy `specs/001-decidemux/contracts/session.schema.json` to `schema/session.schema.json`. Write a Go test that checks both files are equal. Write `web/tests/schema.test.ts` with `ajv`: every file in `testdata/` that is valid passes and every file in `testdata/invalid/` fails (R3).

**Checkpoint**: `go test ./internal/session/` and `npm test` in `web/` pass.

---

## Phase 4: Core fixtures and cascade, test-first (`internal/cascade`)

**Purpose**: Clean fixtures from the two sample ledgers, and the pure `Derive` function.

- [x] T019 Copy the two sample ledgers into `testdata/ledgers/` and remove home paths. Use invented content only.
- [x] T020 [P] Build `testdata/phase1.json` (10 items) and `testdata/agents.json` (6 items) from the cleaned ledgers. Each must pass `validate` and use paths with no home prefix. Add the expected answers for each in `testdata/phase1.answers.jsonl` and `testdata/agents.answers.jsonl`, taken from the ledger log.
- [x] T021 [P] Build `testdata/cascade.json` (one `depends_on` with `on`, one `implies`, one one-way option, one conflict case) and `testdata/thirty.json` (30 items, 4 levels)
- [x] T022 Write `internal/cascade/derive_test.go` (table tests): the 10 rules of data-model.md, every row of the state table, `stale` and `conflict`, undo replay (US3-3), no answer removed by the cascade, `level`, `upstream[]`, `downstream[]`, and `changes[]` diff (FR-032). Tests must fail.
- [x] T023 Write `internal/cascade/derive.go`: pure `Derive(session, answers) []ItemState`, with no I/O and no clock. T022 must pass.
- [x] T024 Write `internal/cascade/changes.go`: `Changes(before, after []ItemState) []Change` and the counter (`done`, `left`, FR-009). Tests for both are in `derive_test.go`.

**Checkpoint**: `go test ./internal/cascade/` passes. `grep -rn '/home/' testdata/ internal/ cmd/` prints nothing.

---

## Phase 5: Core ledger, test-first (`internal/ledger`)

**Purpose**: Render `ledger.md` as a pure function of the log (constitution I, SC-004).

- [x] T025 Write `internal/ledger/golden_test.go`. For each of the two fixtures, build the session and answers, render, and compare the **skeleton** (headings, field labels, table columns, order) with the sample ledger in `testdata/ledgers/`. Add a `-update` flag for golden files. The test must fail.
- [x] T026 [P] Write `internal/ledger/prefix_test.go`: for every prefix of an answer log, the rendered blocks of the shorter log are a byte prefix of the longer render (append-only proof, R8). Add tests for `Supersedes`, undo blocks, defer owner and blocks, `implied ... accepted at close`, the `Conflict scan:` line, the `## Handoff` section, chat evidence lines (R12), and masking.
- [x] T027 Write `internal/ledger/render.go`: pure `Render(session, answers, chats) []byte` from the ledger mapping table in data-model.md. T025 and T026 must pass.
- [x] T028 Run `go test ./internal/ledger/ -update`, read each golden file, and compare it with its sample ledger. Fix any layout difference in `render.go`. Do not edit the sample ledger copies.

**Checkpoint**: `go test ./internal/ledger/ -run TestGolden -v` passes (quickstart S2, SC-004).

---

## Phase 6: US1 server and auth (P1)

**Goal**: A loopback server that refuses bad requests and serves state, answers, and events.

**Independent test**: The auth test cases of `contracts/http-api.md` pass with `httptest`.

- [x] T029 [P] [US1] Write `internal/server/auth_test.go` from "Test cases (SC-007)" in `contracts/http-api.md`: no token, wrong token, foreign Origin, foreign Host, constant-time compare, correct token returns 200 (FR-006, SC-007). Tests must fail.
- [x] T030 [P] [US1] Write `internal/server/http_test.go`: `GET state` (items, counter, `changes`), `POST answers` (pick, defer with owner, undo, one-way needs `confirmed`), `POST implied/accept-all`, `POST close` with the handoff entry, ledger written before the reply, and a write failure that returns an error and keeps the state unchanged
- [x] T031 [US1] Write `internal/server/auth.go`: token, Origin, Host checks, CSP and security headers. T029 must pass.
- [x] T032 [US1] Write `internal/server/http.go`: routes `state`, `answers`, `implied/accept-all`, `close`, static files from `webdist`. Each write appends to `answers.jsonl`, then renders `ledger.md`, then replies (FR-016). T030 must pass.
- [x] T033 [US1] Write `internal/server/events.go`: the SSE hub and `GET /api/s/{id}/events` (state changes push to the open page)
- [x] T034 [US1] Write `internal/server/sock.go`: Unix socket in the data dir, mode `0600`, commands `ping`, `register`, `focus` from `contracts/socket.md`. Add a test in `internal/server/sock_test.go`.
- [x] T035 [US1] Write the `serve` entry in `internal/server/serve.go`: listen on `127.0.0.1:0`, load sessions on demand, exit when idle. Add a test that the listener address is loopback.

**Checkpoint**: `go test ./internal/server/` passes.

---

## Phase 7: US1 CLI `open` and window (P1)

**Goal**: `decidemux open --input <file>` validates, creates a session, starts the server, opens the window, and returns at once.

**Independent test**: Run `open` on `testdata/phase1.json`. It prints an ID in under 1 second (FR-001, SC-001).

- [x] T036 [P] [US1] Write `internal/cli/open_test.go`: valid input prints the ID and `--json` output; a second `open` never overwrites the first session and an ID clash retries; invalid input exits with the code in `contracts/cli.md`, names every error, and creates no session directory (FR-002); `--resume <id>` reloads
- [x] T037 [P] [US1] Write `internal/browser/find_test.go` and `internal/browser/find.go`: search `PATH` for Chromium-family browsers, build the `--app` command, fall back to `xdg-open`, and honor `--window app|tab|none` (FR-006a, R5)
- [x] T038 [US1] Write `internal/cli/open.go`: validate, create the session, register with the socket (start `decidemux serve` detached if the socket does not answer), open the window, print the ID. T036 must pass.
- [x] T039 [US1] Write `cmd/decidemux/main.go`: flag parsing and dispatch to `internal/cli` for `open` and `serve`. Replace the stub of T005.
- [x] T040 [US1] Run `make build` and `bin/decidemux open --input testdata/phase1.json --window none --json`. Check the ID, the 700 and 600 modes, and a loopback-only listener with `ss -ltnp`. Record the result in your report.

**Checkpoint**: `open` works with no window. Exit codes match `contracts/cli.md`.

---

## Phase 8: US1 web logic (P1)

**Purpose**: The pure TypeScript modules, test-first, and the text file.

- [x] T041 [P] [US1] Write `web/tests/rail.test.ts`: one segment per item up to 24 items, groups by `level` above 24, chunks of 12, counter text, shape and label per state (FR-007 to FR-011, data-model.md "Rail grouping")
- [x] T042 [P] [US1] Write `web/tests/keys.test.ts` from the key map in `contracts/ui.md`: pick keys `1` to `9`, `d`, `u`, `←`, `→`, `?`, `c`, `Esc`, and that no key has two actions (FR-022)
- [x] T043 [US1] Write `web/src/lib/rail.ts`. T041 must pass.
- [x] T044 [US1] Write `web/src/lib/keys.ts`. T042 must pass.
- [x] T045 [P] [US1] Write `web/src/lib/api.ts` (fetch with token, SSE reader) and `web/src/lib/text.ts` (all UI strings, Simple English)

**Checkpoint**: `npm test` in `web/` passes.

---

## Phase 9: US1 web components (P1)

**Purpose**: The window the user sees. Phase 9b restyles these components to Material Design 3 and keeps their logic. No browser walk in this phase. Checks are `svelte-check` and `npm run build`.

- [x] T046 [US1] Write `web/src/components/Rail.svelte`: shape and text label per state, counter, jump on click and key, hover highlight of `upstream[]` and `downstream[]`, group view above 24 items, `current` ring
- [x] T047 [P] [US1] Write `web/src/components/Card.svelte` and `OptionsTable.svelte`: source with file and line, statement, why, evidence, one table with the same rows for every option, full text with no cut, reversibility label, and the strongest argument against a recommended option (FR-012 to FR-014)
- [x] T048 [P] [US1] Write `web/src/components/DeferForm.svelte` (owner required, blocks default) and `Toast.svelte`
- [x] T049 [P] [US1] Write `web/src/components/Help.svelte` (key list) and the key handler wiring in `web/src/App.svelte`
- [x] T050 [US1] Write `web/src/components/CloseScreen.svelte`: recap table with answer and status, deferred items with owner and blocks, next-step choices (apply, amender, ledger only), and the Re-scan action that writes a handoff entry only (FR-035)
- [x] T051 [US1] Write the theme CSS in `web/src/app.css`: dark and light, 70-character reading width, large type, WCAG AA contrast, `prefers-reduced-motion` (FR-039, FR-040)
- [x] T052 [US1] Wire `App.svelte` to `api.ts`: load state, show the current card, send picks, defer, and undo, show errors when a write fails, and stop on error (edge case: ledger write fails)
- [x] T053 [US1] Run `npm run check` and `make build`. Fix every error.

**Checkpoint**: `make test` passes and `bin/decidemux` embeds the app.

---

## Phase 10: US1 checkpoint walk

**Purpose**: Browser walk of the P1 story. Use the `run` skill. Do nothing else in this phase.

- [x] T054 [US1] Walk quickstart S1 (steps 1 to 8) with `testdata/phase1.json`. Report each step as pass or fail with the step number.
- [x] T055 [US1] Run quickstart S2 and S5 (ledger layout and security checks). Report each curl status code.
- [x] T056 [US1] Walk quickstart A steps 1 to 5 (keyboard only, color-blind emulation, reduced motion, Lighthouse, 30 items). Report any failure. Steps 1, 2, 3, 5 passed. Lighthouse 13.9.1 (npx, scratch dir, not in the project) on phase1.json, 2026-12-21: desktop and mobile accessibility 100, best-practices 100. Findings fixed on the way: label-content-name mismatch on 4 buttons (WCAG 2.5.3), favicon 404.

**Checkpoint**: US1 works alone. This is the MVP. Fix failures in the owning phase before you go on.

---

## Phase 9b: US1 Material 3 redesign (P1)

**Purpose**: Restyle the MVP to Material Design 3, as set in `contracts/ui.md`. Hand-built tokens and Svelte components. No npm package, no font or icon download. Every sub-phase keeps `npm run check`, `npm test`, `make build`, `go vet`, and `go test` green. All existing logic tests must keep passing.

### Sub-phase 9b-1: Foundation

- [x] T088 [US1] Write `web/tests/contrast.test.ts` first: compute the WCAG ratio for every text-on-surface pair in the light and dark tokens. Fail under 4.5, or under 3 for large text and icons. It must fail before T089.
- [x] T089 [US1] Write the tokens file `web/src/styles/tokens.css`: MD3 color roles for light and dark from one indigo seed, shape scale, elevation 0 to 3, state layers, type scale, motion. T088 must pass.
- [x] T090 [P] [US1] Write the inline SVG icon set in `web/src/components/icons/` (status, quote, close, help, theme, legend, copy, more). No icon download.
- [x] T091 [US1] Write `web/src/components/AppBar.svelte`: 64 px bar, mark and session title, `4 of 11` counter with a thin segmented progress bar, icon buttons for legend popover, help, theme, and Finish
- [x] T092 [US1] Restyle `web/src/components/Rail.svelte` as a scrolling stepper of 40 px chips (status icon and ID, current chip expanded with title). Group into collapsible sections with count badges above 24 items.
- [x] T093 [P] [US1] Restyle `web/src/components/Toast.svelte` as an MD3 snackbar: bottom center, inverse-surface, message, Undo text button, close
- [x] T094 [US1] Run `npm run check`, `npm test`, `make build`, `go vet`, and `go test`. Take screenshots of the app bar, rail, and snackbar at 1280x900 light and dark. Fix every error.

**Checkpoint 9b-1**: Tokens, app bar, rail, and snackbar match `contracts/ui.md`. Contrast test passes.

### Sub-phase 9b-2: Screens

- [x] T095 [US1] Restyle the decision header and statement in `web/src/components/Card.svelte`: overline, headline, one status chip, tonal quote card, expandable "Why this exists"
- [x] T096 [P] [US1] Add source assist chips (monospace) and evidence text with `measured` or `estimated` tag chips
- [x] T097 [US1] Write option cards in `web/src/components/OptionCards.svelte` (key cap, reversibility chip, Recommended badge, 3 blast-radius rows and a "More" toggle) and the Cards or Table segmented switch with a sticky first column in `OptionsTable.svelte`
- [x] T098 [P] [US1] Write the sticky bottom action bar (Previous, Defer, Next open item, each with a key cap) at elevation 2
- [x] T099 [P] [US1] Restyle `DeferForm.svelte`, `Help.svelte`, and the one-way confirm as MD3 dialogs (28 px radius, scrim, icon, headline, text buttons). Keep the confirm rule.
- [x] T100 [US1] Restyle `web/src/components/CloseScreen.svelte`: three stat cards, grouped lists with status icons and chosen-option chips, deferred cards, MD3 radio list for next step, one filled button, ledger path chip with copy button
- [x] T101 [US1] Add the compact layout under 840 px, 48 px touch targets, visible focus rings, and designed empty, loading, and error states. Reserve the 360 px Ask AI column at 1200 px and wider, rendered only when the server state says AI is available.
- [x] T102 [US1] Run `npm run check`, `npm test`, `make build`, `go vet`, and `go test`. Fix every error.
- [x] T103 [US1] Walk the final screenshots with the `run` skill: 1280x900 light and dark, 390x844, and the thirty-item fixture. Report each screen as pass or fail.

**Checkpoint 9b-2**: All screens match `contracts/ui.md`. US1 logic tests still pass.

---

## Phase 11: US2 Ask AI backend (P2)

**Gate**: T012 must be checked. If it is not, do not start.

**Goal**: One backend interface, a fork of the source session with read tools only, a reply check, and card-only mode.

**Independent test**: `go test ./internal/ai/` passes with the fake backend and the recorded replies.

- [x] T057 [P] [US2] Build `testdata/replies/`: 20 or more recorded AI replies with expected flags (`pick`, `rank`, none), Keep the known misses of R11 (quiet advice) in a separate file `testdata/replies/known-misses/`. They are not part of the SC-006 count, because the plan admits the check cannot catch them (plan, Risk 1). Add `internal/ai/replycheck_test.go`. Tests must fail.
- [x] T058 [P] [US2] Write `internal/ai/prompt_test.go`: the system prompt forbids recommending, the quick-question templates match `contracts/ai-backend.md`, and the card-only file `ai/card-<Dxx>.md` holds the card text with no home path
- [x] T059 [US2] Write `internal/ai/backend.go` (the `Backend` interface and a fake for tests), `internal/ai/prompt.go`, and `internal/ai/replycheck.go`. T057 and T058 must pass.
- [x] T060 [US2] Write `internal/ai/claude.go` and `internal/ai/claude_test.go`: the command lines of `contracts/ai-backend.md` with the flag set that R10 records (read tools only, `--fork-session`, `--permission-mode dontAsk`, `DECIDEMUX_AI_CMD` override), stream parsing with a recorded stream, missing source falls back to card-only, backend failure returns an error and leaves answers intact
- [x] T061 [US2] Add the routes `POST /api/s/{id}/ask` and `GET /api/s/{id}/chat/{decision}` in `internal/server/http.go`. Save chat lines to `chat/<Dxx>.jsonl` with `meta`, `flag`, and `error` fields. Add tests in `internal/server/ask_test.go` with the fake backend, including "AI not available" and the flag saved with the reply.

**Checkpoint**: `go test ./internal/ai/ ./internal/server/` passes. SC-006 test set has 20 or more replies.


---

## Phase 12: US2 Ask AI web (P2)

**Goal**: Glossary popover, Ask panel with a clear AI label, and the warning on a flagged reply.

- [x] T062 [US2] Write `web/src/components/Glossary.svelte`: marked terms, popover with the definition and an "Ask AI" action, key `t`. No glossary controls when the card has no glossary (FR-023, US2-6).
- [x] T063 [US2] Write `web/src/components/AskPanel.svelte`: quick chips, free text, "more detail", streamed reply in a panel labelled "AI output" apart from the options, key `e` (FR-024, FR-025)
- [x] T064 [US2] Show the warning bar on a flagged reply, the "card only" notice (FR-028), and the "AI is not available" message with picks still working
- [x] T065 [US2] Add the Ask AI strings to `web/src/lib/text.ts` and add the new keys to `web/tests/keys.test.ts` and `web/src/lib/keys.ts`
- [x] T066 [US2] Run `npm run check`, `make test`, and `make build`. Fix every error.

**Checkpoint**: `make test` passes. The browser walk for Ask AI is in Phase 17.

---

## Phase 13: US3 cascade view, lock-in, resume (P3)

**Goal**: The app shows moot, implied, stale, and conflict items. One-way picks need a typed confirm. A crashed session resumes.

**Independent test**: `go test ./internal/server/ -run Resume` and `npm test` pass.

- [x] T067 [P] [US3] Write `web/tests/cascadeView.test.ts`: `changes[]` turn into toast messages that name the item and the cause, and undo shows the return states (FR-032, US3-1 to US3-3). Tests must fail.
- [x] T068 [P] [US3] Write `internal/server/resume_test.go`: kill the server in the middle of a write, add a partial line to `answers.jsonl`, reopen with `open --resume`, and check that all answers and chats return and the partial line is gone (FR-034, SC-005)
- [x] T069 [US3] Write `web/src/lib/cascadeView.ts`. T067 must pass.
- [x] T070 [US3] Write `web/src/components/ConfirmOneWay.svelte`: list `irreversible` items, require the typed key, `Esc` cancels and saves nothing (FR-033)
- [x] T071 [US3] Show `implied` items with accept and reject, the batch accept at close, and `stale` and `conflict` states with the item list on the card and on `CloseScreen.svelte` (US3-2, FR-035)
- [x] T072 [US3] Fix what T068 finds in `internal/session/store.go` and `internal/cli/open.go` (`--resume`). Run `make test`.

**Checkpoint**: `make test` passes. The browser walk for this story is in Phase 17.

---

## Phase 14: US4 read-back, list, focus, skill (P4)

**Goal**: A skill can hand a list to the app and read the result with the commands only.

**Independent test**: Open a session, answer two items, run `show --json`. It lists the two answers and the pending items, and the session stays open.

- [x] T073 [P] [US4] Write `internal/cli/show_test.go` and `internal/cli/list_test.go`: readable and `--json` output, fields in `contracts/cli.md`, exit codes, `show` works while the server runs and does not close the session (FR-036, FR-037)
- [x] T074 [US4] Write `internal/cli/show.go` and `internal/cli/list.go`. They read session files directly and do not need the server (SC-009). T073 must pass.
- [x] T075 [US4] Write `internal/cli/focus.go` (socket `focus`, starts the server if needed) and a test with a fake socket
- [x] T076 [US4] Write `internal/cli/skill.go` and the embedded `internal/cli/skill.md`: the instructions an agent needs to build an input file, run `open`, and run `show --json` (FR-036, FR-038). Add a test that the text has no home path.
- [x] T077 [US4] Write `skill/SKILL.md` in the repo: a thin wrapper that tells the agent to run `decidemux skill`. **Do not copy it to `~/.claude/skills/`. Installing it needs user approval.** Add one line at the top of the file with the install command for the user.
- [x] T078 [US4] Add a test that `show` on `testdata/phase1.json` with 2 answers returns in under 2 seconds (SC-009). Run `make test`.

**Checkpoint**: `make test` passes. The browser walk for this story is in Phase 17.

---

## Phase 15: Polish

**Purpose**: Budget, offline rules, and text rules.

- [x] T079 [P] Count production lines with `find cmd internal web/src -name '*.go' -o -name '*.ts' -o -name '*.svelte' -o -name '*.css'` minus tests, and compare with the R16 table. Report each part. If a part is over budget by 25%, cut scope in that part first.
- [x] T080 [P] Check that the app makes no network call: `grep -rn 'http.Get\|http.Post\|net.Dial' internal/ cmd/` shows only loopback and socket use. Check that `go.mod` has no third-party module.
- [x] T081 [P] Check `web/src/lib/text.ts` and all Svelte text for Simple English: short sentences, no filler, one word for one meaning
- [x] T082 [P] Check that `grep -rn '/home/' testdata/ internal/ cmd/ web/src skill/ --exclude='*_test.go' --exclude-dir=webdist` prints nothing. Test files are excluded: five `_test.go` files hold fake paths such as `/home/alice` as mask input, or the string itself as the thing to search for. Fixtures, ledgers, production code, web, and skill are clean.
- [x] T083 Run `make clean && make build && make test`. Record the test counts.

**Checkpoint**: All checks pass.

---

## Phase 16: Browser walks for US2, US3, US4

**Purpose**: Final walks with the `run` skill. Do nothing else in this phase.

- [x] T084 [US2] Walk quickstart Q (Ask AI, steps 1 to 6) with a real `source` block. Needs the T012 gate.
- [x] T085 [US3] Walk quickstart S3 (cascade, one-way dialog, kill, resume)
- [x] T086 [US4] Run quickstart S4 (`show` while open, `list`) and give the `time` output
- [x] T087 Report to the user: all results, and that `skill/SKILL.md` waits for approval to install in `~/.claude/skills/decidemux/`

**Checkpoint**: All user stories pass their independent tests.

---

## Dependencies and order

- Phase 1 first. Phase 2 needs only Phase 1 and can run beside Phases 3 to 10.
- Phases 3, 4, 5 run in order: session, then cascade, then ledger. T019 to T021 (fixtures) can run beside Phase 3.
- Phase 6 needs Phases 3 to 5. Phase 7 needs Phase 6. Phases 8 and 9 need Phase 6 for the API shape and can run beside Phase 7.
- Phase 10 needs Phases 7 to 9.
- Phase 11 needs Phase 6 and T012. Phase 12 needs Phases 9 and 11.
- Phase 13 needs Phase 9 and the cascade engine of Phase 4. It does not need Phase 12.
- Phase 14 needs Phase 7. It can run beside Phases 11 to 13.
- Phase 15 needs Phases 12 to 14. Phase 16 is last.

### Parallel examples

- Phase 3: T013, T014, T015 write three test files at the same time.
- Phase 4: T020 and T021 build fixtures at the same time.
- Phase 9: T047, T048, T049 touch different components.

## Implementation strategy

1. **MVP**: Phases 1 to 10. This gives US1: walk a list and get a ledger.
2. **Next**: Phases 11 and 12 (US2). Do them only after the gate (T012) passes.
3. **Then**: Phase 13 (US3) and Phase 14 (US4). Both can come before US2 if the gate fails. A failed gate blocks Ask AI only.
4. **Last**: Phases 15 and 16.
5. After each phase, run `make test` and write one checkpoint line.
