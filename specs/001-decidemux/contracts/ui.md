# UI contract

Visual language: Material Design 3, hand-built. No UI library, no npm package, no font or icon download (constitution III and VII). Dark and light themes follow `prefers-color-scheme`, with a toggle key.

## Design system

- **Tokens** live in one file, `web/src/styles/tokens.css`. A contrast test (`web/tests/contrast.test.ts`) checks every text-on-surface pair: 4.5 or more, or 3 for large text and icons.
- **Color roles**: primary, on-primary, primary-container, on-primary-container, secondary-container, tertiary, error, error-container, surface, surface-container-low, surface-container, surface-container-high, on-surface, on-surface-variant, outline, outline-variant, inverse-surface, scrim. Light and dark come from one calm indigo seed.
- **Shape scale**: 4, 8, 12, 16, 28 px.
- **Elevation**: levels 0 to 3, a tonal surface plus a shadow.
- **State layers**: hover 8%, focus 10%, pressed 12%.
- **Type**: MD3 scale (headline, title, body, label). The font stack is system fonts and lists Roboto first. Body is 16 px with 1.5 line height. The statement is 20 px. Line length is at most 70 characters.
- **Icons**: inline SVG, hand-built.

## Layout

1. **App bar** (top, 64 px): app mark and session title on the left. In the middle, the counter `4 of 11` and a thin segmented progress bar. On the right, icon buttons: legend (opens a popover with the status legend, so the legend is not a permanent row), help, theme, and Finish (closes the session).
2. **Rail** under the app bar: a horizontally scrollable stepper of 40 px chips. A chip shows a status icon and the ID. The current chip expands to show its title and uses the secondary-container color. Above 24 items, chips group into collapsible sections with count badges. The current section is open.
3. **Content**: one centered column up to 840 px. At 1200 px and wider, reserve a 360 px right column for the Ask AI panel. Render it only when the server state says AI is available.
4. **Decision header**: overline `D02 · Decision · T3`, headline title, and one status chip. The status word appears once on the screen.
5. **Statement**: a tonal quote card with a quote icon and the larger body size. Sources are assist chips in monospace. Evidence is supporting text with `measured` or `estimated` tag chips. "Why this exists" is an expandable section.
6. **Options**: selectable outlined cards in a responsive grid of 1 to 4 columns. Each card has a key cap, label, summary, reversibility chip (icon plus text), a Recommended badge, and the blast-radius rows as a compact definition list (3 rows, then a "More" toggle). The recommended card gets a primary-container outline. A segmented button "Cards | Table" switches to the full comparison table with a sticky first column. A pick on an easy or costly option saves at once and shows a snackbar with Undo. A one-way option opens the confirm dialog.
7. **Action bar** (sticky bottom, elevation 2): Previous (text button), Defer (tonal button), Next open item (filled button). Each button shows its key cap.
8. **Snackbar**: MD3 snackbar, bottom center, inverse-surface, with the message, an Undo text button, and a close button.
9. **Dialogs**: MD3 dialog (28 px radius, scrim, icon, headline, text buttons) for confirm, defer form, and help.
10. **Close screen**: a headline and a row of three stat cards (Decided, Deferred, Moot or Implied). Grouped lists have leading status icons and a trailing chosen-option chip. Deferred items are cards with owner and blocks. The "next step" choices are an MD3 radio list, with one filled button. The ledger path is a chip with a copy icon button.
11. **Responsive**: under 840 px the layout is one column, the rail scrolls, and the action bar stays. Every touch target is at least 48 px. Every control has a visible focus ring.
12. **States**: empty, loading, and error each have a designed state.

## Keys (FR-022, constitution VI)

Every action has a key. `?` shows this list in the UI.

| Key | Action |
|---|---|
| `1` to `9` | Pick option A to I. A one-way option opens the confirm dialog. |
| `d` | Defer. Opens a small form: owner (required), blocks (prefilled). |
| `u` | Undo the active answer of the current item |
| `←` / `→` | Previous or next item |
| `n` | Next item that needs an answer (`pending`, `implied`, `stale`, `conflict`) |
| `g` then an ID | Go to an item. Example: `g D07` then `Enter`. |
| `a` / `r` | Accept or reject the implied answer of the current item |
| `q` | Focus the Ask AI input |
| `e`, `w`, `b`, `o`, `m` | Quick chips: explain, what if, what breaks, who is affected, more detail |
| `t` | Move through glossary terms. `Enter` opens the definition. |
| `c` | Open the close screen |
| `T` | Switch theme |
| `Esc` | Close a dialog or a popover |
| `?` | Show the key list |

Keys do nothing while focus is in a text field, except `Esc`.

## One-way confirm dialog (FR-033)

The dialog lists each `irreversible` line of the option. The user types the option key and presses `Enter`. The pick is saved only then. `Esc` cancels with no write.

## Rail (FR-007 to FR-011)

States, shapes, and labels are in `data-model.md`, Rail state model. Each chip has an `aria-label` such as "D05, implied B by D03". The app bar counter reads `4 of 11 · 7 left` to assistive tools. Status stays encoded by shape and label as well as color. Hover or keyboard focus shows the title and highlights upstream and downstream items.

## Motion (FR-040)

Motion lasts 200 to 300 ms with the emphasized easing. After each pick, the changed chips pulse once (300 ms). If `prefers-reduced-motion: reduce` is set, no animation runs and all motion is off. The toast still lists the changes.

## Text

All UI strings follow the Simple English rules (FR-041). Strings live in `web/src/lib/text.ts`, one place for review.
