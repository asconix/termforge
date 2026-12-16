# 0010: The TUI keybinding standard, one keymap per app

**Status:** accepted, 2026-12-16. Changes the paging keys of [ADR 0003](0003-vim-and-arrow-keys.md).

**Context.** [TUI-KEYBINDING-STANDARD.md](../TUI-KEYBINDING-STANDARD.md) is the interaction standard for all apps. termforge differed from it: `Enter` confirmed destructive dialogs, there was no action with a follow-up ("Connect & Open"), the footer and the help were written by hand beside the code that handles the keys, and nothing found conflicting bindings.

**Decision.** termforge implements the standard. [keys.md](../keys.md) has the keys and the deviations with their reasons.

- The standard's keys are the preferred ones and are shown. The letters apps already use (`q`, `/`, `r`, vim movement) stay as second keys.
- `keys::Keymap` is the registry: keys, fallbacks, context, label, enabled state and confirmation policy. It resolves keys and makes footer and help. `problems()` finds conflicts, `rebind` takes the user's keys.
- `widgets::Dialog` has named buttons and replaces `widgets::confirm`. Cancel is marked in destructive dialogs.
- `keyboard::Keyboard` negotiates the Kitty protocol. No action depends on it: each has a fallback, and labels name only what the terminal can send.
- `StatusLine::try_start` refuses a second task, and a held key doesn't repeat actions.

**Options considered.**

- *Only the letters.* They work everywhere, but differ from what the standard and most desktop programs use.
- *Only the standard's keys.* Breaks the habits of every existing app for nothing.
- *`Ctrl+D` and `Ctrl+F` keep scrolling.* Then delete and search would need exceptions in the two places where people look for them first.
- *Keep the document and the old `keys.md` as two descriptions.* They would drift. The document is the specification and stays as written; `keys.md` is the implementation.

**Consequences.**

- `Ctrl+D` and `Ctrl+F` mean something else than before. In an app that doesn't offer delete, `Ctrl+D` does nothing.
- `keys::action` has new actions, so a `match` without `_` needs arms for them.
- A help written by hand (`Help::render` with sections) still works but can be wrong. Apps move to a keymap when they are next changed.
