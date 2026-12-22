# Decision ledger: Build pipeline for the sample app

- Input: chat of DATE
- Started: DATE
- Ticket: missing
- Mode: all-one-by-one

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Cache by job | decision | T3 | claude-proposed | chat, point 1 | stale |
| D02 | Early test runs | decision | T3 | claude-proposed | chat, point 2 | stale |
| D03 | Review of release steps | decision | T3 | claude-proposed | chat, point 3 | stale |
| D04 | Retry and resume rule | decision | T3 | claude-proposed | chat, point 4 | deferred |
| D05 | Runner source | decision | T3 | claude-proposed | chat, point 5 | pending |
| D06 | Runner: place, size, access | decision | T3 | claude-proposed | opened by D05 and D03 | stale |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Cache by job

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. No cache, full install
- Verbatim: "first pick"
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

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "Run tests early only for modules whose upstream modules build."
- Sources: chat, point 2
- Evidence: none
- Options considered:
  - A. Background job, no runner: not chosen. Option: Background job, no runner.
  - B. Inline only: not chosen. Option: Inline only.
  - C. Early runs on a runner: not chosen. Option: Early runs on a runner.
  - D. Defer: not chosen. Blocks the walkthrough.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: the release

### D01: Cache by job

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Add dependency caching for builds over about 300 seconds."
- Sources: chat, point 1
- Evidence: none
- Options considered:
  - A. No cache, full install: not chosen. Option: No cache, full install.
  - B. Cache above 60 MB: not chosen. Option: Cache above 60 MB.
  - C. Cache above 300 seconds: not chosen. Option: Cache above 300 seconds.
  - D. Defer: not chosen. Blocks the walkthrough.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 1)

### D01: Cache by job

- Decided: DATE TIME by the user
- Status: decided
- Answer: B. Cache above 60 MB
- Verbatim: none
- Statement: "Add dependency caching for builds over about 300 seconds."
- Sources: chat, point 1
- Evidence: none
- Options considered:
  - A. No cache, full install: rejected. Option: No cache, full install.
  - B. Cache above 60 MB: chosen. Option: Cache above 60 MB.
  - C. Cache above 300 seconds: rejected. Option: Cache above 300 seconds.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Early test runs

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Run tests early only for modules whose upstream modules build."
- Sources: chat, point 2
- Evidence: none
- Options considered:
  - A. Background job, no runner: not chosen. Option: Background job, no runner.
  - B. Inline only: not chosen. Option: Inline only.
  - C. Early runs on a runner: not chosen. Option: Early runs on a runner.
  - D. Defer: not chosen. Blocks the walkthrough.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D02 (entry 2)

### D02: Early test runs

- Decided: DATE TIME by the user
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

### D05: Runner source

- Decided: DATE TIME by the user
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
- Effect on queue: D01 stale; D02 stale
- Supersedes: none

### D03: Review of release steps

- Decided: DATE TIME by the user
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

### D06: Runner: place, size, access

- Decided: DATE TIME by the user
- Status: decided
- Answer: C. Project runner, large
- Verbatim: "with | pipe and a second line"
- Statement: "Decide the place, size, and access of the one runner."
- Sources: opened by D05 and D03
- Evidence: none
- Options considered:
  - A. Shared, large, read-only: rejected. Option: Shared, large, read-only.
  - B. Shared, small, read-only: rejected. Option: Shared, small, read-only.
  - C. Project runner, large: chosen. Option: Project runner, large.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D01: Cache by job

- Decided: DATE TIME by the user
- Status: decided
- Answer: C. Cache above 300 seconds
- Verbatim: none
- Statement: "Add dependency caching for builds over about 300 seconds."
- Sources: chat, point 1
- Evidence: none
- Options considered:
  - A. No cache, full install: rejected. Option: No cache, full install.
  - B. Cache above 60 MB: rejected. Option: Cache above 60 MB.
  - C. Cache above 300 seconds: chosen. Option: Cache above 300 seconds.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 4)

### D05: Runner source

- Decided: DATE TIME by the user
- Status: decided
- Answer: A. Reuse images + fallback
- Verbatim: none
- Statement: "Create no new runner images. Reuse the lint and test images."
- Sources: chat, point 5
- Evidence: none
- Options considered:
  - A. Reuse images + fallback: chosen. Option: Reuse images + fallback.
  - B. Create own images: rejected. Option: Create own images.
  - C. No containers: rejected. Option: No containers.
  - D. Defer: rejected. Blocks the walkthrough.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D01 stale; D03 stale; D06 stale
- Supersedes: D05 (entry 7)

### D05: Runner source

- Decided: DATE TIME by the user
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "Create no new runner images. Reuse the lint and test images."
- Sources: chat, point 5
- Evidence: none
- Options considered:
  - A. Reuse images + fallback: not chosen. Option: Reuse images + fallback.
  - B. Create own images: not chosen. Option: Create own images.
  - C. No containers: not chosen. Option: No containers.
  - D. Defer: not chosen. Blocks the walkthrough.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D05 (entry 11)

### D04: Retry and resume rule

- Decided: DATE TIME by the user
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "Retry a failed job at a set limit and resume from the last step."
- Sources: chat, point 4
- Evidence: none
- Options considered:
  - A. Manual retry, no number: not chosen. Option: Manual retry, no number.
  - B. Retry up to 3 times: not chosen. Option: Retry up to 3 times.
  - C. No rule: not chosen. Option: No rule.
  - D. Defer: not chosen. Blocks the walkthrough.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: none

## Handoff

- Recorded: DATE TIME by the user
- Next step: amender
- Re-scan: not requested
