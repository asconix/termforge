# Layout and text

## The frame

```
 app │ 1 Hosts  2 Logs  3 Metrics                     ● live · natt · truecolor   ← header, 1 row, surface
╭ Panel ──────────────╮╭ Panel ─────────────────────────────────────────────╮
│                     ││                                                     │     ← body
╰─────────────────────╯╰─────────────────────────────────────────────────────╯
 Up/Down Move  Space Mark  Ctrl+F Search                  ? Help  Ctrl+Q Quit   ← footer, 1 row, surface
```

- **Header:** app name (bold), `│`, numbered views (active one in accent), and a right-aligned status: connection or run state, then anything global, separated by ` · `. On narrow screens inactive views shrink to their numbers; if even that does not fit, the status is hidden (the views are how you get around, so they win).
- **Footer:** hints for the focused view on the left, most important first (they drop from the end when space runs out). Help and quit are always on the right. Each is a key and a label with a capital: `Enter Connect`. They come from the app's [keymap](keys.md#the-keymap), not from text in the view. While a task runs or just ended, its status takes the place of the hints ([Overlays](#overlays)). While searching, the search bar replaces the footer.
- **Body:** panels. Never draw outside the frame except overlays.
- `termforge::layout::frame(area)` gives the three rects.

## Panels

- Rounded borders (`╭╮╰╯`), one column of horizontal padding, title on the top left as ` Title `.
- Dense data (wide tables, bars) that must fit 80 columns may drop the padding: `widgets::panel_dense`. Only where the column is really needed; it is the exception.
- Focused panel: accent border and accent bold title. Others: border color, muted title.
- Secondary info about the panel (counts, marked items, position) goes on the bottom border, right-aligned, dim: `╰──── 3 marked ╯`.
- Scrollbar on the right border only when the content overflows.
- Every panel that loads data has three states besides data: **empty** (what would be here and how to get it), **loading** (spinner and what is loading) and **error** (`✗` what failed, why, and which key retries). The `widgets::{empty, loading, error}` functions draw them.

## Sizes

- Minimum 60×16 by default (`layout::MIN_WIDTH/HEIGHT`). Below that, show `widgets::too_small` instead of a broken layout.
- Design for 80×24 first, then let panels grow. Fixed-width columns for things with a natural width (names, numbers), `Fill` for the rest.
- Lists next to a detail panel: list 30-40 columns, detail fills.

## Overlays

From bottom to top: toast, dialog or input, help, prerequisites. Only one of the last three at a time.

**Status line for feedback, overlay for everything that needs input** ([ADR 0008](adr/0008-status-line-or-dialog.md)). Every app reports the task being executed, its progress and its result in the status line: the footer row, in place of the hints on the left. Questions, confirmations, choices and text to enter open an overlay, however small. No questions and no "(press v to connect)" hints in the status line. Only the search bar stays in the footer row, since it filters the view above it.

- **Help** (`?`, `widgets::Help`): sized to its content, two columns when it's too tall for one, scrolling with the movement keys (and saying "↓ more") when it's still too tall. App sections first, then standard ones. Keep app descriptions short (about 20 characters) so two columns fit 80.
- **Prerequisites** (`!`, `preflight::Preflight`): opens by itself at start when something required is missing ([ADR 0007](adr/0007-prerequisites-check.md)). Numbered points in groups, each group with its count (`1 of 2`). Met ones are one line; missing ones say what they are for and what to do, then the shell command with `▶ run` and `⧉ copy`. The border has the color of the worst point. Advice is concrete: name the thing, the place and the step ("Create a token under Settings, Access"), not "check your configuration".
- **Status line** (`widgets::StatusLine`, drawn in place of `footer`): a running task is a spinner, what is done ("Copying 12 files…") and the percentage if it is known. It ends in a result: 3 s for info and ok, 6 s for warn and err. One task and one result at a time; with several tasks, show the list in a panel and the most important one here ([ADR 0009](adr/0009-status-line-and-input-widgets.md)).
- **Input** (`widgets::Input`): a dialog, max 64 columns, with one line of text. Title says what is asked for ("Go to block"), body what to type. Under the field a live note says what the text means (`→ the last 500 lines`) or why it can't be used; `Enter` then keeps the dialog open and marks the reason with `✗`. Start from a useful value, or show an example as placeholder. The error color confirms something destructive by typing its name.
- **Dialog** (`widgets::Dialog`): 52 to 64 columns. Title is a question ("Delete snapshots?") or names the matter ("Connect to VPN"), body says what happens and what is lost. Buttons name what they do, never "Yes": `[ Cancel ]  [▸Connect ]  [ Connect & Open ]`. The marked one has a `▸` as well as a color, and the keys are below. Destructive ones use the error color and start on cancel.
- **Action with a follow-up** ("Connect & Open"): only where it is useful, and the label names both parts. The follow-up starts once the first part is confirmed, never after a failure. If only the follow-up fails, say what did work and offer to repeat just that part; don't undo the first.
- **A button that can't be pressed now** (`Dialog::disable`) is dim, and the dialog says why.
- **Dialog for a stopped action**: the title names what is missing ("VPN required"), the body gives the reason and the current state. The action button fixes the cause and then resumes the action by itself, and its label says both ("Connect and open"). `Esc` / `n` cancels and the status line says "Cancelled." If the fix fails, drop the action and report the error in the status line. Background events don't dismiss or reopen the dialog while the fix runs.
- **Toast**: bottom right of the body. For a small result that had no task ("Copied ember"). 3 s for info and ok, 6 s for warn and err. Persistent problems go in the panel itself, not in a toast.

## Lists and tables

- Selected row: `▸ ` prefix plus selection background (focused) or raised background (unfocused).
- Multi-select: `[x]` / `[ ]` in front, marked ones in `accent_alt`. `Space` toggles.
- Table headers: muted bold. Sorted column gets `▲`/`▼`.
- Numbers right-aligned, with units in the header (`CPU %`) or after the number with a space (`23.4 %`, `412 ms`).
- Thousands separated with a thin space: `15 002`.
- Label/value pairs: labels muted and right-aligned, values in `fg`.

## Text

- Sentence case everywhere: "Delete snapshots?", not "Delete Snapshots?".
- Short and specific. Errors say what failed and why: "Couldn't reach ember: connection refused (10.0.4.17:22)".
- Timestamps: `2026-12-14 08:41:07` (ISO, local time), relative ("3 min ago") only where recency matters more than the time.
- Truncate with `…`, never wrap table cells.
- Glyphs are in `termforge::symbols`: they exist in JetBrains Mono and common system fonts. No Nerd Font icons. One exception: `⧉` comes from a system font, so the word "copy" always follows it.

## Motion

- Redraw on input and on a tick (default 80 ms for live views, or only on input for static ones).
- The braille spinner (`symbols::spinner(tick)`) is the only animation.
- Live data views pause with `Space` and show `⏸ paused` in the header.
