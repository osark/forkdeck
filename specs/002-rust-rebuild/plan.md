# Implementation Plan: Forkdeck rebuild

**Branch**: `002-rust-rebuild` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-rust-rebuild/spec.md`

## Summary

Forkdeck is one Rust binary. The CLI, the axum server, and the Tauri window are modes of this binary. The Leptos UI is compiled to WebAssembly and embedded.
The `app` window mode starts `forkdeck window <id>`, which shows the page of the local server. If this window fails, a browser tab opens.
The behavior is that of the Go app and the 001 contracts. The Go app stays in the repository as the reference until the last phase.

Read with this plan: [research.md](research.md) (decisions and rejected options), [data-model.md](data-model.md), [contracts/differences.md](contracts/differences.md), [contracts/window.md](contracts/window.md), [contracts/package.md](contracts/package.md), [quickstart.md](quickstart.md).

## Technical Context

**Language/Version**: stable Rust 1.100.1, edition 2024, pinned in `rust-toolchain.toml` with the target `wasm32-unknown-unknown`.

**Primary Dependencies**: axum, tokio, tauri 2, leptos 0.8 (`csr`), serde. Full table with reasons: research.md R2.

**Storage**: files only, in `~/.local/share/forkdeck` (data-model.md).

**Testing**: `cargo test` on the host for all crates. Golden files, an ignored parity test against the Go app, and manual checks for the window.

**Target Platform**: Linux desktop, x86-64, WebKitGTK 4.1.

**Project Type**: CLI, local web app, and native window in one binary.

**Performance Goals**: 001 goals stay. `open` with the native window returns in about 1 second (measured: 0.35 s warm, 1.2 s cold for the window part).

**Constraints**: no network at run time, loopback only, no `unsafe` in project code, ledger equal by byte (FR-015).

**Scale/Scope**: one user, up to 60 items for each session. About 11,600 production lines (research.md R15).

## Constitution Check

*GATE: checked with version 2.0.0 before Phase 0 and again after Phase 1.*

| Principle | How the design meets it | Pre | Post |
|---|---|---|---|
| I. The ledger is the record | Same files and same renderer rules. Byte parity (R9). The window holds no state. | Pass | Pass |
| II. The app shows, the agent thinks | No new rule logic. Reply check ported with its fixtures. | Pass | Pass |
| III. Local only | Same access rules. `wasm-unsafe-eval` is the only policy change (R3, R6). No Tauri capability. The token is not in process arguments. All assets are embedded. | Pass | Pass |
| IV. One binary | One dynamic binary with four modes: CLI, `serve`, `window`, `app`. Bundle as in the rule. | Pass | Pass |
| V. Test-first for the core | Tests of each core module are ported before the module (tasks.md, phases 2 to 7). | Pass | Pass |
| VI. Keyboard first, never color alone | Same key map, shapes, and CSS. The contrast test is ported. | Pass | Pass |
| VII. Small on purpose | Dependency table with reasons (R2). Budget for each part (R15). | Pass | Pass |
| Constraints | Toolchain pinned. `Cargo.lock` committed. UI text in one file, `logic/text.rs`. | Pass | Pass |

Gate result: pass. No violation, so there is no Complexity Tracking table.

## Project Structure

### Documentation (this feature)

```text
specs/002-rust-rebuild/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/   differences.md, window.md, package.md
└── tasks.md     (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml, Cargo.lock, rust-toolchain.toml, Makefile
crates/
├── core/src/          model, validate, mask, cascade, ledger, reply_check, api, goquote
├── forkdeck/
│   ├── build.rs       table of embedded UI files, tauri-build
│   ├── tauri.conf.json, icons/
│   ├── assets/        skill.md, session.schema.json, empty.html
│   ├── src/           main.rs
│   │   ├── cli/       args, open, show, list, focus, app, skill, serve, summary, client
│   │   ├── server/    http, auth, events, sock, ask, assets, serve
│   │   ├── ai/        backend, claude, prompt
│   │   ├── window/    launch (CLI side), run (Tauri side), sock
│   │   └── store.rs
│   └── tests/         install.rs, walks.rs, parity.rs (ignored by default)
└── ui/
    ├── Trunk.toml, index.html, boot.js, favicon.svg
    ├── styles/        tokens.css, app.css, one file for each component
    └── src/           main.rs, app.rs, store.rs, api.rs, logic/, components/
packaging/             install, net.arkdev.Forkdeck.desktop, icon SVG, SKILL.md
testdata/              shared by the Go and the Rust tests
```

Build output: `target/`, `crates/ui/dist/`, and `dist/forkdeck/`. All are git-ignored.
The Go tree (`cmd/`, `internal/`, `web/`, `skill/`, `schema/`, `go.mod`, `.nvmrc`) stays until the last phase of tasks.md.

**Structure Decision**: a Cargo workspace at the root, with three crates (R1). A unit test file is next to its module and ends in `_test.rs`, so the line count can skip it.

### Makefile targets

| Target | Work |
|---|---|
| `ui` | `trunk build --release` in `crates/ui` |
| `build` | `ui`, then `cargo build --release --locked -p forkdeck` |
| `test` | `ui`, then `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` |
| `parity` | Builds the Go reference to `target/parity/decidemux`, then runs the ignored parity test |
| `package` | `build`, then writes `dist/forkdeck/` |
| `install` | `package`, then `dist/forkdeck/install` |
| `lines` | Production lines for each part of R15 |
| `go-test` | Go and Vitest tests of the reference app, until the last phase |
| `clean` | `cargo clean`, `crates/ui/dist`, `dist/` |

`make build OFFLINE=1` adds the offline flags of Cargo and Trunk (research.md R6).

CAUTION: No target and no phase can delete or write `bin/`. The installed `decidemux` command links to `bin/decidemux`. The old `clean` target deletes it, so phase 1 replaces that target.
`bin/` stays in `.gitignore`.

## Test reuse

`testdata/` stays at the root. Both apps read the same files. The Rust tests find it with `CARGO_MANIFEST_DIR`.

| Source | Use in Rust |
|---|---|
| `testdata/*.json`, `*.answers.jsonl` | Inputs of the validate, cascade, ledger, and server tests |
| `testdata/invalid/*.json` and `*.errors.txt` | Each file must give exactly the lines of its `.errors.txt` |
| `internal/ledger/testdata/golden/*.md` | Move to `testdata/golden/` in phase 1 with `git mv`. Change the path in `golden_test.go`. The Rust test compares bytes. |
| `testdata/ledgers/*.md` | Skeleton test against the two sample ledgers |
| `testdata/replies/**/cases.json` | Reply check, with the known misses |
| `testdata/streams/*.jsonl` | Output of a fake `claude` script |
| `internal/**/*_test.go` | Port each test function with the same name in snake case, for example `derive_test.go` to `cascade_test.rs`. The commit names each one that has no port, with the reason. |
| `web/tests/*.test.ts` | Port to `crates/ui/src/logic/*_test.rs`. `contrast` reads `styles/tokens.css`. `schema` uses `jsonschema`. |

The Rust tests never write a golden file. Only the Go app writes them.

**Parity test** (SC-002, `make parity`). `testdata/walks/<fixture>.jsonl` holds the HTTP requests of one walk for each valid fixture: picks, a one-way pick, defer, undo, accept, reject, and close.
The test starts both apps with `--window none`, sends the same requests, and compares after each request:

1. `ledger.md` by byte, after it replaces dates and times with a fixed text
2. The `state` reply by value, without the ID and the ledger path
3. The output and exit code of `show`, `show --json`, `list`, and `open` with each invalid file

The test also saves the final Go ledgers as `testdata/golden/walks/<fixture>.md`. A normal Rust test replays the walks against them. This check stays after the Go app is deleted.

## Implementation order

[tasks.md](tasks.md) holds the phases and their order. Each phase ends with `make test` green and one commit.

| Phases | Work |
|---|---|
| 1 | Setup: Trunk check, workspace, toolchain file, lints, new Makefile, UI skeleton, embedded assets, move of the golden files. `make go-test` still passes. |
| 2 to 3 | Core, test-first: model, validate, mask, cascade, ledger, reply check, API types. All golden files pass. |
| 4 to 7 | Server, Ask AI, and CLI with `tab` and `none`, test-first |
| 8 | `make parity` passes |
| 9 to 10 | Window, `focus`, tab fallback. The focus check of R5 on the real desktop. |
| 11 to 15 | UI: CSS, logic with tests, components, screen comparison with the Go app |
| 16 | Package and install |
| 17 | `forkdeck app` and `/empty` |
| 18 to 19 | Polish and the acceptance walk |
| 20 | The user accepts the installed app (SC-005). Only then delete the Go tree, `make parity`, and `make go-test`. Keep `testdata/` and the walk goldens. |

The window phases and the UI phases do not depend on each other. The window is first because it holds the largest unknown.

## Risks

1. **Focus on Wayland.** GNOME can refuse to raise a window (R5). If no method works, FR-008 is not met, and the user must decide.
2. **Blank window.** WebKitGTK can draw nothing with some NVIDIA drivers. This machine has Intel and NVIDIA. `ready` does not detect it. If it occurs in the window phases, set `WEBKIT_DISABLE_DMABUF_RENDERER=1` in the window process.
3. **Missing system library.** The dynamic linker then stops every command, also `show`. The install script checks with `ldd`.
4. **Two skills.** The old `decidemux` skill stays installed. An agent can select it. The user must remove it after acceptance.
5. **Build needs a network once.** Cargo and Trunk download crates and `wasm-bindgen`. The binary does not.
