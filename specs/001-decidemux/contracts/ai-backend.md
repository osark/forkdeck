# AI backend contract

The server starts the AI only through this interface (FR-029). Another agent can replace `ClaudeBackend` with no change to the server.

```go
package ai

type Request struct {
    SessionDir string           // sessions/<id>, for card-only mode
    Decision   session.Decision // the card
    Question   string           // final question text
    ResumeID   string           // fork or card-only session ID from an earlier turn; empty on the first turn
    Source     *session.Source  // nil means card-only
}

type Event struct {
    Kind      string // "start", "delta", "done", "error"
    Text      string // delta text, or the full reply on "done"
    SessionID string // set on "start": the ID to resume next time
    Mode      string // "fork" or "card-only", set on "start"
    Err       error  // set on "error"
}

type Backend interface {
    // Ask starts one question. It closes the channel after "done" or "error".
    // A cancel of ctx kills the process group.
    Ask(ctx context.Context, req Request) (<-chan Event, error)
}
```

The server owns the reply check (`replycheck.Check`) and the chat file. A backend returns text only.

## `ClaudeBackend` command lines

`claude` is the default. `DECIDEMUX_AI_CMD` overrides the path. The rules text comes from `internal/ai/prompt.go`.

Shared flags (`$RO`):

```sh
RO=(--tools "Read,Grep,Glob" --allowed-tools "Read,Grep,Glob"
    --permission-mode dontAsk --permission-prompts none
    --strict-mcp-config --disable-slash-commands)
OUT=(-p --verbose --output-format stream-json --include-partial-messages)
```

| Case | Working directory | Command |
|---|---|---|
| First question, source session exists | `source.cwd` | `claude "${OUT[@]}" --resume <source_id> --fork-session "${RO[@]}" --append-system-prompt "<rules>" "<question>"` |
| First question, no source session | `sessions/<id>/ai/` | `claude "${OUT[@]}" --session-id <new uuid> "${RO[@]}" --append-system-prompt "<rules>" "<card + question>"` |
| Later question, same decision | Same as the first | `claude "${OUT[@]}" --resume <saved id> "${RO[@]}" --append-system-prompt "<rules>" "<question>"` |
| Source session missing (resume fails) | `sessions/<id>/ai/` | Falls back to the card-only command. The panel says "Source session not found. The AI sees the card only." |

## Stream parsing

The backend reads stdout line by line. Each line is one JSON object. It uses these fields only:

| Line `type` | Use |
|---|---|
| `system` with `subtype: "init"` | `session_id` becomes `Event.SessionID` on `start` |
| `stream_event` with `event.type: "content_block_delta"` and `event.delta.type: "text_delta"` | `event.delta.text` becomes a `delta` |
| `result` | `result` text becomes `done`. If `is_error` is true, send `error`. |

Unknown lines are ignored. Stderr is kept (last 4 KiB) for the error message. A non-zero exit without a `result` line sends `error`.

## Prompt rules (`--append-system-prompt`)

```text
You answer questions about one decision for a person who must decide.
Explain facts, terms, and trade-offs in plain English.
Do not pick, rank, or recommend an option.
If asked which option is best, say what each option is good for and what it costs.
Do not edit files. Do not run commands.
End each reply with: "The choice is yours."
```

## Question templates for quick chips

| `quick` | Question text |
|---|---|
| `explain` | Explain this decision in simple words. What does each option mean? |
| `what_if` | What happens if I pick option `<key>`? (the chip asks for a key) |
| `what_breaks` | What can break with each option? |
| `who_affected` | Who or what else is affected by this decision? |
| `more_detail` | Give more detail on the statement and the evidence. |
| `term` | Explain the term "`<term>`" in the context of this decision. |

Each question starts with a short card header: ID, title, statement, and option keys and labels.
