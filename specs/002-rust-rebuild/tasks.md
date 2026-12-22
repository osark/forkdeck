# Tasks: Forkdeck rebuild

**Input**: `specs/002-rust-rebuild/` (spec.md, plan.md, research.md, data-model.md, quickstart.md, contracts/)

**Tests**: Required (constitution V). Write the tests of a module before the module.

## Rules for each implementer

- You MUST NOT write or delete `bin/`. You MUST NOT run `make clean` before T003 replaces it. The installed `decidemux` links to `bin/decidemux`.
- You MUST NOT write `~/.local/share/decidemux`. For each manual run, set `FORKDECK_DATA_DIR`, `DECIDEMUX_DATA_DIR`, and `XDG_CACHE_HOME` to new temporary directories. Only T103 and T104 use the real directories.
- Run `. ~/.cargo/env` first. For `make go-test`, use Node 24: `PATH="$HOME/.nvm/versions/node/v24.24.0/bin:$PATH"`.
- Read only the Go or Svelte files that your task names. The Go code wins over the 001 contracts.
- Stop only the processes that you started.
- End each phase with `make test` green and one commit. Run long builds in the background with a log file.
- "Port the tests" means: each Go test function gets the same name in snake case. The commit names each one with no port, and the reason.
- If a new crate is necessary, add its row to research.md R2 first.

## Format: `[ID] [P?] [Story?] Description`

`[P]` means: the task can run in parallel with the other `[P]` tasks next to it (different files).

## Phase 1: Setup

**Goal**: an empty Rust app builds, serves nothing yet, and the Go app still passes.

- [X] T001 Check the Trunk settings of research.md R6 first. In a scratch directory outside the repository, build a minimal Leptos `csr` app with Trunk 0.22.3 and `filehash = false`, `inject_scripts = false`, `public_url = "/assets/"`. Make sure that the output has fixed file names and `index.html` has no inline script. If a key differs, correct R6 in `specs/002-rust-rebuild/research.md` before T004.
- [X] T002 Create the workspace: `Cargo.toml` (lints: `unsafe_code = "forbid"`, release profile with `opt-level = "z"` and LTO), `rust-toolchain.toml` (1.100.1, `wasm32-unknown-unknown`), `crates/core/Cargo.toml` and `src/lib.rs`, `crates/forkdeck/Cargo.toml` and `src/main.rs`. Commit `Cargo.lock`. Add `target/`, `crates/ui/dist/`, `dist/` to `.gitignore` and keep `bin/`.
- [X] T003 Replace `Makefile` with the targets of plan.md, "Makefile targets". No target can write or delete `bin/`. `go-test` holds the old `test` work. `parity` builds the Go app to `target/parity/decidemux`. `make build OFFLINE=1` adds the offline flags. `package`, `install`, and `parity` can fail with a clear message until their phases.
- [X] T004 Create the UI skeleton: `crates/ui/{Cargo.toml,Trunk.toml,index.html,boot.js,favicon.svg,src/main.rs}` (research.md R6). The favicon is a copy of `web/public/favicon.svg`.
- [X] T005 Create `crates/forkdeck/build.rs`: a table of `include_bytes!` lines for `crates/ui/dist/`, with a clear error if the UI is not built. Expose it from `crates/forkdeck/src/server/assets.rs`.
- [X] T006 Move `internal/ledger/testdata/golden/*.md` to `testdata/golden/` with `git mv`. Change the path in `internal/ledger/golden_test.go`.
- [X] T007 Run `make test`, `make build`, and `make go-test`. Make sure that `ls -l bin/decidemux` is unchanged. Commit.

## Phase 2: Foundational - core types and validation

**Goal**: `crates/core` reads, checks, and masks a session as Go does.

**Independent test**: each file in `testdata/invalid/` gives exactly the lines of its `.errors.txt`.

- [X] T008 Port the tests of `internal/session/{validate,mask,schema}_test.go` to `crates/core/src/{validate_test,mask_test,schema_test}.rs`. The schema test compares `crates/forkdeck/assets/session.schema.json` with `specs/001-decidemux/contracts/session.schema.json` without `$id`, `title`, and `description`. Port `web/tests/schema.test.ts` with `jsonschema` (no default features).
- [X] T009 Implement `crates/core/src/model.rs` from `internal/session/model.go` with the four serde rules of data-model.md.
- [X] T010 [P] Implement `crates/core/src/goquote.rs`: Go `%q` (research.md R9 item 5), with tests.
- [X] T011 Implement `crates/core/src/validate.rs` from `internal/session/validate.go`. Use `serde_ignored` for unknown fields. Use ASCII classes in each regular expression (R9 item 2).
- [X] T012 [P] Implement `crates/core/src/mask.rs` from `internal/session/mask.go`.
- [X] T013 [P] Copy `schema/session.schema.json` to `crates/forkdeck/assets/session.schema.json`. Change only `$id`, `title`, and `description` to the new name. The `schema` value stays `decidemux/v1`.

## Phase 3: Foundational - cascade, ledger, reply check, API types

**Goal**: the rules and the ledger bytes are equal to Go.

**Independent test**: all golden files in `testdata/golden/` match by byte.

- [X] T014 Port `internal/cascade/{derive,fixtures}_test.go` to `crates/core/src/cascade_test.rs`.
- [X] T015 Implement `crates/core/src/cascade.rs` from `internal/cascade/{derive,changes}.go`.
- [X] T016 Port `internal/ledger/{golden,prefix,fixtures}_test.go` to `crates/core/src/ledger_test.rs`, plus the skeleton test against `testdata/ledgers/`. The tests never write a golden file.
- [X] T017 Implement `crates/core/src/ledger.rs` line by line from `internal/ledger/render.go`. Add one test for each of the eight items in research.md R9.
- [X] T018 [P] Port `internal/ai/replycheck_test.go`, then implement `crates/core/src/reply_check.rs` from `internal/ai/replycheck.go` with `testdata/replies/`.
- [X] T019 [P] Implement `crates/core/src/api.rs`: `stateView`, `answerReq`, `answerResp`, `askReq`, and event payloads from `internal/server/{http,ask,events}.go`. `crates/core` MUST build for `wasm32-unknown-unknown`.

## Phase 4: User Story 1 - store, auth, events, socket

**Goal**: sessions on disk and the server parts below HTTP.

**Independent test**: the tests of `store`, `auth`, `events`, and `sock` pass with temporary directories.

- [X] T020 [US1] Port `internal/session/store_test.go` to `crates/forkdeck/src/store_test.rs`. Add a test that loads and continues a session that the Go app wrote (FR-014).
- [X] T021 [US1] Implement `crates/forkdeck/src/store.rs` from `internal/session/store.go`. Data directory: data-model.md, Files (FR-003, FR-004). The list of sessions ignores names that start with a dot (differences.md).
- [X] T022 [P] [US1] Port the tests, then implement `crates/forkdeck/src/server/auth.rs` from `internal/server/auth.go` (token with `subtle`, Host and Origin rules).
- [X] T023 [P] [US1] Port the tests, then implement `crates/forkdeck/src/server/events.rs` from `internal/server/events.go`.
- [X] T024 [US1] Port the tests, then implement `crates/forkdeck/src/server/sock.rs` from `internal/server/sock.go` (envelope, modes, peer check, deadlines; socket name `forkdeck.sock`).

## Phase 5: User Story 1 - HTTP server and `serve`

**Goal**: `forkdeck serve` answers each route of 001 `contracts/http-api.md`, except `ask`.

**Independent test**: the ported HTTP, resume, and serve tests pass.

- [X] T025 [US1] Port `internal/server/{helper,http,resume}_test.go` to `crates/forkdeck/src/server/http_test.rs`.
- [X] T026 [US1] Implement `crates/forkdeck/src/server/http.rs` from `internal/server/http.go`. The `Content-Security-Policy` adds `script-src 'self' 'wasm-unsafe-eval'` (differences.md, HTTP). Test this header.
- [X] T027 [US1] Serve `GET /assets/{file}` and the index page from `crates/forkdeck/src/server/assets.rs`, with tests.
- [X] T028 [US1] Port `internal/server/serve_test.go`, then implement `crates/forkdeck/src/server/serve.rs` (idle stop, listen on `127.0.0.1` with a random port). Only `serve` starts tokio.
- [X] T029 [US1] Implement `crates/forkdeck/src/cli/serve.rs` and the `serve` dispatch in `crates/forkdeck/src/main.rs`, with `setsid` from `nix` as the first step (research.md R11).

## Phase 6: User Story 1 - Ask AI

**Goal**: the `ask` route works with a fake `claude`.

**Independent test**: the ported tests pass with `testdata/streams/`.

- [X] T030 [US1] Port `internal/ai/{claude,prompt}_test.go` to `crates/forkdeck/src/ai/{claude_test,prompt_test}.rs`. Add a test for the card-only fallback on `No conversation found` (differences.md, Ask AI).
- [X] T031 [US1] Implement `crates/forkdeck/src/ai/{mod,backend,prompt}.rs` from `internal/ai/{backend,prompt}.go` (`FORKDECK_AI_CMD`).
- [X] T032 [US1] Implement `crates/forkdeck/src/ai/claude.rs` from `internal/ai/claude.go`: `process_group(0)`, `killpg` on timeout, and the fallback (research.md R11, R14). A duration prints as Go prints it.
- [X] T033 [US1] Port `internal/server/ask_test.go`, then implement `crates/forkdeck/src/server/ask.rs` from `internal/server/ask.go` and add the route.

## Phase 7: User Story 1 - CLI with `tab` and `none`

**Goal**: `open`, `show`, `list`, `focus`, and `skill` match the baseline.

**Independent test**: the ported CLI tests pass, and `forkdeck open --input testdata/minimal.json --window none` prints a URL that answers.

- [X] T034 [US1] Port `internal/cli/{open,show,list,focus,skill}_test.go` and `internal/browser/find_test.go` (only the tab cases) to `crates/forkdeck/src/cli/`.
- [X] T035 [US1] Implement `crates/forkdeck/src/cli/{mod,args}.rs` and the dispatch in `main.rs`: flag forms of the Go `flag` package, usage text, and exit codes from `internal/cli/cli.go` and `cmd/decidemux/main.go`. Command name `forkdeck` in all text (FR-001).
- [X] T036 [US1] Implement `crates/forkdeck/src/cli/client.rs`: blocking `std` socket client, `ensureServer`, `register`.
- [X] T037 [US1] Implement `crates/forkdeck/src/cli/open.rs` with `--window tab|none` and `--resume`. `app` mode opens a tab until T048.
- [X] T038 [P] [US1] Implement `crates/forkdeck/src/cli/{show,summary,list}.rs` from the Go files of the same names.
- [X] T039 [P] [US1] Implement `crates/forkdeck/src/cli/focus.rs` (baseline behavior) from `internal/cli/focus.go`.
- [X] T040 [P] [US1] Implement `crates/forkdeck/src/cli/skill.rs` with `crates/forkdeck/assets/skill.md`, a copy of `internal/cli/skill.md` with the new names (FR-002). `--schema` prints the schema of T013.

## Phase 8: User Story 1 - parity with the Go app

**Goal**: `make parity` shows 0 differences (FR-015, SC-002).

**Independent test**: `make parity` passes.

- [X] T041 [US1] Write `testdata/walks/<fixture>.jsonl` for each valid fixture in `testdata/`: picks, a one-way pick, defer, undo, accept, reject, and close.
- [X] T042 [US1] Implement `crates/forkdeck/tests/parity.rs` (ignored by default) with the three comparisons of plan.md, "Parity test". Give each app its own temporary data directory. Replace dates and times with a fixed text.
- [X] T043 [US1] Complete the `parity` target in `Makefile`. Run it. Correct each difference in the Rust code, never in a golden file.
- [X] T044 [US1] Save the final Go ledgers to `testdata/golden/walks/<fixture>.md`. Add `crates/forkdeck/tests/walks.rs`, a normal test that replays the walks against them.

## Phase 9: User Story 1 - native window code

**Goal**: `app` mode starts `forkdeck window <id>`, with tab fallback (contracts/window.md).

**Independent test**: the handshake and socket tests pass with no display.

- [X] T045 [US1] Write `crates/forkdeck/src/window/{launch_test,sock_test}.rs`: fake programs that print `ready`, exit, and wait; a fake window object for `raise` and `load`; the URL check.
- [X] T046 [US1] Implement `crates/forkdeck/src/window/sock.rs`: `window-<id>.sock` with `raise` and `load`, the stale-socket rule, and the rules of 001 `socket.md`.
- [X] T047 [US1] Add `tauri` and `tauri-build`: `crates/forkdeck/{tauri.conf.json,icons/}` and `build.rs`. No capability. Feature `custom-protocol`. Put the application icon source in `packaging/net.arkdev.Forkdeck.svg`.
- [X] T048 [US1] Implement `crates/forkdeck/src/window/launch.rs` and use it in `cli/open.rs`: pipe on stdout, 5-second limit, kill, tab fallback, warning `no native window: <reason>`, output `opened an app window: native`, and the baseline message if the tab fails too.
- [X] T049 [US1] Implement `crates/forkdeck/src/window/run.rs` and the `window <id>` dispatch: `setsid`, `register`, the settings table of window.md, `ready` after the first page load, delete the socket on close.
- [X] T050 [US1] Add the `raise` and reopen steps of window.md, "`forkdeck focus <id>`", to `crates/forkdeck/src/cli/focus.rs`, with tests.

## Phase 10: User Story 1 - window checks on the real desktop

**Goal**: the manual checks of quickstart.md section 2 pass. Needs the desktop session of the user.

- [ ] T051 [US1] Run `make build`, then each row of quickstart.md section 2 with temporary directories. Close each window that you open. Record the result of each row in the commit message.
- [X] T052 [US1] Do the focus check of research.md R5 in the given order, and keep the first method that works in `crates/forkdeck/src/window/run.rs`. If you cannot observe the focus yourself, keep method (1), write `focus: not verified` in R5, and T102 asks the user. If no method works, write it in R5, because FR-008 then needs a user decision.
- [ ] T053 [US1] If the window is blank, set `WEBKIT_DISABLE_DMABUF_RENDERER=1` in the window process (plan.md, Risks) and record it in research.md.

## Phase 11: User Story 1 - UI styles and logic

**Goal**: all CSS and all pure UI logic exist, with tests (research.md R7, R8).

**Independent test**: `cargo test -p forkdeck-ui` passes on the host.

- [x] T054 [US1] Copy `web/src/styles/tokens.css` and `web/src/app.css` to `crates/ui/styles/`. Move each Svelte `<style>` block to `styles/<component>.css` with a script, wrap it in the root class with CSS nesting, move the `:global(...)` rules, and link all files in `index.html`.
- [x] T055 [P] [US1] Port `web/tests/{rail,keys}.test.ts`, then implement `crates/ui/src/logic/{rail,keys}.rs`.
- [x] T056 [P] [US1] Port `web/tests/{cascadeView,chat}.test.ts`, then implement `crates/ui/src/logic/{cascade_view,chat}.rs`.
- [x] T057 [P] [US1] Port `web/tests/{glossary,options,status}.test.ts`, then implement `crates/ui/src/logic/{glossary,options,status}.rs`. The `localStorage` key is `forkdeck.options`.
- [x] T058 [P] [US1] Implement `crates/ui/src/logic/text.rs` from `web/src/lib/text.ts` with the new name.
- [x] T059 [P] [US1] Port `web/tests/api.test.ts`, then implement the event parser and URL token logic in `crates/ui/src/logic/events.rs`.
- [x] T060 [P] [US1] Port `web/tests/contrast.test.ts` to `crates/ui/src/logic/contrast_test.rs`. It reads `styles/tokens.css`.

## Phase 12: User Story 1 - UI shell

**Goal**: the page loads a session and shows the app bar and the rail.

**Independent test**: a session URL shows the title and each rail item.

- [x] T061 [US1] Implement `crates/ui/src/api.rs` from `web/src/lib/api.ts` (fetch wrapper and event stream reader with `web-sys`).
- [x] T062 [US1] Implement `crates/ui/src/store.rs` from `web/src/lib/{store,model}.ts`, with `core::api` types.
- [x] T063 [US1] Implement `crates/ui/src/{main,app}.rs` from `web/src/{main.ts,App.svelte}`, with the state screens (`StateCard.svelte`, `ClosedBanner.svelte`) in `components/`.
- [x] T064 [P] [US1] Implement `crates/ui/src/components/{icon,shape}.rs` from `Shape.svelte` and `components/icons/`.
- [x] T065 [US1] Implement `crates/ui/src/components/{app_bar,rail}.rs` from `AppBar.svelte` and `Rail.svelte`.

## Phase 13: User Story 1 - UI card and answers

**Goal**: the user can answer, defer, and undo, with mouse and keys.

**Independent test**: walk `testdata/minimal.json` in a browser to the end.

- [x] T066 [US1] Implement `crates/ui/src/components/card.rs` from `Card.svelte`.
- [x] T067 [P] [US1] Implement `crates/ui/src/components/{option_cards,options_table}.rs` from the Svelte files of the same names.
- [x] T068 [P] [US1] Implement `crates/ui/src/components/{modal,confirm_one_way,defer_form,toast}.rs` from the Svelte files of the same names.
- [x] T069 [US1] Wire the key map of `logic/keys.rs` into `app.rs`, as `App.svelte` does (constitution VI).

## Phase 14: User Story 1 - UI panels and close screen

**Goal**: each screen of the Go app exists in the Rust UI.

**Independent test**: `make test` passes with no warning, and each component in `web/src/components/` has a Rust module.

- [x] T070 [US1] Implement `crates/ui/src/components/ask_panel.rs` from `AskPanel.svelte`.
- [x] T071 [P] [US1] Implement `crates/ui/src/components/close_screen.rs` from `CloseScreen.svelte`.
- [x] T072 [P] [US1] Implement `crates/ui/src/components/{glossary,help}.rs` from `Glossary.svelte` and `Help.svelte`.
- [x] T073 [US1] Add the new parts to `app.rs` and check that each text comes from `logic/text.rs`.

## Phase 15: User Story 1 - screen comparison

**Goal**: the screens of both apps look and act the same.

- [x] T074 [US1] Start both apps with `--window none` on `testdata/phase1.json`. Take a screenshot of the main screen in light and dark with headless Chrome. Correct the differences in `crates/ui/`.
- [x] T075 [US1] Do the same for the Ask AI panel (fake `FORKDECK_AI_CMD`), the glossary, the dialogs, and help.
- [x] T076 [US1] Do the same for the close screen and the state screens.
- [x] T077 [US1] Press each key of 001 `contracts/ui.md` and each copy button in the Rust UI. Correct each failure.

## Phase 16: User Story 2 - package and install

**Goal**: `make package` writes the bundle, and `install` follows contracts/package.md.

**Independent test**: `cargo test --test install` passes with a temporary home.

- [x] T078 [US2] Write `crates/forkdeck/tests/install.rs`: each row of the owner table, a second install, a damaged session, a missing old directory, a session that exists in both, and a hash of the old directory before and after.
- [x] T079 [US2] Write `packaging/install` with the order of work and the copy rules of contracts/package.md.
- [x] T080 [P] [US2] Write `packaging/net.arkdev.Forkdeck.desktop` (`X-Forkdeck-Managed=true`, `Exec=... app`) and finish `packaging/net.arkdev.Forkdeck.svg`.
- [x] T081 [P] [US2] Write `packaging/SKILL.md` from `skill/SKILL.md`, with name `forkdeck` and the line `<!-- forkdeck-managed -->`.
- [x] T082 [US2] Complete the `package` and `install` targets in `Makefile`, with `.forkdeck-bundle` and `.forkdeck-release` (data-model.md, Bundle).
- [x] T083 [US2] Run `make package`, then install into a temporary `FORKDECK_INSTALL_PREFIX` with a copy of one old session. Do not install into `~/.local` here.
- [x] T084 [US2] Open a window from that install. Read `xprop WM_CLASS` and set `StartupWMClass`. If `xprop` cannot see the window, set `GDK_BACKEND=x11` for this read only.

## Phase 17: User Story 3 - `forkdeck app`

**Goal**: the icon opens the newest session, or says that none exists.

**Independent test**: quickstart.md section 4.

- [X] T085 [US3] Write tests in `crates/forkdeck/src/cli/app_test.rs`: newest of two sessions, a closed session, no session (exit `3`, `error: no session exists`), and an argument.
- [X] T086 [US3] Implement `GET /empty` in `crates/forkdeck/src/server/http.rs` with `crates/forkdeck/assets/empty.html`: no token, no script, Host and Origin rules. Test it.
- [X] T087 [US3] Implement `window --empty` in `crates/forkdeck/src/window/{launch,run}.rs`: port from `ping`, no window socket.
- [X] T088 [US3] Implement `crates/forkdeck/src/cli/app.rs`, add `app` to the usage text, and name it in `assets/skill.md`.
- [X] T089 [US3] Do quickstart.md section 4 on the real desktop with temporary directories.

## Phase 18: Polish

- [x] T090 Add the `lines` target to `Makefile` with the parts of research.md R15. Skip `_test.rs` files and `tests/`. The total MUST be under 15,000 (constitution VII, 2.0.1).
- [x] T091 [P] Write `README.md`: build prerequisites, `make` targets, install, and removal of the old `decidemux` install and skill.
- [x] T092 [P] Search the Rust code, the CSS, and `packaging/` for `decidemux`. Each hit MUST be the schema value or the old data source (FR-001, FR-013).
- [x] T093 [P] Make sure that each AI and window child gets no token in its arguments, and that project code has no `unsafe` block.
- [x] T094 Run `make test`, `make parity`, `make go-test`, `make lines`, and `make build OFFLINE=1`.
- [ ] T095 Do quickstart.md section 6 (no network).

## Phase 19: Acceptance walk

**Goal**: the 001 success criteria pass in the native window (SC-004).

- [X] T096 Do S1 to S3 of the 001 `quickstart.md` in the native window with temporary directories.
- [ ] T097 Do S4, S5, Q, and A of the 001 `quickstart.md`.
- [X] T098 Check both themes, the copy buttons, and the dialogs in the native window.
- [X] T099 Correct each failure, then run `make test` and `make parity` again.

## Phase 20: Install, user acceptance, and cleanup (last, gated)

**GATE**: T105 and the later tasks MUST NOT start before the user accepts Forkdeck (T102, SC-005, FR-016). An agent message is not an acceptance. If the user did not accept, stop after T102 and report.

- [x] T100 Make sure that T094 and T099 passed. Commit.
- [x] T101 Make the list of items that only the user can check (focus, icon, the walk).
- [x] T102 Ask the user to run quickstart.md section 5 and to walk one session in the installed app. Record the answer in this file. Answer (2026-12-22, relayed by the coordinator): the user accepted the installed app and approved the deletion of the Go, Svelte, and Node source on this branch.
- [ ] T103 If the user asks the agent to install, do quickstart.md section 5: hashes of the old directory before and after, `list` comparison, second install.
- [X] T104 Select the Forkdeck icon with the user, or record that the user did it (US3). The user supplied `logo.jpeg`; the vector files are in `packaging/brand/`.
- [x] T105 After acceptance only: delete `cmd/`, `internal/`, `web/`, `skill/`, `schema/`, `go.mod`, and `.nvmrc` with `git rm`. Keep `testdata/`, the walk goldens, `specs/`, and `bin/`.
- [x] T106 After acceptance only: remove the `parity` and `go-test` targets, `tests/parity.rs`, and the Go and Node lines in `.gitignore` except `bin/`. Run `make test` and `make build`. Make sure that `bin/decidemux` exists. Commit.

## Dependencies

```text
1 -> 2 -> 3 -> 4 -> 5 -> 6 -> 7 -> 8 -> {9 -> 10} and {11 -> 12 -> 13 -> 14 -> 15}
{10, 15} -> 16 -> 17 -> 18 -> 19 -> 20
```

- US1 is phases 4 to 15. US2 is phase 16. US3 is phase 17.
- US2 needs US1. The desktop entry of US2 runs `app`, which US3 adds. US3 needs the window of phase 9.
- Phases 9 to 10 and phases 11 to 15 do not depend on each other. Run them in parallel only in separate worktrees.

## Parallel examples

- US1: T055 to T060 (separate logic modules). T038, T039, and T040 (separate command files).
- US2: T080 and T081.
- US3: no parallel task. Each task uses the one before it.

## Implementation strategy

The MVP is phases 1 to 15 (US1). Each phase ends with a green `make test` and one commit. US2 and US3 add to a working product. The Go app stays until phase 20.
