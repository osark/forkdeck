# Prompt Template

Each item has two parts: a chat block that shows all the facts, and a short dialog that asks for the pick.

Why two parts: `AskUserQuestion` cuts option text to about one line. It shows the preview of only one option at a time. The user cannot compare options in the dialog. A table in chat shows all options at once.

## Full prompt (T3 item)

### Part 1: the chat block

Print this as normal chat text before the dialog. Use the layout below.

```
**D07 · 4 of 11 · 7 left**   [one-way | costly | easy]

**<Title>**: <statement in one or two sentences>

- Source: <path:line>; <path:line>
- Origin: <user-decided | claude-proposed | document-stated | unknown>
- Why it exists: <one sentence, with the evidence>
- Depends on: D03 (decided). Unlocks: D09, D12.

| | A. <label> (Recommended) | B. <label> | C. Defer |
|---|---|---|---|
| Effect | <one sentence> | <one sentence> | Nothing changes. |
| Touches | <counts> [measured] | <counts> [estimated] | none |
| Who sees a change | <who> | <who> | nobody |
| Undo | easy | costly: <why> | easy |
| Affects | unlocks D09 | blocks D12 | blocks D09 |
| Verified by | `<command>` | `<command>` | - |

Recommendation: <letter>, because <reason>.
Against it: <strongest argument for another option>.
```

Rules:

- Write the recommendation after the evidence.
- Always write the "Against it" line. If you cannot find an argument, say so.
- If the item is an orphan, add: "No source found. This can be an invented assumption."
- Put every option in one table, one column each. Use the same rows for every option.
- Tag each blast radius value `[measured]` or `[estimated]`. Use counts, not adjectives.
- Keep each table cell to one short phrase. Put long text under the table, not in it.
- If the table has more than four option columns, merge the weakest two. The user can still write another option with "Other".

### Part 2: the dialog

`AskUserQuestion` with one question. Send it right after the chat block.

- `header`: the ID, for example `D07`. Maximum 12 characters.
- `question`: one line. Example: `D07: which option? (table above)`
- `multiSelect`: false.
- `options`: 2 to 4. One per column of the table. Do not add an "Other" option. The tool adds it.
- `label`: the letter and a name of five words or fewer, for example `A. Update ADR 0004`. Add `(Recommended)` to the recommended option and put it first.
- `description`: five to ten words. State the effect and the undo class, for example `Sets the ADR to Accepted. Easy to undo.`
- Do not use `preview`. The table in chat replaces it.

### Standard options

Include these when they apply:

1. The current assumption or default ("Keep as stated").
2. One or two real alternatives.
3. "Defer" with the effect of waiting. Say what the delay blocks.

## Example

Chat block:

**D07 · 4 of 11 · 7 left**   [costly]

**Export format**: Reports export as CSV.

- Source: specs/001-reports/spec.md:40 (FR-004); docs/decisions/0004-export-format.md:17
- Origin: user-decided, but ADR 0004 still says Proposed.
- Why it exists: Two teams read the reports with different tools.
- Depends on: D03 (decided). Unlocks: D09.

| | A. Update ADR 0004 (Recommended) | B. Keep ADR as Proposed | C. Defer |
|---|---|---|---|
| Effect | Set the ADR to Accepted. | The spec and the ADR disagree for now. | Nothing changes. |
| Touches | 1 file [measured] | 0 files | none |
| Who sees a change | readers of the ADR index | nobody | nobody |
| Undo | easy | easy | easy |
| Affects | unlocks D09 | blocks D09 | blocks D09 |
| Verified by | `grep -n Proposed docs/decisions/0004-*.md` | - | - |

Recommendation: A, because the spec already settles it.
Against it: The product owner has not seen the status change.

Dialog:

| Field | Value |
|---|---|
| header | `D07` |
| question | `D07: which option? (table above)` |
| option 1 | `A. Update ADR 0004 (Recommended)`: `Sets the ADR to Accepted. Easy to undo.` |
| option 2 | `B. Keep ADR as Proposed`: `Spec and ADR disagree for now. Easy to undo.` |
| option 3 | `C. Defer`: `Blocks D09.` |

## Batch prompt (T2 items)

Print the list in chat first: one table with a row per item. Columns: ID, statement, default, source, undo. Maximum four items.

Then ask one dialog question with two options:

- `Accept all defaults`
- `Review each one`

If the user selects "Review each one", turn the items into T3 prompts.

## Lock-in prompt (one-way items)

Print in chat: what cannot be undone, in one sentence. Then add one line for the second opinion: `Second opinion: <pick>; <matches | differs from> your choice; <reason>.` If the agent is missing, write `Second opinion: skipped (agent not found).`

Then ask: "Lock in D07 as <option>?" Use two options: `Lock in` and `Go back`.

## Implied-items prompt

Print in chat: a table with each implied item, the answer that follows, and the decision that implies it. Then ask one dialog question with two options: `Accept all` and `Review each one`.
