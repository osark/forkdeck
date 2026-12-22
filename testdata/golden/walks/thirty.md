# Decision ledger: Thirty items, four levels

- Input: fixture
- Started: DATE
- Ticket: none
- Mode: triage

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Item D01 | decision | T2 | claude-proposed | fixture | pending |
| D02 | Item D02 | decision | T2 | claude-proposed | fixture | decided |
| D03 | Item D03 | decision | T2 | claude-proposed | fixture | decided |
| D04 | Item D04 | decision | T2 | claude-proposed | fixture | decided |
| D05 | Item D05 | decision | T2 | claude-proposed | fixture | pending |
| D06 | Item D06 | decision | T2 | claude-proposed | fixture | pending |
| D07 | Item D07 | decision | T2 | claude-proposed | fixture | stale |
| D08 | Item D08 | decision | T2 | claude-proposed | fixture | pending |
| D09 | Item D09 | decision | T2 | claude-proposed | fixture | decided |
| D10 | Item D10 | decision | T2 | claude-proposed | fixture | pending |
| D11 | Item D11 | decision | T2 | claude-proposed | fixture | pending |
| D12 | Item D12 | decision | T2 | claude-proposed | fixture | pending |
| D13 | Item D13 | decision | T2 | claude-proposed | fixture | stale |
| D14 | Item D14 | decision | T2 | claude-proposed | fixture | pending |
| D15 | Item D15 | decision | T2 | claude-proposed | fixture | pending |
| D16 | Item D16 | decision | T2 | claude-proposed | fixture | pending |
| D17 | Item D17 | decision | T2 | claude-proposed | fixture | pending |
| D18 | Item D18 | decision | T2 | claude-proposed | fixture | pending |
| D19 | Item D19 | decision | T2 | claude-proposed | fixture | deferred |
| D20 | Item D20 | decision | T2 | claude-proposed | fixture | pending |
| D21 | Item D21 | decision | T2 | claude-proposed | fixture | pending |
| D22 | Item D22 | decision | T2 | claude-proposed | fixture | pending |
| D23 | Item D23 | decision | T2 | claude-proposed | fixture | pending |
| D24 | Item D24 | decision | T2 | claude-proposed | fixture | pending |
| D25 | Item D25 | decision | T2 | claude-proposed | fixture | pending |
| D26 | Item D26 | decision | T2 | claude-proposed | fixture | pending |
| D27 | Item D27 | decision | T2 | claude-proposed | fixture | pending |
| D28 | Item D28 | decision | T2 | claude-proposed | fixture | pending |
| D29 | Item D29 | decision | T2 | claude-proposed | fixture | pending |
| D30 | Item D30 | decision | T2 | claude-proposed | fixture | stale |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Item D01

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. A D01
- Verbatim: "first pick"
- Statement: "Decide item D01."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D01: chosen. Option A.
  - B. B D01: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Item D02

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "Decide item D02."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D02: not chosen. Option A.
  - B. B D02: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: the release

### D01: Item D01

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Decide item D01."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D01: not chosen. Option A.
  - B. B D01: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 1)

### D01: Item D01

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. B D01
- Verbatim: none
- Statement: "Decide item D01."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D01: rejected. Option A.
  - B. B D01: chosen. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Item D02

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Decide item D02."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D02: not chosen. Option A.
  - B. B D02: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D02 (entry 2)

### D02: Item D02

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. A D02
- Verbatim: none
- Statement: "Decide item D02."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D02: chosen. Option A.
  - B. B D02: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D07: Item D07

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. A D07
- Verbatim: none
- Statement: "Decide item D07."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D07: chosen. Option A.
  - B. B D07: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D13: Item D13

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. B D13
- Verbatim: none
- Statement: "Decide item D13."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D13: rejected. Option A.
  - B. B D13: chosen. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D30: Item D30

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. A D30
- Verbatim: none
- Statement: "Decide item D30."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D30: chosen. Option A.
  - B. B D30: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D03: Item D03

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. A D03
- Verbatim: none
- Statement: "Decide item D03."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D03: chosen. Option A.
  - B. B D03: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D09: Item D09

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. A D09
- Verbatim: none
- Statement: "Decide item D09."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D09: chosen. Option A.
  - B. B D09: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D19: Item D19

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "Decide item D19."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D19: not chosen. Option A.
  - B. B D19: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: D27

### D01: Item D01

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Decide item D01."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D01: not chosen. Option A.
  - B. B D01: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D07 stale; D13 stale; D30 stale
- Supersedes: D01 (entry 4)

### D04: Item D04

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. B D04
- Verbatim: none
- Statement: "Decide item D04."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. A D04: rejected. Option A.
  - B. B D04: chosen. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

## Handoff

- Recorded: DATE TIME by the user
- Next step: ledger-only
- Re-scan: Run the full conflict scan on this ledger before you apply it.
