# Decision ledger: Phase 1 (Pilot) proposed items

- Input: pilot-plan-v2.pdf
- Started: DATE
- Ticket: none
- Mode: triage

## Harvest

| ID | Title | Kind | Tier | Origin | Source | Status |
|---|---|---|---|---|---|---|
| D01 | Renewal rule | decision | T3 | claude-proposed (review round) | pilot-plan-v2.pdf section 2 step 2; review note item 2 | decided |
| D02 | Overflow fallback | decision | T3 | claude-proposed | planning meeting only | stale |
| D03 | New record fields | decision | T3 | claude-proposed | review note item 3 | pending |
| D04 | Return date source | decision | T3 | claude-proposed | review note item 4b | decided |
| D05 | Who adds rows | decision | T3 | claude-proposed | volunteer-handbook.md | deferred |
| D06 | Lost book: record and notice | decision | T3 | claude-proposed | pilot-plan-v2.pdf section 2 steps 1 and 3 | stale |
| D07 | Exit rule | decision | T2 | claude-proposed | pilot/README.md | pending |
| D08 | Channel values | decision | T2 | claude-proposed | pilot-plan-v2.pdf record table | stale |
| D09 | Visitor counts | decision | T2 | claude-proposed | review note item 3 | stale |
| D10 | Hold numbers | decision | T2 | claude-proposed | pilot-plan-v2.pdf section 3 step 3 | pending |

Status values: pending, decided, deferred, superseded, moot, stale, verified.

## Log

### D01: Renewal rule

- Decided: DATE TIME by the owner
- Status: decided
- Answer: A. Every renewal request
- Verbatim: "first pick"
- Statement: "record every renewal that a member asks for"
- Sources: pilot-plan-v2.pdf section 2 step 2; review note item 2
- Evidence: A count of one sample week found 12 renewal requests a day.
- Options considered:
  - A. Every renewal request: chosen. Record each request. Narrowing later is easy.
  - B. Only renewals after the due date: rejected. Hides early requests that show demand.
  - C. Only renewals at the front desk: rejected. Loses web and phone requests.
  - D. Defer: rejected. Blocks the first day.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Overflow fallback

- Decided: DATE TIME by the owner
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "sample the records when rows exceed the upkeep limit"
- Sources: planning meeting only
- Evidence: none
- Options considered:
  - A. Accept the proposal: not chosen. Use the proposal as written.
  - B. Change the proposal: not chosen. Use a changed version of the proposal.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: the release

### D01: Renewal rule

- Decided: DATE TIME by the owner
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "record every renewal that a member asks for"
- Sources: pilot-plan-v2.pdf section 2 step 2; review note item 2
- Evidence: A count of one sample week found 12 renewal requests a day.
- Options considered:
  - A. Every renewal request: not chosen. Record each request. Narrowing later is easy.
  - B. Only renewals after the due date: not chosen. Hides early requests that show demand.
  - C. Only renewals at the front desk: not chosen. Loses web and phone requests.
  - D. Defer: not chosen. Blocks the first day.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D02 stale
- Supersedes: D01 (entry 1)

### D01: Renewal rule

- Decided: DATE TIME by the owner
- Status: decided
- Answer: B. Only renewals after the due date
- Verbatim: none
- Statement: "record every renewal that a member asks for"
- Sources: pilot-plan-v2.pdf section 2 step 2; review note item 2
- Evidence: A count of one sample week found 12 renewal requests a day.
- Options considered:
  - A. Every renewal request: rejected. Record each request. Narrowing later is easy.
  - B. Only renewals after the due date: chosen. Hides early requests that show demand.
  - C. Only renewals at the front desk: rejected. Loses web and phone requests.
  - D. Defer: rejected. Blocks the first day.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D02: Overflow fallback

- Decided: DATE TIME by the owner
- Status: decided
- Answer: A. Accept the proposal
- Verbatim: none
- Statement: "sample the records when rows exceed the upkeep limit"
- Sources: planning meeting only
- Evidence: none
- Options considered:
  - A. Accept the proposal: chosen. Use the proposal as written.
  - B. Change the proposal: rejected. Use a changed version of the proposal.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D02 (entry 2)

### D03: New record fields

- Decided: DATE TIME by the owner
- Status: decided
- Answer: A. Accept the proposal
- Verbatim: none
- Statement: "add Branch and Channel fields to the record"
- Sources: review note item 3
- Evidence: none
- Options considered:
  - A. Accept the proposal: chosen. Use the proposal as written.
  - B. Change the proposal: rejected. Use a changed version of the proposal.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D06: Lost book: record and notice

- Decided: DATE TIME by the owner
- Status: decided
- Answer: B. Change the proposal
- Verbatim: none
- Statement: "write a lost book to the record and the notice list"
- Sources: pilot-plan-v2.pdf section 2 steps 1 and 3
- Evidence: none
- Options considered:
  - A. Accept the proposal: rejected. Use the proposal as written.
  - B. Change the proposal: chosen. Use a changed version of the proposal.
- Reversibility: costly
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D08: Channel values

- Decided: DATE TIME by the owner
- Status: decided
- Answer: A. Accept the proposal
- Verbatim: "see the log"
- Statement: "use four channel values"
- Sources: pilot-plan-v2.pdf record table
- Evidence: none
- Options considered:
  - A. Accept the proposal: chosen. Use the proposal as written.
  - B. Change the proposal: rejected. Use a changed version of the proposal.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D07: Exit rule

- Decided: DATE TIME by the owner
- Status: decided
- Answer: A. Accept the proposal
- Verbatim: none
- Statement: "end Phase 1 after 10 opening days"
- Sources: pilot/README.md
- Evidence: none
- Options considered:
  - A. Accept the proposal: chosen. Use the proposal as written.
  - B. Change the proposal: rejected. Use a changed version of the proposal.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D09: Visitor counts

- Decided: DATE TIME by the owner
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "count visitors each day"
- Sources: review note item 3
- Evidence: none
- Options considered:
  - A. Accept the proposal: not chosen. Use the proposal as written.
  - B. Change the proposal: not chosen. Use a changed version of the proposal.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Lee
- Blocks: none

### D03: New record fields

- Decided: DATE TIME by the owner
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "add Branch and Channel fields to the record"
- Sources: review note item 3
- Evidence: none
- Options considered:
  - A. Accept the proposal: not chosen. Use the proposal as written.
  - B. Change the proposal: not chosen. Use a changed version of the proposal.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D06 stale; D08 stale
- Supersedes: D03 (entry 6)

### D01: Renewal rule

- Decided: DATE TIME by the owner
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "record every renewal that a member asks for"
- Sources: pilot-plan-v2.pdf section 2 step 2; review note item 2
- Evidence: A count of one sample week found 12 renewal requests a day.
- Options considered:
  - A. Every renewal request: not chosen. Record each request. Narrowing later is easy.
  - B. Only renewals after the due date: not chosen. Hides early requests that show demand.
  - C. Only renewals at the front desk: not chosen. Loses web and phone requests.
  - D. Defer: not chosen. Blocks the first day.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: D01 (entry 4)

### D01: Renewal rule

- Decided: DATE TIME by the owner
- Status: decided
- Answer: D. Defer
- Verbatim: none
- Statement: "record every renewal that a member asks for"
- Sources: pilot-plan-v2.pdf section 2 step 2; review note item 2
- Evidence: A count of one sample week found 12 renewal requests a day.
- Options considered:
  - A. Every renewal request: rejected. Record each request. Narrowing later is easy.
  - B. Only renewals after the due date: rejected. Hides early requests that show demand.
  - C. Only renewals at the front desk: rejected. Loses web and phone requests.
  - D. Defer: chosen. Blocks the first day.
- Reversibility: easy
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D04: Return date source

- Decided: DATE TIME by the owner
- Status: decided
- Answer: B. Change the proposal
- Verbatim: none
- Statement: "read return dates from the catalog"
- Sources: review note item 4b
- Evidence: none
- Options considered:
  - A. Accept the proposal: rejected. Use the proposal as written.
  - B. Change the proposal: chosen. Use a changed version of the proposal.
- Reversibility: costly
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none

### D05: Who adds rows

- Decided: DATE TIME by the owner
- Status: deferred
- Answer: deferred
- Verbatim: none
- Statement: "let the kiosk add rows to the loan record"
- Sources: volunteer-handbook.md
- Evidence: none
- Options considered:
  - A. Accept the proposal: not chosen. Use the proposal as written.
  - B. Change the proposal: not chosen. Use a changed version of the proposal.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: none
- Supersedes: none
- Owner: Sam
- Blocks: D10

### D07: Exit rule

- Decided: DATE TIME by the owner
- Status: pending
- Answer: none (undo)
- Verbatim: none
- Statement: "end Phase 1 after 10 opening days"
- Sources: pilot/README.md
- Evidence: none
- Options considered:
  - A. Accept the proposal: not chosen. Use the proposal as written.
  - B. Change the proposal: not chosen. Use a changed version of the proposal.
- Reversibility: n/a
- Conflict scan: not run by the app; the agent runs it at read-back
- Effect on queue: D09 stale
- Supersedes: D07 (entry 9)

## Handoff

- Recorded: DATE TIME by the owner
- Next step: apply
- Re-scan: not requested
