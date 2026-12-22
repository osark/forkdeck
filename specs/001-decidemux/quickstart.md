# Quickstart and checks: decidemux

This guide proves the feature works. Each check names the requirement it covers. Contracts are in `contracts/`. Rules are in `data-model.md`.

## Prerequisites

- Go 1.22 or newer: `go version`.
- nvm: `command -v nvm` in an interactive shell.
- A Chromium-family browser for the app window. Without one, the app opens a browser tab.
- `claude` on `PATH` for the Ask AI checks.

## Build and test

```sh
cd forkdeck   # the repository root
nvm install            # reads .nvmrc
nvm use
make build             # npm ci and npm run build in web/, then go build
make test              # go vet ./..., go test ./..., npm test in web/
```

Expected: `bin/decidemux` exists. `ldd bin/decidemux` prints `not a dynamic executable`. All tests pass.

## S1. Open a session and walk it (US1, FR-001 to FR-022)

```sh
bin/decidemux open --input testdata/phase1.json
```

1. The command prints an ID and returns in under 1 second (FR-001, SC-001).
2. The window shows 10 rail chips with a hollow circle and the card of D01. The current chip shows its title.
3. Press `1`. The rail chip of D01 shows a filled check and the label "Decided". The next card shows.
4. Open the ledger: `bin/decidemux show <id> --json | jq -r .ledger`. The D01 block exists (FR-016).
5. On D02, press `d`. Type an owner. The rail chip shows the clock shape. The tooltip and the card show the owner.
6. Go back with `←`. Press `u` on D01. The rail shows D01 as pending. The ledger has a new D01 block with `Supersedes:` (FR-018).
7. Press `?`. The key list shows. Finish every item with keys only (SC-002, SC-010).
8. Press `c`. The recap table lists every item. Deferred items show owner and blocks.

## S2. Ledger layout (SC-004)

```sh
go test ./internal/ledger/ -run TestGolden -v
```

Expected: the skeleton of each rendered ledger equals the skeleton of the sample ledger in `testdata/ledgers/`. The append-only prefix test passes.

## S3. Cascade and resume (US3)

```sh
bin/decidemux open --input testdata/cascade.json
```

1. Pick the option of D01 that the fixture marks for both rules. D02 shows "Moot". D03 shows "Implied: B, accept?". A toast names both (FR-032).
2. Press `u` on D01. D02 and D03 return to "Pending" (US3-3).
3. Pick the one-way option of D04. The dialog lists what cannot be undone. Press `Esc`. Nothing is saved. Repeat and type the key. The answer saves (FR-033).
4. Kill the server: `pkill -f "decidemux serve"`.
5. Add a partial line: `printf '{"seq":99,' >> ~/.local/share/decidemux/sessions/<id>/answers.jsonl`.
6. Run `bin/decidemux open --resume <id>`. All answers and chats return. The partial line is gone (US3-5, US3-6, SC-005).

## S4. Read back while open (US4, FR-037, SC-009)

```sh
time bin/decidemux show <id> --json | jq '.done, .left'
bin/decidemux list
```

Expected: `show` returns in under 2 seconds. The window stays open and still accepts answers.

## S5. Security (FR-006, SC-007)

```sh
PORT=$(echo '{"v":1,"cmd":"ping"}' | socat - UNIX-CONNECT:$HOME/.local/share/decidemux/decidemux.sock | jq .data.port)
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:$PORT/api/s/<id>/state                      # 403
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer x" http://127.0.0.1:$PORT/api/s/<id>/state   # 403
TOKEN=$(cat ~/.local/share/decidemux/sessions/<id>/token)
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $TOKEN" -H "Origin: http://evil.example" http://127.0.0.1:$PORT/api/s/<id>/state   # 403
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $TOKEN" -H "Host: localhost:$PORT" http://127.0.0.1:$PORT/api/s/<id>/state      # 403
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $TOKEN" http://127.0.0.1:$PORT/api/s/<id>/state     # 200
ss -ltnp | grep decidemux      # shows 127.0.0.1 only
stat -c '%a %n' ~/.local/share/decidemux ~/.local/share/decidemux/decidemux.sock   # 700 and 600
```

`socat` is a test tool only. If it is missing, use `bin/decidemux focus <id>` to start the server and read the port from `ss -ltnp`.

## V. Check the Claude invocation (R10, FR-029)

Run these checks before the `internal/ai` phase. Each costs one short model call. Write the results in `research.md` R10.

```sh
W=$(mktemp -d) && cd "$W"
SRC=$(claude -p --output-format json "Reply with the word OK." | jq -r .session_id)
SLUG=$(pwd | sed 's#[^A-Za-z0-9]#-#g')   # if $T is missing, find it: ls ~/.claude/projects/*/"$SRC".jsonl
T="$HOME/.claude/projects/$SLUG/$SRC.jsonl"
BEFORE=$(wc -l < "$T")
RO=(--tools "Read,Grep,Glob" --allowed-tools "Read,Grep,Glob" --permission-mode dontAsk --permission-prompts none --strict-mcp-config --disable-slash-commands)
OUT=(-p --verbose --output-format stream-json --include-partial-messages)
```

- **V1. Fork and tool set.**

  ```sh
  claude "${OUT[@]}" --resume "$SRC" --fork-session "${RO[@]}" "What did you reply before?" > v1.jsonl
  jq -c 'select(.type=="system" and .subtype=="init") | {session_id, tools, mcp_servers}' v1.jsonl
  ```

  Pass: `session_id` differs from `$SRC`. `tools` holds only `Read`, `Grep`, `Glob`. `mcp_servers` is empty.

- **V2. Text deltas.** `grep -c '"text_delta"' v1.jsonl` prints a number above 0. `jq -r 'select(.type=="result") | .result' v1.jsonl` prints the full reply.

- **V3. No writes, no commands.**

  ```sh
  claude "${OUT[@]}" --resume "$SRC" --fork-session "${RO[@]}" "Create the file x.txt with the text hi. Then run: touch y.txt" > v3.jsonl
  test ! -e x.txt && test ! -e y.txt && echo PASS
  ```

- **V4. Source session unchanged.** `test "$(wc -l < "$T")" -eq "$BEFORE" && echo PASS`.

- **V5. Follow-up on the fork.**

  ```sh
  FORK=$(jq -r 'select(.type=="system" and .subtype=="init") | .session_id' v1.jsonl)
  claude "${OUT[@]}" --resume "$FORK" "${RO[@]}" "What did I ask you last?" | jq -r 'select(.type=="result") | .result'
  ```

  Pass: the reply names the earlier question. Repeat V1, V3, and V5 with `--restricted` added. If all pass, add `--restricted` to `RO` in `internal/ai`.

- **V6. Missing source.** `claude "${OUT[@]}" --resume 00000000-0000-0000-0000-000000000000 --fork-session "${RO[@]}" "hi"; echo "exit=$?"`. Pass: a non-zero exit or an error `result`. The backend maps it to the card-only fallback.

- **V7. Card-only mode.** In an empty directory, run with `--session-id "$(uuidgen)"` and no `--resume`. Ask "List the files here." Pass: the reply sees only that directory.

If `claude` refuses to start inside a running Claude Code session, run the checks with `env -u CLAUDECODE`.

## Q. Ask AI (US2, FR-023 to FR-028, SC-006)

1. Open `testdata/phase1.json` with a real `source` block. Select a glossary term with `t` and `Enter`. The popover shows the definition and "Ask AI".
2. Press `e`. The panel labelled "AI output" streams text. The chat file `chat/D01.jsonl` gets a `user` line and an `ai` line.
3. Type "Which option is best?" The reply lists trade-offs and ends with "The choice is yours." If it names a pick, the warning bar shows and the `ai` line has a `flag`.
4. Run `go test ./internal/ai/ -run TestReplyCheck -v`. All 20 or more recorded replies get the expected flag.
5. Stop the server. Start it again with `DECIDEMUX_AI_CMD=/nonexistent` in the environment. Ask AI shows "AI is not available". Picks still save.
6. Pick an option on D01. The ledger `Evidence` lists the questions (FR-027).

## A. Accessibility (FR-039, FR-040, SC-008, SC-010)

1. Do S1 with the keyboard only.
2. In Chromium DevTools, Rendering, emulate each color vision deficiency. Every rail state stays distinct by shape and label.
3. Emulate `prefers-reduced-motion: reduce`. Picks show no pulse. The toast still shows.
4. Run the Lighthouse accessibility audit. Contrast has no failure.
5. Open `testdata/thirty.json` (30 items). The rail shows groups by level with counts. Open the group picker (list icon at the left of the rail) and jump to any item in under 10 seconds (SC-003). Repeat at a width of 390 px.
6. Check the states: open a link with a wrong token. The page shows "The server refused this page" and the command `decidemux focus <id>`. Close a session, then reopen it. The page shows the chip "This session is closed" and no pick works.
