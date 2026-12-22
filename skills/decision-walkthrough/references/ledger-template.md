# Ledger Template

One ledger per input. Create it at the first answer. Write it in simple English.

## File layout

```markdown
# Decision ledger: <input title>

- Input: <path or description>
- Started: <YYYY-MM-DD>
- Ticket: <ID from the profile, or "none">
- Mode: triage | all-one-by-one | blockers-only

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Export format | decision | T3 | user-decided | spec.md:247 | decided |
| D02 | Export covers 4 reports | assumption | T1 | document-stated | spec.md:343 | verified |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Export format

- Decided: <YYYY-MM-DD HH:MM> by <user>
- Status: decided
- Answer: <chosen option label>
- Verbatim: "<the exact words of the user, if they used Other or added notes>"
- Statement: "<exact quote from the source>"
- Sources: <path:line>; <path:line>
- Evidence: <what you found, with the command>
- Options considered:
  - A. <label>: chosen. <blast radius in one line>
  - B. <label>: rejected. <reason>
- Reversibility: easy | costly | one-way
- Conflict scan: none | <what conflicted and how it ended>
- Effect on queue: D09 implied; D12 moot
- Supersedes: none | D0x
```

## Rules

- Append a log entry for every answer, before the next prompt.
- Update only the status cell in the harvest table. Never change an old log entry.
- To change a decision, add a new entry with `Supersedes: Dxx`. Set the old status to `superseded`.
- For an implied answer, write `Decided: <date> (implied by D03, accepted at close)`.
- For a delegated answer, write `Decided: <date> (delegated to Claude by the user)`.
- For a deferred item, add `Owner:` and `Blocks:`. Add the question pack if another person must decide.
- Store no secrets, no personal data, and no absolute home paths.
