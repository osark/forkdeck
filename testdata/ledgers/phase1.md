# Decision ledger: Phase 1 (Pilot) proposed items

- Input: the proposed items in `pilot-plan-v2.pdf` for a community library
- Started: 2026-04-05
- Ticket: none
- Mode: triage

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Renewal rule | decision | T3 | claude-proposed (review round) | pilot-plan-v2.pdf section 2 step 2; review note item 2 | decided |
| D02 | Overflow fallback | decision | T3 | claude-proposed | planning meeting only | pending |
| D03 | New record fields | decision | T3 | claude-proposed (review round) | review note item 3; plan record table | pending |
| D04 | Return date source | decision | T3 | claude-proposed (review round) | review note item 4b; plan section 4 step 2 | pending |
| D05 | Who adds rows | decision | T3 | claude-proposed | volunteer-handbook.md section "Desk rules" | pending |
| D06 | Lost book: record and notice | decision | T3 | claude-proposed | plan section 2 steps 1 and 3 | pending |
| D07 | Exit rule | decision | T2 | claude-proposed (review round) | review note item 1; pilot/README.md Phases | pending |
| D08 | Channel values | decision | T2 | claude-proposed | plan record table | pending |
| D09 | Visitor counts | decision | T2 | claude-proposed (review round) | review note item 3 | pending |
| D10 | Hold numbers | decision | T2 | claude-proposed | plan section 3 step 3 | pending |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

Settled, not asked (T0): Phase 1 lasts 8 to 10 opening days. Source: `pilot/README.md`.

Facts verified (2026-04-05):
- The loan record has 0 rows.

## Log

### D01: Renewal rule

- Decided: 2026-04-06 12:31 by the owner
- Status: decided
- Answer: A. Every renewal request
- Verbatim: "A. Every renewal request (Recommended)"
- Statement: "record every renewal that a member asks for"
- Sources: review note item 2; pilot-plan-v2.pdf section 2 step 2
- Evidence: A count of one sample week found 12 renewal requests a day.
- Options considered:
  - A. Every renewal request: chosen. Narrowing later is easy.
  - B. Only renewals after the due date: rejected. Hides early requests that show demand.
  - C. Only renewals at the front desk: rejected. Loses web and phone requests.
  - D. Defer: rejected. Blocks the first day.
- Reversibility: easy
- Conflict scan: none.
- Effect on queue: D02 stays needed.
- Supersedes: none
