# Data model: decidemux

Phase 1 output of `/speckit-plan`. The input fields are defined in `contracts/session.schema.json`. This file gives the entities, the files, the answer log, the rail state model, and the cascade rules.

## Files of one session

All paths are under `$XDG_DATA_HOME/decidemux` (default `~/.local/share/decidemux`). The directory is mode `0700`. Files are mode `0600`.

```text
decidemux.sock                 # CLI socket (contracts/socket.md)
browser/                       # profile directory for the app window
sessions/<id>/
  session.json                 # the checked input, written once at open
  token                        # 32-byte token, base64url, one line
  answers.jsonl                # append-only answer log
  chat/<Dxx>.jsonl             # append-only chat log per decision
  ai/card-<Dxx>.md             # card text for card-only Ask AI (R10)
  ledger.md                    # rendered from the three sources above
```

The ledger and the session state rebuild from `session.json`, `answers.jsonl`, and `chat/`. The `token` and `ai/` files hold no decision state (I).

## Session ID

Format: `YYYYMMDD-HHMM-xxxx`. `xxxx` is 4 characters of lowercase base32 from `crypto/rand`. Example: `20261221-1402-k3f9`. IDs sort by time. `open` retries on a name clash.

## Entities

### Session (`session.json`)

| Field | Type | Rule |
|---|---|---|
| `schema` | string | Must be `decidemux/v1` |
| `title` | string | 1 to 120 characters. Ledger heading. |
| `input` | string | Ledger `Input:` line. Home paths masked. |
| `ticket` | string | Optional. Default `none`. |
| `mode` | enum | `triage`, `all-one-by-one`, `blockers-only`. Default `triage`. |
| `author` | string | Name for `Decided: ... by <author>`. Default `the user`. |
| `source` | object | Optional. `claude_session_id` (UUID) and `cwd` (absolute path). Never written to the ledger. |
| `decisions` | Decision[] | 1 to 60 items |

### Decision

| Field | Type | Rule |
|---|---|---|
| `id` | string | `^[A-Z]{1,3}[0-9]{2,3}$`. Unique in the session. |
| `title` | string | 1 to 80 characters |
| `statement` | string | Exact quote from the source |
| `why` | string | Optional. Why the item exists. |
| `sources` | string[] | 1 or more. Free text, usually `path:line`. |
| `kind` | enum | `decision`, `assumption` |
| `tier` | enum | `T1`, `T2`, `T3` |
| `origin` | enum | `user-decided`, `claude-proposed`, `document-stated`, `unknown` |
| `origin_note` | string | Optional. Added in brackets in the harvest cell. |
| `status` | enum | Optional pre-set: `pending` (default), `decided`, `verified`. A pre-set item is not asked again. |
| `preset_answer` | string | Required if `status` is `decided`. An option key. |
| `depends_on` | Link[] | `{ "id": "D01", "on": ["A"] }`. `on` is optional. |
| `evidence` | string | Optional |
| `glossary` | Term[] | Optional. `{ "term", "definition" }`. Term text must appear in `statement` or `why`. |
| `options` | Option[] | 2 to 9 |

### Option

| Field | Type | Rule |
|---|---|---|
| `key` | string | One letter `A` to `I`, in order, no gaps |
| `label` | string | 1 to 80 characters |
| `summary` | string | One or more sentences. The full text shows. No cut. |
| `blast_radius` | Row[] | `{ "row", "text", "tag" }`. `tag` is optional: `estimated`, `verified`, `unknown`. Same `row` names in the same order for every option of one decision. |
| `reversibility` | enum | `easy`, `costly`, `one-way` |
| `recommended` | bool | Optional. At most one per decision. |
| `against` | string | Required if `recommended` is true |
| `irreversible` | string[] | Required if `reversibility` is `one-way`. What cannot be undone (FR-033). |
| `implies` | Implication[] | `{ "id": "D05", "option": "B" }` |

### Validation rules beyond the field rules (FR-002, FR-031)

1. Every `depends_on.id` and `implies.id` names an existing decision. No item names itself.
2. Every `depends_on.on` key and `implies.option` key exists on the named decision.
3. The graph of `depends_on` edges plus `implies` edges has no cycle. The error names the items of the cycle in order.
4. One option of one decision can imply a given decision only once.
5. Every error has the form `<decision id>.<field path>: <problem>`. Example: `D04.options[1].blast_radius: rows differ from option A (want Cost, Risk; got Cost)`. Validation reports all errors, not the first only.

### Answer (one line of `answers.jsonl`)

| Field | Type | Rule |
|---|---|---|
| `seq` | int | 1, 2, 3, and so on. No gap. |
| `at` | string | RFC 3339 local time, minute precision shown in the ledger |
| `decision` | string | Decision ID. Empty for `handoff`. |
| `action` | enum | `pick`, `defer`, `undo`, `accept_implied`, `reject_implied`, `handoff` |
| `option` | string | Key. For `pick` and `accept_implied`. |
| `author` | string | From the session. `accept_implied` keeps the user as author. |
| `note` | string | Optional user words. Rendered as `Verbatim`. |
| `owner` | string | `defer` only. Required. |
| `blocks` | string | `defer` only. Default: the IDs that depend on this item. |
| `implied_by` | string | `accept_implied` and `reject_implied`: the decision ID that implied it |
| `confirmed` | bool | `pick` of a one-way option: must be true |
| `next_step` | enum | `handoff` only: `apply`, `amender`, `ledger-only` |
| `rescan` | bool | `handoff` only |

Each new `pick`, `defer`, `undo`, or `accept_implied` for a decision supersedes the last active entry for that decision. The renderer writes `Supersedes: <id> (entry <seq>)` in the new block. The old block stays as it is. The harvest cell shows the status from the new entry.

### Chat entry (one line of `chat/<Dxx>.jsonl`)

| Field | Type | Rule |
|---|---|---|
| `turn` | int | Pairs a question with its reply |
| `role` | enum | `user`, `ai`, `meta` |
| `at` | string | RFC 3339 |
| `quick` | string | Optional chip ID: `explain`, `what_if`, `what_breaks`, `who_affected`, `more_detail`, `term` |
| `term` | string | Optional glossary term |
| `text` | string | Question or full reply |
| `ai_session` | string | `meta` line: the fork or card-only session ID to resume |
| `mode` | enum | `meta` line: `fork` or `card-only` |
| `flag` | object | AI line only: `{ "kind": "pick" \| "rank", "match": "<text>" }` |
| `error` | string | AI line only, when the backend failed |

## Rail state model

The server computes one `ItemState` per decision with `cascade.Derive`. The browser adds the `current` overlay and nothing else.

### States

| State | Meaning | Shape | Label | Ledger status |
|---|---|---|---|---|
| `pending` | Needs an answer | hollow circle | Pending | `pending` |
| `decided` | Active user answer | filled circle | Decided | `decided` |
| `verified` | Pre-set `verified` assumption | filled circle with check | Verified | `verified` |
| `deferred` | Deferred with an owner | hatched circle, person mark | Deferred: `<owner>` | `deferred` |
| `moot` | An upstream answer makes it irrelevant | dimmed circle, struck through | Moot | `moot` |
| `implied` | An upstream option implies an answer. Waits for accept or reject. | dotted circle | Implied: `<key>`, accept? | `pending` |
| `stale` | Has an answer, but an upstream answer changed after it | filled circle with clock | Stale | `stale` |
| `conflict` | Two implications disagree, or an implication disagrees with the active answer | triangle | Conflict | `pending` or `decided` (unchanged) |
| `current` (overlay) | The card on screen | thick ring around the shape | Current | none |

Every state has a unique shape and a text label. Color only repeats the meaning (VI, FR-008).

`ItemState` fields: `id`, `state`, `answer` (key or empty), `implied_option`, `implied_by[]`, `moot_by`, `stale_by`, `conflict_with[]`, `level` (dependency depth), `upstream[]`, `downstream[]`.

### Counter (FR-009)

`<done> of <total> · <left> left`. `done` counts `decided`, `verified`, `deferred`, and `moot`. `left` counts `pending`, `implied`, `stale`, and `conflict`.

## Cascade rules (`internal/cascade`)

`Derive(session, answers)` is a pure function. It has no I/O and no clock. It runs on every request and in `show`.

### Step 1: active answer per item

1. Start each item from its pre-set: `decided` with `preset_answer`, `verified`, or nothing.
2. Read `answers.jsonl` in `seq` order. For each entry:
   - `pick` or `accept_implied`: the active answer is the option. Remember its `seq`.
   - `defer`: the active answer is "deferred". Remember owner and `seq`.
   - `undo`: the item has no active answer.
   - `reject_implied`: remember `(item, implied_by, seq)` as a rejection.
   - `handoff`: no effect on items.

### Step 2: walk the items in topological order

The order follows `depends_on` plus `implies` edges (the validator proved there is no cycle).

For each item X:

1. **Moot check.** X is moot when some link `{id: U, on: [...]}` in `X.depends_on` has a non-empty `on`, and either:
   - U has an active pick or accepted implication with a key not in `on`, or
   - U is moot itself (moot spreads down).
   A pending, deferred, or rejected upstream does not make X moot. `moot_by` is the first such U.
2. **Implication collect.** Collect each `(source S, option K)` where S has an active pick or accepted implication with an option that `implies` X with key K. Skip a pair that the user rejected after the answer of S (the rejection `seq` is greater than the `seq` of the answer of S). Skip sources that are moot.
3. **Resolve the state of X.** Use the first rule that matches:

| # | Condition | State |
|---|---|---|
| 1 | X is moot (step 2.1) and X has no active answer | `moot` |
| 2 | X has an active answer and X is moot | `stale` (`stale_by` = the upstream) |
| 3 | X has an active answer and an upstream in `depends_on` has an entry with a greater `seq` than the answer of X | `stale` |
| 4 | X has an active pick, and a collected implication names a different key | `conflict` |
| 5 | X has an active pick or accepted implication | `decided` |
| 6 | X is pre-set `verified` | `verified` |
| 7 | X has an active defer | `deferred` |
| 8 | Collected implications name two or more different keys | `conflict` |
| 9 | Collected implications name one key | `implied` (`implied_option`, `implied_by`) |
| 10 | Otherwise | `pending` |

4. A user answer is never removed by the cascade. The cascade only adds `stale` or `conflict` to it. The agent resolves these at read-back.

### Undo (US3-3)

`undo` removes the active answer of one item. Replay then drops the moot and implied effects of that answer. The affected items return to their earlier states with no extra code. A new pick on the same item counts as a change. Downstream items with older answers turn `stale` by rule 3.

### What changed (FR-032)

The API returns `changes[]` after each write: one entry per item whose state differs between the state before and after. Example: `{ "id": "D05", "from": "pending", "to": "implied", "by": "D03" }`. `web/src/lib/cascadeView.ts` turns `changes[]` into the toast text and the rail animation list. Example toast: "D03 changed 2 items: D05 is now implied (B). D07 is now moot."

### Batch accept at close (FR-035)

"Accept all implied" writes one `accept_implied` entry per item in state `implied`, in topological order, in one request. Items in `conflict` are not accepted. The close screen lists them for a pick.

### Rail grouping (FR-011)

- 24 items or fewer: one segment per item in input order.
- More than 24 items: one group per `level`. `level` is 0 for an item with no `depends_on`, else 1 plus the largest level of its upstream items. A level with more than 12 items splits into chunks of 12. A group shows `L<n>` and a count per state with the state shape. The group of the current item is expanded.
- Hover or focus on an item highlights `upstream[]` and `downstream[]` (FR-010).

## Ledger mapping (`internal/ledger`)

| Ledger line | Source |
|---|---|
| `# Decision ledger: <title>` | `session.title` |
| `- Input:`, `- Started:`, `- Ticket:`, `- Mode:` | `session.input`, date of first answer (or open), `ticket`, `mode` |
| Harvest row | Decision fields. `Origin` = `origin` plus ` (<origin_note>)`. `Source` = `sources` joined with `; `. `Status` = ledger status from the state table. |
| `### Dxx: <title>` | One block per log entry, in `seq` order |
| `- Decided:` | `at` and `author`. `accept_implied` writes `(implied by Dyy, accepted at close)`. |
| `- Status:` | The status at the time of the entry: `decided`, `deferred`, or `pending` (undo). Old blocks never change. The harvest cell carries the current status. |
| `- Answer:` | `<key>. <label>`. Defer: `deferred`. Undo: `none (undo)`. |
| `- Verbatim:` | `note`, or `none` |
| `- Statement:`, `- Sources:` | Decision fields |
| `- Evidence:` | `evidence`, then one sub-item per chat question (R12) |
| `- Options considered:` | One sub-item per option: `<key>. <label>: chosen.` or `rejected.`, then the `summary` |
| `- Reversibility:` | Of the chosen option |
| `- Conflict scan:` | `not run by the app; the agent runs it at read-back` |
| `- Effect on queue:` | The `changes[]` of this entry, for example `D05 implied (B); D07 moot`. `none` if empty. |
| `- Supersedes:` | `none` or `Dxx (entry <seq>)` |
| `- Owner:`, `- Blocks:` | `defer` only |
| `## Handoff` | Last `handoff` entry, if any (R14) |
