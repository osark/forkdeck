# Package and install contract

The model is the bundle of a sibling app. The bundle tree is in [data-model.md](../data-model.md), Bundle.

## `make package`

1. Builds the UI and the release binary.
2. Writes the tree to `dist/forkdeck/`. It replaces an earlier `dist/forkdeck/`.

`make package` never writes to `bin/`. The installed `decidemux` command links to `bin/decidemux` in this repository (FR-013).

## `install [BUNDLE]`

A Bash script with `set -euo pipefail`. It needs no administrator rights and no network. The default bundle is the directory of the script.

| Variable | Default |
|---|---|
| `FORKDECK_INSTALL_PREFIX` | `~/.local` |
| `XDG_DATA_HOME` | `<prefix>/share` |
| `FORKDECK_DATA_DIR` | `$XDG_DATA_HOME/forkdeck` |
| `DECIDEMUX_DATA_DIR` | `$XDG_DATA_HOME/decidemux` (source of the old sessions, read only) |
| `CLAUDE_CONFIG_DIR` | `~/.claude` |

### Order of work

All checks run before the first change.

1. Check that each path is absolute and has no line break. If not, exit `2`.
2. Check that the bundle is complete. If not, exit `2`.
3. Check with `ldd` that the system has each library of the binary. If not, name the missing ones and exit `2`.
4. Check the owner of each target (table below). If Forkdeck does not own one, name it and exit `1`.
5. Copy the bundle to a stage directory in `<prefix>/lib`. Move the old app aside. Move the new app into place. If this move fails, put the old app back.
6. Write the link, the desktop entry, the icon, and the skill file.
7. Copy the old sessions.
8. Print the installed path, the count of copied sessions, and the damaged ones.

### Targets and owner checks

| Target | Forkdeck owns it if |
|---|---|
| `<prefix>/lib/forkdeck/` | It is a real directory and holds `.forkdeck-bundle` |
| `<prefix>/bin/forkdeck` | It is a link to `<prefix>/lib/forkdeck/bin/forkdeck` |
| `$XDG_DATA_HOME/applications/net.arkdev.Forkdeck.desktop` | It holds the line `X-Forkdeck-Managed=true` |
| `$XDG_DATA_HOME/icons/hicolor/scalable/apps/net.arkdev.Forkdeck.svg` | The desktop entry is owned, or the content equals the bundle file |
| `$CLAUDE_CONFIG_DIR/skills/forkdeck/SKILL.md` | It holds the line `<!-- forkdeck-managed -->` |

A target that does not exist passes the check.

### Copy of the old sessions

1. If the old `sessions/` directory does not exist, skip this part. The install succeeds.
2. For each old session directory, skip it if the same ID exists in the new data directory.
3. Copy it to `sessions/.import-<id>`, then rename it to `sessions/<id>`. Keep modes and times.
4. Run `forkdeck show <id>` on the copy. If it fails, keep the copy and name the session as damaged. Continue.
5. Never write to the old directory. A copy error for one session names it and continues. The exit code stays `0`.

A stopped install leaves only `.import-*` directories. The next install deletes them. `forkdeck list` ignores names that start with a dot.

## Desktop entry

`Exec="<prefix>/lib/forkdeck/bin/forkdeck" app`, `Icon=net.arkdev.Forkdeck`, `Terminal=false`.
`StartupWMClass` must equal the class of the real window. Read it with `xprop WM_CLASS`.

## Tests

`crates/forkdeck/tests/install.rs` runs the real script with a temporary home and a fake bundle. It covers each row of the owner table, a second install, a damaged session, a missing old directory, and a hash of the old directory before and after.
