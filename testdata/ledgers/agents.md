# Decision ledger: build pipeline for the sample app

- Input: five change points in the chat of 2026-03-02 about the build pipeline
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

## Log

### D05: Runner source

- Decided: 2026-03-03 by the user
- Status: decided
- Answer: Create own images
- Verbatim: none (the user selected the option)
- Statement: "Create no new runner images. Reuse the lint and test images."
- Sources: chat, point 5
- Evidence: none
- Options considered:
  - A. Reuse images + fallback: rejected.
  - B. Create own images: chosen.
  - C. No containers: rejected.
  - D. Defer: rejected.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: D06 added.
- Supersedes: none

### D01: Cache by job

- Decided: 2026-03-03 by the user
- Status: decided
- Answer: No cache, full install
- Verbatim: none (the user selected the option)
- Statement: "Add dependency caching for builds over about 300 seconds."
- Sources: chat, point 1
- Evidence: none
- Options considered:
  - A. No cache, full install: chosen.
  - B. Cache above 60 MB: rejected.
  - C. Cache above 300 seconds: rejected.
  - D. Defer: rejected.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: none
- Supersedes: none

### D02: Early test runs

- Decided: 2026-03-03 by the user
- Status: decided
- Answer: Background job, no runner
- Verbatim: none (the user selected the option)
- Statement: "Run tests early only for modules whose upstream modules build."
- Sources: chat, point 2
- Evidence: none
- Options considered:
  - A. Background job, no runner: chosen.
  - B. Inline only: rejected.
  - C. Early runs on a runner: rejected.
  - D. Defer: rejected.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: none
- Supersedes: none

### D03: Review of release steps

- Decided: 2026-03-03 by the user
- Status: decided
- Answer: Blind second review
- Verbatim: none (the user selected the option)
- Statement: "A second reviewer gets the diff and the logs, but not the author notes."
- Sources: chat, point 3
- Evidence: none
- Options considered:
  - A. Blind second review: chosen.
  - B. Checklist line, no reviewer: rejected.
  - C. No second review: rejected.
  - D. Defer: rejected.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: D06 holds one runner.
- Supersedes: none

### D04: Retry and resume rule

- Decided: 2026-03-03 by the user
- Status: decided
- Answer: Retry up to 3 times
- Verbatim: none (the user selected the option)
- Statement: "Retry a failed job at a set limit and resume from the last step."
- Sources: chat, point 4
- Evidence: none
- Options considered:
  - A. Manual retry, no number: rejected.
  - B. Retry up to 3 times: chosen.
  - C. No rule: rejected.
  - D. Defer: rejected.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: none
- Supersedes: none

### D06: Runner: place, size, access

- Decided: 2026-03-03 by the user
- Status: decided
- Answer: Shared, large, read-only
- Verbatim: none (the user selected the option)
- Statement: "Decide the place, size, and access of the one runner."
- Sources: opened by D05 and D03
- Evidence: none
- Options considered:
  - A. Shared, large, read-only: chosen.
  - B. Shared, small, read-only: rejected.
  - C. Project runner, large: rejected.
  - D. Defer: rejected.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: none
- Supersedes: none

## Open points after the review

- The team has not decided who updates the images.
