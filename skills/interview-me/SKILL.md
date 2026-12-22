---
name: interview-me
description: Interview the user and build an enhanced prompt from the answers. Asks a few open questions in chat, puts the other choices in a Forkdeck window, then writes the prompt. Use when the user says "interview me", "help me write a prompt", "improve my prompt", or "enhance this prompt".
---

# Interview me

Build a better prompt from a short interview. Write in short sentences and active voice.

## Step 1: ask the open questions

Ask these in chat, in one message. Skip a question that the user already answered.

1. What is the goal? What must the result do?
2. Which model or tool gets the prompt?
3. Can you paste a sample of good output? "No" is a valid answer.

Wait for the answers.

## Step 2: build the decisions

Make 6 to 12 decisions from the choices that stay open. Use only the choices that change the prompt, for example:

audience, output format, tone, length, strictness, examples, role, context to include, out-of-scope items, behavior on unclear input, verification of the result.

Give 2 to 4 options for each decision. Put one recommended option on each, based on the answers from Step 1.

## Step 3: ask in Forkdeck

Make sure that the command exists: `command -v forkdeck`.

If it exists:

1. Run `forkdeck skill` and `forkdeck skill --schema`. Obey their output. It overrides the example below.
2. Write the input file to a new temporary directory.
3. Run `forkdeck open --input <file> --json`. Keep the `id`.
4. Tell the user the ID. Ask them to answer in the window, and to say "done". Tell them to write a custom answer in the note field. Do not wait in a loop.

Input example, with one decision:

```json
{
  "schema": "decidemux/v1",
  "title": "Prompt interview",
  "input": "Choices for the enhanced prompt",
  "decisions": [
    {
      "id": "D01", "title": "Output format", "statement": "Which format must the result have?",
      "sources": ["chat: interview"], "kind": "decision", "tier": "T2", "origin": "claude-proposed",
      "options": [
        { "key": "A", "label": "Markdown", "summary": "Headings and lists.", "reversibility": "easy",
          "recommended": true, "against": "Plain text tools show the markup.",
          "blast_radius": [{ "row": "Effect on prompt", "text": "Adds a format section" }] },
        { "key": "B", "label": "Plain text", "summary": "Paragraphs only.", "reversibility": "easy",
          "blast_radius": [{ "row": "Effect on prompt", "text": "Forbids markup" }] }
      ]
    }
  ]
}
```

The value of `schema` is `decidemux/v1`. Do not change it.

If `forkdeck` does not exist, ask in chat. Show a numbered list of the decisions with lettered options. Accept answers such as `1A 2C`. An unanswered item gets the recommended option.

## Step 4: read the answers

When the user says "done", run `forkdeck show <id> --json`. If `left` is not 0, tell the user which items wait. Read the picks and the notes from the file at `ledger`. A note overrides the option. Leave a deferred item out of the prompt.

## Step 5: write the prompt

Write the prompt in one code block. Include only the sections that have content:

- Role and context
- Task and goal
- Audience
- Constraints and out-of-scope items
- Output format, tone, and length
- Example of good output
- Behavior on unclear input, and how to verify the result

Match the style to the target model. Do not add requirements that the user did not give or pick. List your assumptions under the code block.

## Step 6: offer a revision

Ask what to change. Edit the prompt. Do not repeat the interview.
