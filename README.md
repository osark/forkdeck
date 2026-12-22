<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="packaging/brand/logo-dark.svg">
    <img alt="Forkdeck" src="packaging/brand/logo-light.svg" width="420">
  </picture>
</p>

# Forkdeck

Forkdeck opens a long list of decisions in a local window. You answer them one at a time.

![The Forkdeck window with 10 decisions. Three have an answer. The open item shows three options and what each one changes.](docs/screenshot.png)

## Install

Forkdeck is one AppImage file for x86-64 Linux. It holds the libraries that Forkdeck uses, so you install no other package.
It needs glibc 2.35 or later (for example, Ubuntu 22.04) and FUSE (`fusermount`). Desktop systems usually have FUSE.

1. Download [Forkdeck-x86_64.AppImage](https://github.com/osark/forkdeck/releases/latest/download/Forkdeck-x86_64.AppImage)
   and [Forkdeck-x86_64.AppImage.sha256](https://github.com/osark/forkdeck/releases/latest/download/Forkdeck-x86_64.AppImage.sha256)
   into the same directory. All versions are on the [releases page](https://github.com/osark/forkdeck/releases).
2. In that directory, check the file. The result must be `OK`.

   ```sh
   sha256sum -c Forkdeck-x86_64.AppImage.sha256
   ```

3. Install Forkdeck for your user:

   ```sh
   chmod +x Forkdeck-x86_64.AppImage
   ./Forkdeck-x86_64.AppImage install
   ```

4. Make sure that `~/.local/bin` is on your `PATH`.

The install needs no administrator rights. It writes these items:

- The app `~/.local/lib/forkdeck/`
- The command `~/.local/bin/forkdeck`
- The desktop entry `~/.local/share/applications/net.arkdev.Forkdeck.desktop`
- The icon `~/.local/share/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg`
- The skill file `~/.claude/skills/forkdeck/SKILL.md`

To install in a different place, set `FORKDECK_INSTALL_PREFIX`.
The "Ask AI" panel is optional. It needs the `claude` command of Claude Code.

### Update

1. Download the new AppImage.
2. Run steps 2 and 3 again.

If Forkdeck then reports another server version, run `pkill -f "forkdeck serve"`.

### Uninstall

```sh
pkill -f "forkdeck serve"
rm -rf ~/.local/lib/forkdeck ~/.claude/skills/forkdeck
rm -f ~/.local/bin/forkdeck \
  ~/.local/share/applications/net.arkdev.Forkdeck.desktop \
  ~/.local/share/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg
```

These commands keep your sessions. To delete them also, delete `~/.local/share/forkdeck`.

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

To build the AppImage, install the Tauri CLI:

```sh
cargo install tauri-cli --version 2.13.1 --locked
```

## Make targets

| Target | Result |
|---|---|
| `make build` | Builds the UI and `target/release/forkdeck`. |
| `make test` | Checks the format, runs Clippy with no warnings allowed, and runs the tests. |
| `make appimage` | Writes `dist/Forkdeck-x86_64.AppImage`. |
| `make install` | Builds the AppImage and installs it for your user. |
| `make lines` | Counts the production lines. |
| `make clean` | Deletes `target/`, `crates/ui/dist/`, and `dist/`. |

## Release

1. Set the version in `Cargo.toml`. Then commit the change.
2. Push a tag with the same version, for example `v0.1.0`.

GitHub Actions then tests the code, builds the AppImage, and publishes the release.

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

## Data

Forkdeck keeps the sessions in `~/.local/share/forkdeck`. To use a different directory, set `FORKDECK_DATA_DIR`.

## Thanks

A shoutout to [draftmux](https://github.com/raine/draftmux) and its main developer, [Raine Virta](https://github.com/raine).
Draftmux inspired Forkdeck: an agent opens a local window, and you work there together.
The Forkdeck commands `open`, `show`, `list`, `focus`, `skill`, and `app` follow the draftmux design.

## License

Forkdeck uses the Apache License 2.0. See `LICENSE`.

