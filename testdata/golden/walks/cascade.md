# Decision ledger: Cascade fixture

- Input: fixture
- Started: DATE
- Ticket: none
- Mode: triage

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Root choice | decision | T1 | user-decided | fixture | decided |
| D02 | Needs root A | decision | T1 | claude-proposed | fixture | stale |
| D03 | Implied target | decision | T2 | claude-proposed | fixture | decided |
| D04 | One-way item | decision | T3 | claude-proposed | fixture | decided |
| D05 | Moot spreads | decision | T2 | claude-proposed | fixture | stale |
| D06 | Plain dependent | decision | T2 | claude-proposed | fixture | deferred |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Root choice

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Root A
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: chosen. A implies D03 option B.
  - B. Root B: rejected. B implies D03 option A.
  - C. Root C: rejected. C makes D02 irrelevant.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D03 implied (B)
- Supersedes: none

### D03: Implied target

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (implied answer from D01 rejected)
- Verbatim: none
- Statement: "This item receives implications."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Three A: not chosen. Option A.
  - B. Three B: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D01: Root choice

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: not chosen. A implies D03 option B.
  - B. Root B: not chosen. B implies D03 option A.
  - C. Root C: not chosen. C makes D02 irrelevant.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 1)

### D01: Root choice

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Root B
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: rejected. A implies D03 option B.
  - B. Root B: chosen. B implies D03 option A.
  - C. Root C: rejected. C makes D02 irrelevant.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D02 moot; D03 implied (A); D05 moot
- Supersedes: none

### D03: Implied target

- Decided: DATE TIME by the user (implied by D01, accepted at close)
- Status: decided
- Answer: A. Three A
- Verbatim: none
- Statement: "This item receives implications."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Three A: chosen. Option A.
  - B. Three B: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D03: Implied target

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "This item receives implications."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Three A: not chosen. Option A.
  - B. Three B: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D03 (entry 5)

### D01: Root choice

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: not chosen. A implies D03 option B.
  - B. Root B: not chosen. B implies D03 option A.
  - C. Root C: not chosen. C makes D02 irrelevant.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D02 pending; D03 pending; D05 pending
- Supersedes: D01 (entry 4)

### D01: Root choice

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Root A
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: chosen. A implies D03 option B.
  - B. Root B: rejected. B implies D03 option A.
  - C. Root C: rejected. C makes D02 irrelevant.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D03 implied (B)
- Supersedes: none

### D02: Needs root A

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Two A
- Verbatim: none
- Statement: "This item only matters if D01 is A."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Two A: chosen. A implies D03 option A.
  - B. Two B: rejected. B has no effect.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D03 conflict
- Supersedes: none

### D03: Implied target

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Three A
- Verbatim: none
- Statement: "This item receives implications."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Three A: chosen. Option A.
  - B. Three B: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D04: One-way item

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Drop the table
- Verbatim: none
- Statement: "Drop the old table."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Keep the table: rejected. Keep it.
  - B. Drop the table: chosen. Drop it.
- Reversibility: one-way
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D05: Moot spreads

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Five A
- Verbatim: "keep it"
- Statement: "This item needs D02 option A."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Five A: chosen. Option A.
  - B. Five B: rejected. Option B.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D06: Plain dependent

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "This item depends on D04 with no option filter."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Six A: not chosen. Option A.
  - B. Six B: not chosen. Option B.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: D05

### D02: Needs root A

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "This item only matters if D01 is A."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Two A: not chosen. A implies D03 option A.
  - B. Two B: not chosen. B has no effect.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D05 stale
- Supersedes: D02 (entry 9)

### D01: Root choice

- Decided: DATE TIME by the user
- Status: decided
- Answer: C. Root C
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: rejected. A implies D03 option B.
  - B. Root B: rejected. B implies D03 option A.
  - C. Root C: chosen. C makes D02 irrelevant.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D02 moot; D03 decided
- Supersedes: D01 (entry 8)

### D02: Needs root A

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Two B
- Verbatim: none
- Statement: "This item only matters if D01 is A."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Two A: rejected. A implies D03 option A.
  - B. Two B: chosen. B has no effect.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D01: Root choice

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Root B
- Verbatim: none
- Statement: "Pick the root option."
- Sources: fixture
- Evidence: none
- Options considered:
  - A. Root A: rejected. A implies D03 option B.
  - B. Root B: chosen. B implies D03 option A.
  - C. Root C: rejected. C makes D02 irrelevant.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 15)

## Handoff

- Recorded: DATE TIME by the user
- Next step: apply
- Re-scan: Run the full conflict scan on this ledger before you apply it.
