# Forkdeck

Forkdeck opens a list of decisions in its own window. The user answers there. You read the answers back later.

Use it when you hold more than three open decisions for the user. For one or two, ask in chat.

## Step 1: build the input file

Write one JSON file from your decision list. Run `forkdeck skill --schema` to print the schema.

- Set `"schema": "decidemux/v1"`, a `title`, and an `input` text for the ledger.
- Give each decision an `id` (`D01`, `D02`), `title`, `statement`, `sources`, `kind` (`decision` or `assumption`), `tier` (`T1` to `T3`), `origin` (`user-decided`, `claude-proposed`, `document-stated`, or `unknown`), and `options`.
- Give each option a `key`, `label`, `summary`, `blast_radius`, and `reversibility`. Every option of one decision uses the same `blast_radius` rows.
- Mark at most one option `recommended`. Set `reversibility` to `easy`, `costly`, or `one-way`.
- Add `depends_on` and `implies` only when one answer changes another.
- Add a `glossary` for terms the user may not know.

Example:

```json
{
  "schema": "decidemux/v1",
  "title": "Cache plan",
  "input": "Decisions from the cache plan",
  "decisions": [
    {
      "id": "D01", "title": "Cache store", "statement": "Which store holds the cache?",
      "sources": ["plan.md:12"], "kind": "decision", "tier": "T2", "origin": "claude-proposed",
      "options": [
        { "key": "A", "label": "Redis", "summary": "Shared store.", "reversibility": "easy",
          "blast_radius": [{ "row": "Cost", "text": "One new service" }] },
        { "key": "B", "label": "In memory", "summary": "Per process.", "reversibility": "easy",
          "blast_radius": [{ "row": "Cost", "text": "None" }] }
      ]
    }
  ]
}
```

If the check fails, `open` prints one line per problem and exits 2. Fix the file and run it again.

## Step 2: open the window

```sh
forkdeck open --input /tmp/decisions.json --json
```

The command returns at once. Keep the `id` from the output. Tell the user the ID and ask them to answer in the window. Then say you wait for "done". Do not wait in a loop.

If the window does not open, run `forkdeck focus <id>`.

The desktop icon runs `forkdeck app`. It opens the newest session.

## Step 3: read the answers back

When the user says "done", run:

```sh
forkdeck show <id> --json
```

- `items` holds one state for each decision: `decided`, `verified`, `deferred`, `moot`, `pending`, `implied`, `stale`, `conflict`.
- `left` is the number of items that still need the user. If it is not 0, tell the user which items wait.
- `ledger` is the path of the ledger file. Read it for the answers and the notes.
- `show` never changes the session. You can run it while the window is open.

## Step 4: run the conflict scan yourself

If `handoff.rescan` is true, the user chose Re-scan at close. Run the full conflict scan of the `decision-walkthrough` skill on the ledger. Do this before any next step.

The ledger also holds a handoff note with the next step. Follow it only after the scan.

Never write to the session files. Never pick an option for the user.
