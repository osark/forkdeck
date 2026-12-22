# Decision ledger: Build pipeline for the sample app

- Input: chat of 2026-03-02
- Started: 2026-03-03
- Ticket: missing
- Mode: all-one-by-one

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Cache by job | decision | T3 | claude-proposed | chat, point 1 | decided |
| D02 | Early test runs | decision | T3 | claude-proposed | chat, point 2 | decided |
| D03 | Review of release steps | decision | T3 | claude-proposed | chat, point 3 | decided |
| D04 | Retry and resume rule | decision | T3 | claude-proposed | chat, point 4 | decided |
| D05 | Runner source | decision | T3 | claude-proposed | chat, point 5 | decided |
| D06 | Runner: place, size, access | decision | T3 | claude-proposed | opened by D05 and D03 | decided |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D05: Runner source

- Decided: 2026-03-03 10:00 by the user
- Status: decided
- Answer: B. Create own images
- Verbatim: none
- Statement: "Create no new runner images. Reuse the lint and test images."
- Sources: chat, point 5
- Evidence: none
- Options considered:
  - A. Reuse images + fallback: rejected. Option: Reuse images + fallback.
  - B. Create own images: chosen. Option: Create own images.
  - C. No containers: rejected. Option: No containers.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D01: Cache by job

- Decided: 2026-03-03 10:01 by the user
- Status: decided
- Answer: A. No cache, full install
- Verbatim: none
- Statement: "Add dependency caching for builds over about 300 seconds."
- Sources: chat, point 1
- Evidence: none
- Options considered:
  - A. No cache, full install: chosen. Option: No cache, full install.
  - B. Cache above 60 MB: rejected. Option: Cache above 60 MB.
  - C. Cache above 300 seconds: rejected. Option: Cache above 300 seconds.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Early test runs

- Decided: 2026-03-03 10:02 by the user
- Status: decided
- Answer: A. Background job, no runner
- Verbatim: none
- Statement: "Run tests early only for modules whose upstream modules build."
- Sources: chat, point 2
- Evidence: none
- Options considered:
  - A. Background job, no runner: chosen. Option: Background job, no runner.
  - B. Inline only: rejected. Option: Inline only.
  - C. Early runs on a runner: rejected. Option: Early runs on a runner.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D03: Review of release steps

- Decided: 2026-03-03 10:03 by the user
- Status: decided
- Answer: A. Blind second review
- Verbatim: none
- Statement: "A second reviewer gets the diff and the logs, but not the author notes."
- Sources: chat, point 3
- Evidence: none
- Options considered:
  - A. Blind second review: chosen. Option: Blind second review.
  - B. Checklist line, no reviewer: rejected. Option: Checklist line, no reviewer.
  - C. No second review: rejected. Option: No second review.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D04: Retry and resume rule

- Decided: 2026-03-03 10:04 by the user
- Status: decided
- Answer: B. Retry up to 3 times
- Verbatim: none
- Statement: "Retry a failed job at a set limit and resume from the last step."
- Sources: chat, point 4
- Evidence: none
- Options considered:
  - A. Manual retry, no number: rejected. Option: Manual retry, no number.
  - B. Retry up to 3 times: chosen. Option: Retry up to 3 times.
  - C. No rule: rejected. Option: No rule.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D06: Runner: place, size, access

- Decided: 2026-03-03 10:05 by the user
- Status: decided
- Answer: A. Shared, large, read-only
- Verbatim: none
- Statement: "Decide the place, size, and access of the one runner."
- Sources: opened by D05 and D03
- Evidence: none
- Options considered:
  - A. Shared, large, read-only: chosen. Option: Shared, large, read-only.
  - B. Shared, small, read-only: rejected. Option: Shared, small, read-only.
  - C. Project runner, large: rejected. Option: Project runner, large.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

