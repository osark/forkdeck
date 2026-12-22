---
name: decision-walkthrough
description: Guide the user through a long list of decisions or assumptions one item at a time. Each item gets its source, its resolution options, the blast radius of each option, a conflict scan against earlier decisions, and a permanent record in a decision log. Use when a plan, spec, speckit artifact, ADR set, or session summary holds more than three open decisions or assumptions for the user to review. Also use when the user says "walk me through the decisions", "review the assumptions", "I can't follow this list", or "decision review". Do not use for one or two questions. Ask those directly.
---

# Decision Walkthrough

The user cannot review 20 decisions in one block of text. This skill turns the list into a short, ordered series of single prompts. The user decides. You gather evidence, find conflicts, and keep the record.

## Terms

Use these words in all prompts and records. Use no other word for the same concept.

- **Item**: one decision or one assumption.
- **Decision**: a choice between options.
- **Assumption**: a belief about a fact. You can often verify it. Do not ask the user about a fact that you can verify.
- **Source**: the file, line, or message where the item comes from.
- **Blast radius**: what an option changes, and what it is hard to undo.
- **Ledger**: the decision log file that records every answer.
- **Verify**: the only verb for "find out if a fact is true". Do not write check, confirm, or validate for this.

## Step 0: Prepare

1. Look for a project profile at `.claude/decision-walkthrough.md`. If it exists, read it. It overrides the defaults in this file.
2. Find the input. The user can name a file, a directory, or "this plan". If the user names nothing, use the last plan or summary in the conversation.
3. Look for an existing ledger for the same input. If one exists, read it. Skip items that are already decided. See "Resume".
4. Write all prompt text in simple English. If a `simple-english` skill exists, load it first. If not, use short sentences and active voice. Keep each sentence under 20 words.

## Step 1: Harvest

Collect every item from the input. Look for:

- Sections named Assumptions, Decisions, Clarifications, Open Questions, Risks, or Defaults.
- Markers such as `NEEDS CLARIFICATION`, `TBD`, `TODO: decide`, `Proposed`, `default`, `assume`.
- Decisions in `research.md`, `plan.md`, or an ADR with status Proposed.
- Choices that you made earlier in the session without a user answer.

For each item, record:

| Field | Content |
|---|---|
| ID | `D01`, `D02`, and so on. IDs never change. |
| Title | Five words or fewer. |
| Statement | The exact quote from the source. Do not paraphrase. |
| Kind | decision, assumption, default, or inherited (from an outside document). |
| Source | `path:line`, or the message that stated it. List every source if two or more. |
| Origin | `user-decided`, `claude-proposed`, `document-stated`, or `unknown`. |
| Depends on | Other item IDs that must be settled first. |

Rules for harvest:

- If two items state the same thing, merge them. Keep all source references.
- If an item has origin `unknown`, mark it **orphan**. An orphan can be an invented assumption. Ask the user to keep or drop it.
- If the source states that the user already decided the item, set origin `user-decided`. Do not ask again.
- Do not add items of your own. If you find a gap, add it as an item with origin `claude-proposed` and say so.

## Step 2: Triage

A prompt for every item overwhelms the user. Sort the items first.

| Tier | Test | Action |
|---|---|---|
| T0 Settled | The user already decided it. | No prompt. List it. Run the conflict scan. |
| T1 Verifiable | It is a fact that a command or a file read can verify. | Verify it. If true, move it to T2. If false or unclear, move it to T3. |
| T2 Routine | Easy to undo, small blast radius, safe default, no dependents. | One batch prompt for up to four items. |
| T3 Full | Hard to undo, wide blast radius, has dependents, no safe default, or evidence contradicts it. | One prompt for this item. |
| T4 Other owner | Another person must decide it. | No prompt. Write a question pack for that person. See "Other owners". |

Then order the T3 items:

1. Dependencies first. Settle an upstream item before the items that depend on it. A downstream item can become moot.
2. Then items that block the most other items.
3. Then the rest, in source order.

Show the user a plan before the first prompt. Keep it to ten lines:

- Total items, and the count in each tier.
- The number of prompts that remain.
- The three items that have the most dependents.
- Any orphan items.
- A request to read the token count. See "Pace".

Then ask for the mode with one prompt:

- **Triage (default)**: T3 items get their own prompt. T2 items go in batches.
- **All one by one**: every item that is not T0 gets its own prompt.
- **Blockers only**: only items that block other items. The rest wait in the ledger as deferred.

## Step 3: One prompt per item

Each item has two parts. First print a chat block with all the facts and one comparison table of all options. Then send one `AskUserQuestion` call that asks only for the pick. Never put two items in one call, except a T2 batch.

Why: `AskUserQuestion` cuts option text to about one line and shows one preview at a time. A table in chat lets the user compare all options at once. Do not put the facts in the dialog.

Read `references/prompt-template.md` for the exact layout. The rules:

- Use plain words with the user. Do not write item numbers (`D07`) or tier names (`T2`) in chat text. Name each item by a short title, such as "the approver role". Keep IDs and tiers in the ledger only.
- Start with the progress line: `4 of 11 · 7 left`, then the short title.
- State the item in its own words from the source. Then list every source with its path and line.
- Say why the item exists. Cite the evidence. If no evidence exists, say "No evidence found."
- List 2 to 4 options. Option 1 is the current assumption or default, unless you recommend another. Always include a way to defer.
- Show the blast radius of every option in the comparison table in chat. Use the same rows for each option. Do not use the `preview` field.
- The dialog has a one-line question and short option labels with the letters from the table.
- Give your recommendation and the reason. Give the strongest argument against it. Recommend after the evidence, not before.
- The user can always choose "Other" and write a custom answer.

Measure blast radius. Do not guess it.

- Run quick read-only commands: `grep`, `ls`, `wc`, `git diff --stat`, file reads. The project profile can add more tools and rules.
- Tag each blast radius claim `[measured]` or `[estimated]`. Add the command for `[measured]` claims to the ledger.
- If a command is slow, or needs access that you do not have, do not run it. Tag the claim `[estimated]` and name the command.
- If the cascade marks the item **options changed**, measure again.
- Do not state a blast radius that you did not measure and did not tag.

Classify reversibility for every option:

- **easy**: the user can undo it with one edit.
- **costly**: undo needs a migration, a redeploy, or many files.
- **one-way**: undo is not possible, or data is lost.

If the chosen option is **one-way**, ask one more prompt: "Lock in D07 as <option>?" Show what cannot be undone. Accept only an explicit yes.

Before the lock-in prompt, get a blind second opinion from the `decision-second-opinion` agent.

- Give it the statement, the sources, the options with their blast radius, and the evidence.
- Do not give it your recommendation or the choice of the user.
- Show one line in the lock-in prompt: its pick, whether the pick matches the user choice, and its reason.
- If the agent does not exist, skip this step. Write "Second opinion: skipped (agent not found)" in the lock-in prompt.

## Step 4: After each answer

Run these steps in order. Do not skip any step. Do this before you show the next prompt.

1. **Record.** Append the entry to the ledger. Use `references/ledger-template.md`. Update the status in the harvest table. If the write fails, tell the user and stop.
2. **Conflict scan.** Compare the answer with:
   - Every earlier entry in the ledger.
   - Every authority in the profile (for example a constitution, ADRs, or requirement lists).
   - Every remaining item in the queue.
3. **Report in three lines or fewer.** Say "Recorded D07." Then the conflict result. Then the effect on the queue.
4. **If a conflict exists**, stop. Create a new item for the conflict. Ask the user to resolve it before you continue. The options are: revise this answer, supersede the older decision, or record an exception.
5. **Cascade.** For each remaining item, mark one of:
   - unchanged,
   - **moot** (the answer removes the need),
   - **implied** (the answer fixes it; propose the answer, do not record it yet),
   - **options changed** (measure the blast radius again).

Do not record an implied answer without the user. Collect implied items and show them in one batch prompt at the next batch point or at the end.

## Pace

- After eight T3 prompts in a row, offer a pause. The user can resume later.
- The skill cannot read the token count. At the plan display and at each pause, ask the user to read it in the Claude Code UI.
- If the token count is above 120K, write the queue to the ledger. Tell the user to resume in a new session with `/decision-walkthrough <input>`. The ledger keeps every answer.
- If the user says "stop" or "pause" at any time, write the queue to the ledger and end.
- If the user says "revisit D05", write a new entry that supersedes D05. Run the conflict scan and cascade again.

## Other owners

If an item needs another person (for example a product owner or a customer), do not ask the user to guess for them.

1. Mark the item T4 with the owner role.
2. Write a short question pack in the ledger: the item, the options, the blast radius, and the exact question.
3. Record the item as `deferred`, with the owner and what it blocks.

## Step 5: Close

1. Ask about implied and moot items in one batch prompt.
2. Show the recap: a table with ID, title, answer, and status (decided, deferred, superseded, moot). List deferred items with the owner and what they block. Keep it short.
3. Ask once: "Apply the decisions to the source files?" Options:
   - Apply now. Edit the source. Show the diff. Use the source's own format. For a speckit spec, add a bullet under `## Clarifications` and `### Session YYYY-MM-DD`.
   - Hand the changes to an agent that amends specs. Offer this only if such an agent exists.
   - Skip. Keep the ledger only.
4. Print the ledger path and the files that you changed.
5. Obey the project commit policy. If the profile says never commit, do not run `git add` or `git commit`. Suggest the commands instead.

## Resume

If a ledger for the same input exists:

1. Read the harvest table and the log.
2. Skip decided items.
3. For each decided item, compare the stored source quote with the current source text. If the text changed, mark the item **stale** and move it to T3.
4. Tell the user: "Resuming. 9 decided, 2 stale, 6 left."

## The ledger is the record

- One ledger per input. If the input is about the current project, keep the path from the profile. If no profile exists, use `decisions/<YYYY-MM-DD>-<slug>.md` in the current project.
- If the input is not about the current project (for example the skill itself, a tool, or another repository), write the ledger to `~/.claude/decision-ledgers/<YYYY-MM-DD>-<slug>.md`. Do not edit the project docs, the project index, or the project git state for such a ledger.
- Never edit an old entry. To change a decision, add a new entry that supersedes it.
- Record who decided. Only the user decides. Mark an implied answer `implied by D03, accepted at close`.
- Record the verbatim answer, the options that the user rejected, and why.
- Obey the project rule for footers. If no rule exists, add no footer.

## Do not use this skill

- For one to three items. Ask directly.
- To find ambiguity in a new spec. Use `speckit-clarify` for that. If it does not exist, ask the user directly. This skill reviews items that already exist.
- To make the decision for the user. If the user says "just pick", pick the recommended option for T2 items only. Record the answer as `delegated`. Never delegate a one-way item.

## References

- `references/prompt-template.md`: the layout of the chat block and the dialog for each prompt, with an example.
- `references/ledger-template.md`: the ledger file layout and entry fields.
- `references/profile-template.md`: how to write a project profile.
