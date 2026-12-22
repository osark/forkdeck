# Forkdeck

Forkdeck opens a long list of decisions in a local window. You answer them one at a time.
It replaces an earlier Go app, `decidemux`. The specification is in `specs/002-rust-rebuild/`.

## Build prerequisites

1. Install rustup. `rust-toolchain.toml` pins the Rust version and the `wasm32-unknown-unknown` target.
2. Install the system libraries:

   ```sh
   sudo apt install build-essential libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libsoup-3.0-dev
   ```

3. Install Trunk:

   ```sh
   cargo install trunk --version 0.22.3 --locked
   ```

The first build downloads the crates and one `wasm-bindgen` tool.
After that, `make build OFFLINE=1` works with no network.

## Make targets

| Target | Result |
|---|---|
| `make build` | Builds the UI and `target/release/forkdeck`. |
| `make test` | Checks the format, runs Clippy with no warnings allowed, and runs the tests. |
| `make package` | Writes the bundle to `dist/forkdeck/`. |
| `make install` | Builds the bundle and installs it for your user. |
| `make lines` | Counts the production lines. |
| `make clean` | Deletes `target/`, `crates/ui/dist/`, and `dist/`. |

## Install

Run `make install`. It needs no administrator rights.

The install writes these items:

- The app in `~/.local/lib/forkdeck/`
- The command `~/.local/bin/forkdeck`
- A desktop entry and an icon in `~/.local/share/`
- The skill file `~/.claude/skills/forkdeck/SKILL.md`

The install also copies the old sessions from `~/.local/share/decidemux` to `~/.local/share/forkdeck`.
It does not change the old directory.
To install in a different place, set `FORKDECK_INSTALL_PREFIX`.

Make sure that `~/.local/bin` is on your `PATH`.

## How to use

### Forkdeck

In Claude Code, say "forkdeck" when a session has many open decisions. The `forkdeck` skill opens them in a window.
To open the newest session again, run `forkdeck app` or use the desktop icon.

### Skills

`skills/` holds two optional Claude Code skills:

- `decision-walkthrough` takes you through a long list of decisions, one item at a time. It records each answer in a ledger.
  To start it, say "walk me through the decisions".
- `interview-me` interviews you and writes an enhanced prompt. It uses the Forkdeck window, or chat if Forkdeck is not installed.
  To start it, say "interview me".

To install them for your user, run these commands from the repo root:

```sh
mkdir -p ~/.claude/skills
cp -r skills/decision-walkthrough skills/interview-me ~/.claude/skills/
```

CAUTION: If a skill with the same name exists, this command overwrites its files. Keep a copy of your changes first.

## Remove the old decidemux install

Do these steps only after you complete a session in Forkdeck and accept the result.

1. Make sure that no other skill calls `decidemux`:

   ```sh
   grep -rl decidemux ~/.claude/skills
   ```

2. If another skill calls `decidemux`, change it to call `forkdeck`.
3. Stop the old server:

   ```sh
   pkill -f "decidemux serve"
   ```

4. Delete the old command and the old skill:

   ```sh
   rm ~/.local/bin/decidemux
   rm -r ~/.claude/skills/decidemux
   ```

CAUTION: Delete the old sessions only if `forkdeck list` shows each of them. You cannot get them back.

5. Optional: delete the old sessions.

   ```sh
   rm -r ~/.local/share/decidemux
   ```

## Data

Forkdeck keeps the sessions in `~/.local/share/forkdeck`. To use a different directory, set `FORKDECK_DATA_DIR`.

## License

Forkdeck uses the Apache License 2.0. See `LICENSE`.

