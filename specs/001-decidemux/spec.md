# Feature Specification: decidemux

**Feature Branch**: none (work stays on `master`; no branch hook is installed)

**Created**: 2026-12-21

**Status**: Finished (accepted by the user, 2026-12-21)

**Input**: User description: "A local app that shows a list of decisions from an AI session to the user, one at a time, and records the answers. A skill or command launches it with one unique session. It is a small local app for decisions."

## Summary

An AI session often ends with a long list of decisions for the user. Today the `decision-walkthrough` skill walks the user through them in chat. Chat cuts option text, hides the full list, and has no place for a side question.

decidemux is a small local app. It shows the list as one status rail and one decision card at a time. It records each answer in a ledger file. The skill stays the brain. The app shows the list, collects answers, and applies the rules that the input declares.

## Clarifications

### Session 2026-12-21

- Q: Which machines and users can reach a session? -> A: Local machine only, through the loopback address, with a per-session secret and an origin check. (Constitution III)
- Q: How does the rail stay readable at scale? -> A: It groups items by dependency level above 24 items, and uses shape plus label for each state. (Plan, UI)
- Q: How does undo work? -> A: Undo adds a superseding entry. It never edits an old entry. (Constitution I)
- Q: Does the app run the full conflict scan? -> A: No. The agent runs it. The app applies only the declared `depends_on` and `implies` rules. (Constitution II)
- Q: Does the open command wait for the user? -> A: No. It returns at once with the session ID, and a later command reads the answers. (Plan, Design)

### Session 2026-12-21 (user)

- Q: How does the app make sure the AI never recommends an option (FR-026)? -> A: The AI is told not to recommend. The app checks each reply. If a reply picks or ranks an option, the app shows a visible warning on it. The reply stays saved in the chat file with a flag.
- Q: What can the AI backend do (FR-029)? -> A: It resumes a forked copy of the source session and uses read tools only. It cannot edit files or run shell commands. The source session stays unchanged. With no source session, it sees only the decision card. It sits behind one interface.
- Q: What does "Re-scan" do at close (FR-035)? -> A: It writes a handoff note in the ledger and starts no agent. The agent runs the full conflict scan when it reads the answers back.
- UI follows Material Design 3, hand-built, no UI library.
- Q: Which window mode does the app use (FR-006a)? -> A: An app-style window when a Chromium-based browser exists. Otherwise a normal browser tab. The user can choose with an option on `open`.

### Session 2026-12-21 (analyze)

- Q: What does SC-006 count? -> A: Only replies that the check can detect. Quiet advice with no option keyword is a known miss (plan.md Risk 1, research.md R11). The 0-unflagged target stays for detectable picks and ranks.
- Q: Which fields does FR-003 list? -> A: It adds `origin`, `why`, and `status`, to match data-model.md.
- Q: What is the item limit? -> A: 60 items for each session, to match plan.md.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Walk a decision list and get a ledger (Priority: P1)

The user opens a session from an input file. A status rail at the top shows every decision and its state. The user sees one decision card at a time. Each card shows the source, the evidence, and a table that compares the options. The user picks an option, defers the item, or undoes an earlier answer. The app writes a ledger in the existing ledger layout.

**Why this priority**: This is the whole value. Without it there is no app. It also fixes the three chat problems: cut text, no overview, and no way to see the whole list.

**Independent Test**: Open a session from the 10-item fixture from a sample ledger. Answer all items. Compare the ledger with the layout in `ledger-template.md`.

**Acceptance Scenarios**:

1. **Given** a valid input file with 10 decisions, **When** the user opens a session, **Then** the app prints a unique session ID at once, shows the rail with 10 pending items, and shows the first card.
2. **Given** a card with three options, **When** the user views it, **Then** one table lists all options side by side. Each option has the same rows, a short summary, and a reversibility label (easy, costly, or one-way).
3. **Given** a card, **When** the user picks an option, **Then** the app saves the answer, adds a log entry to the ledger before it shows the next card, and marks the rail item as decided.
4. **Given** a card, **When** the user defers the item, **Then** the rail marks it as deferred and the ledger records the owner and what the item blocks.
5. **Given** a decided item, **When** the user undoes it, **Then** the app adds a new entry that supersedes the old one. It never edits the old entry. The item returns to pending.
6. **Given** a session in progress, **When** the user looks at the rail, **Then** the rail shows the count of decided and pending items. It shows each state with a shape and a label, not with color alone.
7. **Given** any card, **When** the user presses a key, **Then** a key exists for pick, defer, undo, move, and help. The user needs no mouse.
8. **Given** all items are resolved, **When** the user reaches the close screen, **Then** the screen shows a recap table of each item, its answer, and its status. It lists deferred items with owner and what they block.

---

### User Story 2 - Ask the AI about a term or a decision (Priority: P2)

A decision card can list glossary terms. The user selects a term to read its definition. The user can ask the AI about a term or about the whole decision. Quick questions, free text, and a request for more detail are available. The AI explains. It never recommends an option. The app saves the chat as evidence.

**Why this priority**: It removes the need to leave the flow to ask a side question. It is useful only after the core flow works.

**Independent Test**: Open the 10-item fixture. Select one glossary term. Ask one quick question and one free-text question. Check that the answers show in a separate labelled panel and that the ledger lists the questions.

**Acceptance Scenarios**:

1. **Given** a card with glossary terms, **When** the user views the statement, **Then** each term is marked. Selecting it shows the definition and an "Ask AI" action.
2. **Given** a card, **When** the user picks a quick question such as "Explain simply" or "What breaks?", **Then** the answer appears in a panel labelled as AI output. The panel is apart from the options.
3. **Given** a card, **When** the user types a free-text question, **Then** the AI answers about that decision.
4. **Given** the user asks "Which option is best?", **When** the AI answers, **Then** the answer explains trade-offs and does not name a preferred option.
5. **Given** the user asked questions on a card, **When** the user decides, **Then** every question and answer is saved with that decision as evidence and appears in the ledger.
6. **Given** a decision has no glossary, **When** the user views the card, **Then** the card shows no glossary controls, and the Ask AI panel still works.

---

### User Story 3 - Cascade, lock-in, and resume (Priority: P3)

The input can declare that one decision depends on another (`depends_on`) or that one option implies another decision (`implies`). When the user picks an option, the app applies these rules and marks other items as moot or implied. For a one-way option, the user must confirm before the answer is saved. If the app closes or crashes, the user can resume the same session.

**Why this priority**: These features make long lists safe and fast. The core flow works without them.

**Independent Test**: Use a fixture with one `depends_on` link and one `implies` link. Pick the option that triggers both. Kill the app. Reopen the session. Check that all answers and states return.

**Acceptance Scenarios**:

1. **Given** item B depends on item A, **When** the user picks the option of A that makes B irrelevant, **Then** B shows as moot and a message names what changed.
2. **Given** an option implies item C, **When** the user picks that option, **Then** C shows as implied and waits for the user to accept or reject it, singly or in one batch at close.
3. **Given** the user undoes the answer that caused a moot or implied state, **When** the undo completes, **Then** the affected items return to their earlier states.
4. **Given** an option has reversibility one-way, **When** the user picks it, **Then** the app lists what cannot be undone and asks for explicit confirmation. The answer is not saved until the user confirms.
5. **Given** a session was closed or the app crashed, **When** the user opens the same session again, **Then** all answers, states, and saved chats return. No answer is lost.
6. **Given** a crash happened during a write, **When** the user resumes, **Then** the session loads without a corrupt entry, and the user sees the last complete state.

---

### User Story 4 - Read the answers back and hand a list from a skill (Priority: P4)

A command prints the answers and status of a session, in a readable form and in a machine-readable form. A skill hands a decision list to the app and, when the user says they are done, reads the result back. The command that opens a session returns at once, so a long wait does not block the AI session.

**Why this priority**: It connects the app to the AI session. It is useful only after the app works on its own.

**Independent Test**: From a skill, open a session. Answer two items in the app. Run the read-back command while the app is still open. Check that it returns the two answers and the pending items.

**Acceptance Scenarios**:

1. **Given** an open session, **When** the user runs the read-back command, **Then** it prints each item with its answer and status. A machine-readable form is available.
2. **Given** the app is still open, **When** the read-back command runs, **Then** it succeeds and does not close the session.
3. **Given** the user runs the list command, **When** sessions exist, **Then** it shows each session ID, title, and counts by state.
4. **Given** the user runs the skill command, **When** it finishes, **Then** it prints the instructions an agent needs to build an input file, open a session, and read the result.
5. **Given** a skill hands a list to the app, **When** the user finishes the session, **Then** the skill can read the final ledger and the answers.

---

### Edge Cases

- **30 or more items**: The rail must stay readable. Above a set count it groups items by dependency level and shows counts per group. Shape and label still show state. Opening 30 items must not slow the UI.
- **No source session for the AI**: If the input names no source session, or the session is gone, Ask AI uses the decision card alone. The panel says so. Ask AI must not fail the session. The backend never edits files or runs commands, with or without a source session.
- **Two sessions at once**: Each session has its own ID, files, and ledger. Answers in one session never change another. The user can switch between them. A second `open` never overwrites the first.
- **Input fails validation**: The `open` command rejects the file before it creates a session. It names each problem with the item ID and the field. It creates no partial session.
- **A second user on the same machine**: Another user account must not read or change the session. The session needs a secret that only the owner holds. A request without the secret is refused.
- **Dependency cycle or unknown ID in `depends_on` or `implies`**: Validation rejects it and names the items.
- **Option text is very long**: The table must show the whole text. It must not cut it to one line.
- **The ledger write fails** (disk full, no permission): The app tells the user and stops. It does not move to the next card with an unsaved answer.
- **The AI backend is not available**: The core flow works. Ask AI shows a clear message. Answers still save.
- **The user closes the page with pending items**: The session stays open. The user can come back to it.
- **Secrets or home paths in the input**: The ledger must not store them. The app removes or masks absolute home paths and warns.
- **No Chromium-based browser found**: The `open` command opens a normal browser tab and says so.
- **A reply picks or ranks an option**: The app shows a warning on that reply. The reply stays in the chat file with a flag.
- **Duplicate item IDs**: Validation rejects the file.

## Requirements *(mandatory)*

### Functional Requirements

**Session and input**

- **FR-001**: The system MUST open a session from an input file and print a unique session ID at once. It must not wait for the user to finish.
- **FR-002**: The system MUST check the input against a published schema before it creates a session. It must report every problem with the item ID and field.
- **FR-003**: The input MUST describe each decision with: ID, title, statement, sources, kind, tier, origin, why, status, dependencies, evidence, glossary terms, and options.
- **FR-004**: Each option MUST carry a label, a summary, blast-radius rows, a reversibility value, an optional recommended flag, and the items it implies.
- **FR-005**: The system MUST keep each session in its own files and never mix sessions.
- **FR-006**: The system MUST refuse any request that lacks the session secret and any request from a foreign origin.
- **FR-006a**: The `open` command MUST open an app-style window (a Chromium-based browser in app mode) when it finds one on the machine. If it finds none, it MUST open a normal browser tab. An option on `open` MUST let the user choose the mode.

**Status rail and card**

- **FR-007**: The system MUST show a status rail with one entry for each decision. Each entry shows its state: decided, current, pending, deferred, moot, or implied.
- **FR-008**: The rail MUST use a distinct shape and a text label for each state. Color alone must not carry meaning.
- **FR-009**: The rail MUST show a counter of decided items and items left.
- **FR-010**: The rail MUST let the user jump to any item. Hovering an item MUST show its title and highlight items it depends on and items that depend on it.
- **FR-011**: When there are more than 24 items, the rail MUST group them and show counts for each group.
- **FR-012**: The card MUST show the source with file and line, the exact statement, why the item exists, and the evidence.
- **FR-013**: The card MUST show all options in one comparison table with the same rows for every option and a reversibility label for each.
- **FR-014**: If an option is marked recommended, the card MUST show the strongest argument against it next to it.

**Answers and ledger**

- **FR-015**: The user MUST be able to pick an option, defer an item, and undo an answer.
- **FR-016**: The system MUST record each answer before it shows the next card.
- **FR-017**: The system MUST write a ledger in the layout of `ledger-template.md`: the title block, the harvest table, and one log entry per answer.
- **FR-018**: Log entries MUST be append-only. A change MUST add a new entry with `Supersedes`, and set the old status to superseded.
- **FR-019**: The system MUST record the date, time, and author of each answer. An implied answer MUST say it was implied and accepted at close.
- **FR-020**: A deferred item MUST record an owner and what it blocks.
- **FR-021**: The ledger MUST NOT contain secrets or absolute home paths.
- **FR-022**: Every action MUST have a keyboard key. The UI MUST show a help list of keys.

**Glossary and Ask AI**

- **FR-023**: A decision MAY list glossary terms. The card MUST mark them and show the definition on selection.
- **FR-024**: The user MUST be able to ask the AI about a term or about a decision with quick questions, free text, and a request for more detail.
- **FR-025**: AI replies MUST show in a panel labelled as AI output, apart from the options.
- **FR-026**: The AI MUST NOT recommend an option. The system MUST instruct the AI so. The system MUST check each reply. If a reply picks or ranks an option, the system MUST show a visible warning on that reply. The reply stays saved in the chat file with a flag.
- **FR-027**: The system MUST save each question and reply with the decision and write them to the ledger as evidence.
- **FR-028**: If no source session is available, the system MUST answer from the card alone and say so.
- **FR-029**: The system MUST start the AI only through one backend interface, so another agent can replace the backend. The backend MUST resume a forked copy of the source session and leave the source session unchanged. It can use only read tools: read files, search file names, and search file contents. It MUST NOT edit files or run shell commands. If no source session exists, the backend sees only the decision card.

**Cascade, lock-in, resume**

- **FR-030**: The system MUST apply `depends_on` and `implies` rules itself, without an AI call, and mark items moot or implied.
- **FR-031**: The system MUST reject cycles and unknown IDs in these rules at validation.
- **FR-032**: The system MUST show what changed after each pick.
- **FR-033**: For a one-way option, the system MUST list what cannot be undone and require explicit confirmation before it saves the answer.
- **FR-034**: The user MUST be able to resume a closed or crashed session with no loss of saved answers or chats.
- **FR-035**: At close, the system MUST offer a batch accept for implied items and the choices for the next step: apply to the source, hand off to an amender, or keep the ledger only. A "Re-scan" action MUST write a handoff note in the ledger. It MUST NOT start an agent. The agent runs the full conflict scan when it reads the answers back.

**Commands and skill**

- **FR-036**: The system MUST provide commands to open a session, show a session (readable and machine-readable), list sessions, focus a session, and print the skill instructions.
- **FR-037**: The show command MUST work while the app is open and MUST NOT close the session.
- **FR-038**: A skill MUST be able to hand a list to the app and read the result with these commands only.

**Interface quality**

- **FR-039**: The UI MUST have a dark and a light theme, a reading width of about 70 characters, and large type.
- **FR-040**: The UI MUST meet WCAG AA contrast and respect the reduced-motion setting.
- **FR-041**: All user-facing text MUST follow the Simple English rules.

### Key Entities

- **Session**: One unique run over one input. It has an ID, a title, a source session reference (optional), a start date, and a set of decisions.
- **Decision**: One item to resolve. It has an ID, title, statement, sources, kind, tier, origin, dependencies, evidence, glossary terms, options, and a state.
- **Option**: One choice for a decision. It has a key, label, summary, blast-radius rows, a reversibility value, a recommended flag, and the items it implies.
- **Answer**: One entry in the log. It has the decision, the chosen option or deferral, the author, the time, the verbatim words, and what it supersedes.
- **Chat entry**: One question or reply tied to a decision. It is evidence for that decision.
- **Ledger**: The one record. It holds the harvest table and the log of answers, in the existing layout.
- **Glossary term**: A word with a definition, tied to one decision.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user can open a 10-item session and start the first decision in under 10 seconds.
- **SC-002**: A user can pick an option on a card, using only the keyboard, in under 5 seconds once they decided.
- **SC-003**: In a test with 30 items, a user can find the state of any item and jump to it within 10 seconds.
- **SC-004**: The ledger from a finished session matches the layout of `ledger-template.md`. A check against two sample ledgers finds no layout difference.
- **SC-005**: After a forced crash in the middle of a session, 100% of saved answers and chats return on resume.
- **SC-006**: Across a test set of at least 20 "which is best" questions, 0 AI replies that the reply check can detect (a pick or a rank of an option) lack a visible warning and a saved flag. Quiet one-sided advice with no option keyword is a known miss (plan.md Risk 1, research.md R11).
- **SC-007**: A request without the session secret, or from a foreign origin, is refused in 100% of test cases.
- **SC-008**: A user who walks the 10-item fixture can say which items are decided, pending, deferred, moot, or implied, with no wrong answer, without opening the ledger.
- **SC-009**: The user can read the answers of an open session with one command in under 2 seconds.
- **SC-010**: In a keyboard-only pass, every action works. In a color-blind simulation, every rail state stays distinct.

## Assumptions

- The user works on one machine. The app is not a shared or remote service.
- A skill or an AI agent builds the input file. The app does not harvest or triage decisions.
- The full conflict scan stays with the agent. The app applies only the declared rules.
- The input file is JSON and follows a published schema. The schema is a plan-stage detail.
- Two sample ledgers (6 items and 10 items) serve as the test fixtures.
- The AI answers are advice for understanding only. They are not decisions.
- An item the input marks as decided by the user is not asked again.
- The target is a few sessions a month and up to 60 items for each session.
- The constitution rules apply: local only, one binary, ledger as the record, and keyboard first.
- Out of scope for v1: remote access, several users in one session, a blind second opinion for one-way items, and edits to the source documents.
