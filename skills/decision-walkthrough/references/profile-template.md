# Project Profile Template

A project profile tells the skill about one project. Save it at `.claude/decision-walkthrough.md` in the project root. The skill reads it in Step 0. It overrides the defaults.

Keep the profile under 80 lines. Link to documents. Do not copy them.

## Sections

```markdown
# Decision walkthrough: project profile

## Ledger

- Path for a speckit feature: <path pattern>
- Path for anything else: <path pattern>
- Index to update when a ledger is created: <file, or "none">

## Ticket

- Format: <pattern, for example PROJ-<number>>
- Where to put it: <ledger header, commit title>
- If no ticket applies: <ask | leave blank>

## Authorities (conflict scan)

Files that outrank an answer. Scan each one.

- <path or glob>: <what it holds>

## Blast radius dimensions

Name the things that an option can touch. Use these in every blast radius block.

- <dimension>: <how to measure it, with a read-only command>

## One-way list

Changes that are always one-way. Always ask the lock-in prompt for them.

- <change>: <why>

## Record rules

- ADR: <when an answer also needs an ADR, and where>
- Commit policy: <never commit | commit allowed>
- Documentation rules: <language, footer, index>

## Out of scope

- <items that the skill must skip, for example retired modules>
```

## Writing a good profile

- Name measuring commands that are safe to run. Read-only only.
- List every authority. A missing authority means a missed conflict.
- Keep the one-way list short and exact. A long list makes every prompt feel urgent.
