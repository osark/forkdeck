# Quickstart and checks: Forkdeck

Run all commands from the repository root. Use a test data directory, so real sessions stay safe:

```sh
. ~/.cargo/env
export FORKDECK_DATA_DIR=$(mktemp -d)
```

## Prerequisites

- rustup with stable Rust and `wasm32-unknown-unknown`, and Trunk
- `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`, `libsoup-3.0-dev`
- Go 1.22 for `make parity`, and Node 24 for `make go-test`, until the last phase of tasks.md

## 1. Build and test (SC-001, SC-002)

```sh
make test      # no warning, all tests pass
make parity    # 0 differences
make lines     # total under 12,000
```

## 2. Native window (US1, FR-005 to FR-008)

| Step | Expected result |
|---|---|
| `target/release/forkdeck open --input testdata/phase1.json` | A native window opens. The command returns in about 1 second and prints the ID. |
| Cover the window, then `forkdeck focus <id>` | The window comes to the front. |
| `forkdeck open --resume <id>` | The same window comes to the front. No second window opens. |
| Close the window, then `forkdeck focus <id>` | The window opens again. |
| `GDK_BACKEND=x11 DISPLAY=:99 forkdeck open --input testdata/minimal.json` | A browser tab opens. The output holds `no native window`. |
| `--window tab`, `--window none` | A tab opens. Only the URL prints. |
| `ps aux \| grep "forkdeck window"` | The token is not in the arguments. |

## 3. Walk (SC-004, SC-005)

Do S1 to S5, Q, and A of the [001 quickstart](../001-decidemux/quickstart.md) with `forkdeck`, in the native window.
Also check in the native window: both themes, the copy buttons, the dialogs, and each key of 001 `contracts/ui.md`.

## 4. Desktop icon (US3)

| Step | Expected result |
|---|---|
| `forkdeck app` with two sessions | The newest session opens. |
| `FORKDECK_DATA_DIR=$(mktemp -d) forkdeck app` | A window says that no session exists. Exit code `3`. |

## 5. Package and install (US2, SC-003)

```sh
unset FORKDECK_DATA_DIR
old=~/.local/share/decidemux/sessions
find $old -type f -exec sha256sum {} + | sort > /tmp/before
make install
find $old -type f -exec sha256sum {} + | sort | diff /tmp/before - && echo unchanged
diff <(decidemux list) <(forkdeck list) && echo "same sessions"
make install   # a second install changes no session
```

Do not use the old app between the two `find` commands. Then select the Forkdeck icon in the application list.

## 6. No network

Make a new test data directory, so no server outside answers. Then run `export FORKDECK_DATA_DIR=$(mktemp -d)` and `unshare -rn sh -c 'ip link set lo up; forkdeck open --input testdata/minimal.json --window none'`. The URL prints, and the server answers in that shell.
