# Decision ledger: Test session

- Input: plan.md
- Started: DATE
- Ticket: none
- Mode: triage

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Decision D01 | decision | T1 | claude-proposed | plan.md:10 | decided |
| D02 | Decision D02 | decision | T1 | claude-proposed | plan.md:10 | decided |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Decision D01

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Option A
- Verbatim: "first pick"
- Statement: "Use the cache layer for reads."
- Sources: plan.md:10
- Evidence: none
- Options considered:
  - A. Option A: chosen. Summary of option A.
  - B. Option B: rejected. Summary of option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Decision D02

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "Use the cache layer for reads."
- Sources: plan.md:10
- Evidence: none
- Options considered:
  - A. Option A: not chosen. Summary of option A.
  - B. Option B: not chosen. Summary of option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: the release

### D01: Decision D01

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Use the cache layer for reads."
- Sources: plan.md:10
- Evidence: none
- Options considered:
  - A. Option A: not chosen. Summary of option A.
  - B. Option B: not chosen. Summary of option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 1)

### D01: Decision D01

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Option B
- Verbatim: none
- Statement: "Use the cache layer for reads."
- Sources: plan.md:10
- Evidence: none
- Options considered:
  - A. Option A: rejected. Summary of option A.
  - B. Option B: chosen. Summary of option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Decision D02

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Use the cache layer for reads."
- Sources: plan.md:10
- Evidence: none
- Options considered:
  - A. Option A: not chosen. Summary of option A.
  - B. Option B: not chosen. Summary of option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D02 (entry 2)

### D02: Decision D02

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Option A
- Verbatim: none
- Statement: "Use the cache layer for reads."
- Sources: plan.md:10
- Evidence: none
- Options considered:
  - A. Option A: chosen. Summary of option A.
  - B. Option B: rejected. Summary of option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

## Handoff

- Recorded: DATE TIME by the user
- Next step: ledger-only
- Re-scan: not requested
