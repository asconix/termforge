# 0009: One status line, one input dialog

**Status:** accepted, 2026-12-16

**Context.** [ADR 0008](0008-status-line-or-dialog.md) says that feedback goes in the status line and that everything the user has to answer or type opens an overlay. Until now each app had to build both itself, so they would differ in wording, keys and timing.

**Decision.** `widgets::StatusLine` and `widgets::Input` implement the rule.

- **`StatusLine`** is drawn in place of `footer`. It knows one running task and one result. A result covers the task until it expires, then the task comes back. `? help  q quit` is always there.
- A task shows a percentage if its progress is known. Counts go in its text ("Copying 3 of 12 files…"). A text that is too long is cut; the percentage stays.
- **`Input`** is a dialog with one line of text. While it is open every printable key is text. `Enter` submits, `Esc` cancels, and the line-editing keys of a shell work (`docs/keys.md`).
- The app says at each change what the text means, or why it can't be used. `Enter` on text that can't be used keeps the dialog open and marks the reason. The reason is muted until then: half-typed text is not an error.
- The typed confirmation of a destructive action (a host name) is the same dialog in the error color.

**Options considered.**

- *A list of running tasks.* One row shows one task well. An app with several running at once shows the list in a panel and the most important one here.
- *A form with several fields.* No app needs one yet, and one question at a time is easier to follow.
- *Close on `Enter` and report bad text in the status line.* The user would have to open the dialog and type it all again.
- *Pass a validation function.* It often needs the app's data, which it would have to borrow for as long as the dialog is open.

**Consequences.**

- An app that only draws on input has to redraw on a tick while `StatusLine::active()`, or the spinner stands still and results stay.
- Prompts in the footer row go. The search bar stays there (ADR 0008).
