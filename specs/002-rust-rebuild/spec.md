# Feature Specification: Forkdeck rebuild

**Feature Branch**: `002-rust-rebuild`

**Created**: 2026-12-22

**Status**: Draft

**Input**: User description: "Rebuild and package the app as Forkdeck, with a native window, at exact parity with the current app."

## Baseline

The base behavior is `specs/001-decidemux` (`spec.md` and `contracts/`) plus the current code.
Forkdeck MUST keep parity with that baseline: every command, window mode, screen, key, rule, limit, and file format.
This spec lists only the differences. If the current code and `specs/001-decidemux` disagree, the current code wins.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Walk a list in Forkdeck (Priority: P1)

The user and the agent use `forkdeck` in place of `decidemux`. The `app` window mode opens a native desktop window.

**Why this priority**: It is the product. Nothing else has value without it.

**Independent Test**: Open the 10-item fixture with `forkdeck open`, walk it in the window, and compare the ledger with the one from the current app.

**Acceptance Scenarios**:

1. **Given** a valid input file and a desktop, **When** the agent runs `forkdeck open --input <file>`, **Then** a native window shows the session and the command returns at once.
2. **Given** the native window cannot open, **When** the user opens a session in `app` mode, **Then** a browser tab opens and the output says so.
3. **Given** `--window tab` or `--window none`, **When** the user opens a session, **Then** the behavior matches the baseline.
4. **Given** the same input and the same answers, **When** both apps write a ledger, **Then** the two ledgers are identical byte for byte.

---

### User Story 2 - Install Forkdeck and keep old sessions (Priority: P2)

The user runs the install script of one bundle. The old sessions appear in Forkdeck.

**Why this priority**: The user needs an installed app and must lose no record.

**Independent Test**: Install the bundle on an account that has old sessions. Run `forkdeck list` and compare it with `decidemux list`.

**Acceptance Scenarios**:

1. **Given** a packaged bundle, **When** the user runs its `install` script, **Then** the `forkdeck` command and a desktop icon exist for that user, without administrator rights.
2. **Given** old sessions, **When** the install finishes, **Then** Forkdeck lists all of them and the old app and its data are unchanged.
3. **Given** an earlier Forkdeck install, **When** the user installs again, **Then** the app is replaced and no session changes.
4. **Given** a file at an install path that Forkdeck does not own, **When** the script runs, **Then** it stops with a message and replaces nothing.

---

### User Story 3 - Start from the desktop icon (Priority: P3)

The user selects the Forkdeck icon and returns to the newest session.

**Why this priority**: It is a shortcut. The command line already works without it.

**Independent Test**: Run `forkdeck app` with two sessions, then with none.

**Acceptance Scenarios**:

1. **Given** one or more sessions, **When** the user runs `forkdeck app` or selects the icon, **Then** the newest session opens.
2. **Given** no session, **When** the user runs `forkdeck app` or selects the icon, **Then** the app says that no session exists. The user can read this without a terminal.

### Edge Cases

- A second install MUST NOT overwrite a session that already exists in the Forkdeck data directory.
- One damaged old session MUST NOT stop the install. The script names it.
- No old data directory exists: the install succeeds.
- A browser tab fallback also fails: the command reports the failure as the baseline does.

## Requirements *(mandatory)*

### Functional Requirements

**Name**

- **FR-001**: The product and command MUST be named Forkdeck (`forkdeck`). All user-facing text MUST use this name.
- **FR-002**: The agent skill MUST be named `forkdeck` and MUST be available after install. `forkdeck skill` MUST print its instructions.
- **FR-003**: Every `DECIDEMUX_*` variable MUST become `FORKDECK_*` with the same meaning.
- **FR-004**: The data directory MUST be `~/.local/share/forkdeck`.

**Window and commands**

- **FR-005**: The `app` window mode MUST open a native desktop window. No Chromium-based browser is necessary for it.
- **FR-006**: If the native window cannot open, `app` mode MUST open a browser tab. `tab` and `none` MUST stay.
- **FR-007**: A new `forkdeck app` command MUST open the newest session, open or closed. If none exists, it MUST say so.
- **FR-008**: `forkdeck focus` MUST bring an open native window to the front.

**Package and install**

- **FR-009**: The package MUST be one bundle with the program, an icon, a desktop entry, an `install` script, and an ownership marker, like the sibling app a sibling app.
- **FR-010**: The script MUST install to `~/.local/lib/forkdeck` and link `~/.local/bin/forkdeck`.
- **FR-011**: The script MUST replace only files that Forkdeck owns.
- **FR-012**: The desktop entry MUST run `forkdeck app`.
- **FR-013**: The script MUST copy old sessions to the new data directory. It MUST NOT delete or change the old app or its data.

**Compatibility and cleanup**

- **FR-014**: Forkdeck MUST read old session files and ledgers, including to resume and continue them.
- **FR-015**: For identical input, the ledger bytes MUST be identical to the current app.
- **FR-016**: The old implementation's source files and build files MUST be deleted, but only after the new version passes the checks in this spec and the user accepts it (SC-005).

### Key Entities

- **Bundle**: the packaged tree that the install script copies. It carries the ownership marker.
- **Session**: unchanged from the baseline, except for its location.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All baseline tests, carried over to Forkdeck, pass with no build or lint warnings.
- **SC-002**: On every fixture, the ledger differs from the current app's ledger by 0 bytes. Dates and times are held equal for the check.
- **SC-003**: After install, 100% of old sessions appear in `forkdeck list`, and 0 old files are changed.
- **SC-004**: The success criteria SC-001 to SC-010 of `specs/001-decidemux` still pass.
- **SC-005**: The user walks one session in the installed app and accepts it.

## Assumptions

- The target is this user's Linux desktop. Other platforms are out of scope.
- The bundle may use desktop libraries that are already on the system. It does not need to be fully self-contained.
- "Newest" follows the order of `forkdeck list`.
- The repository folder keeps its name.
- The old `decidemux` install and skill stay until the user removes them.
- The project constitution must be amended at the plan stage (rules III, IV, VII and the toolchain constraints).
