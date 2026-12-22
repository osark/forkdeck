# Decision ledger: Audit log decisions

- Input: plan.md
- Started: DATE
- Ticket: none
- Mode: triage

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Choose where the audit log lives | decision | T3 | claude-proposed | plan.md:42; spec.md:118 | decided |
| D02 | Choose how long to keep it | decision | T3 | claude-proposed | plan.md:42; spec.md:118 | decided |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Choose where the audit log lives

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Local file
- Verbatim: "first pick"
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: chosen. Write one file on each host.
  - B. Managed database: rejected. Write rows to the shared database.
  - C. Event stream: rejected. Publish each entry to the stream.
  - D. Drop the log: rejected. Keep no audit log at all.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Choose how long to keep it

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: not chosen. Write one file on each host.
  - B. Managed database: not chosen. Write rows to the shared database.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: the release

### D01: Choose where the audit log lives

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: not chosen. Write one file on each host.
  - B. Managed database: not chosen. Write rows to the shared database.
  - C. Event stream: not chosen. Publish each entry to the stream.
  - D. Drop the log: not chosen. Keep no audit log at all.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 1)

### D01: Choose where the audit log lives

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Managed database
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: rejected. Write one file on each host.
  - B. Managed database: chosen. Write rows to the shared database.
  - C. Event stream: rejected. Publish each entry to the stream.
  - D. Drop the log: rejected. Keep no audit log at all.
- Reversibility: costly
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Choose how long to keep it

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: not chosen. Write one file on each host.
  - B. Managed database: not chosen. Write rows to the shared database.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D02 (entry 2)

### D02: Choose how long to keep it

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Local file
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: chosen. Write one file on each host.
  - B. Managed database: rejected. Write rows to the shared database.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D01: Choose where the audit log lives

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: not chosen. Write one file on each host.
  - B. Managed database: not chosen. Write rows to the shared database.
  - C. Event stream: not chosen. Publish each entry to the stream.
  - D. Drop the log: not chosen. Keep no audit log at all.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 4)

### D01: Choose where the audit log lives

- Decided: DATE TIME by the user
- Status: decided
- Answer: D. Drop the log
- Verbatim: none
- Statement: "The service needs one place to keep the audit log for each request."
- Sources: plan.md:42; spec.md:118
- Evidence: Load was measured on 3 runs. The disk cost is estimated.
- Options considered:
  - A. Local file: rejected. Write one file on each host.
  - B. Managed database: rejected. Write rows to the shared database.
  - C. Event stream: rejected. Publish each entry to the stream.
  - D. Drop the log: chosen. Keep no audit log at all.
- Reversibility: one-way
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

## Handoff

- Recorded: DATE TIME by the user
- Next step: apply
- Re-scan: Run the full conflict scan on this ledger before you apply it.
