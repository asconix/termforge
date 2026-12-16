# Changelog

Releases are git tags (`vX.Y.Z`); apps pin one ([ADR 0004](docs/adr/0004-git-dependency-with-tags.md)). Before 1.0 a minor release may need changes in apps: each entry says which.

## v0.4.0 (2026-12-16)

termforge follows the [TUI keybinding standard](docs/TUI-KEYBINDING-STANDARD.md) ([ADR 0010](docs/adr/0010-keybinding-standard.md), [keys.md](docs/keys.md)).

- `keys::Keymap`: one registry for an app's bindings, with contexts, fallbacks, conflict check and user rebinding. Footer and help are made from it. **Apps:** move bindings there; the old `Binding`, `Section` and `keys::action` still work.
- New keys: `Ctrl+Q`, `Ctrl+R`, `Ctrl+F` beside `q`, `r`, `/`; `Ctrl+S`, `Ctrl+N`, `Ctrl+E`, `Ctrl+D`, `Shift+Enter`, `Ctrl+Enter` for the new actions `Save`, `Create`, `Edit`, `Delete`, `Extended`, `Submit`. **Apps:** `Ctrl+D` and `Ctrl+F` no longer scroll (`{ }`, `PgUp PgDn` do); check own `Ctrl` keys for clashes; add arms where `Action` is matched without `_`.
- `widgets::Dialog`: named buttons, an action with a follow-up, cancel marked when destructive. **Apps:** replaces `widgets::confirm`, which is gone.
- `keyboard::Keyboard`: tells `Shift+Enter` from `Enter` where the terminal can. **Apps:** enable it after `ratatui::init()`, drop it before `ratatui::restore()`.
- `StatusLine::try_start`: refuses a second task while one runs.
- Labels in footer, help and dialogs start with a capital, and keys are written `Ctrl+S`. **Apps:** tests that compare them need the new text. `Binding` is no longer `Copy`, and `keys::STANDARD_HELP`, `RESERVED` and `AVOID` are gone (`keys::standard()`, `Chord::unusable`).

## v0.3.0 (2026-12-16)

- `widgets::StatusLine`: the footer row with the running task, its progress and its result ([ADR 0009](docs/adr/0009-status-line-and-input-widgets.md)). **Apps:** draw it in place of `widgets::footer` and report tasks through it; see [adoption.md](docs/adoption.md#status-line-and-input).
- `widgets::Input`: a dialog with one line of text, a live note on what it means, and a danger variant for typed confirmations. **Apps:** use it for every prompt.
- Docs: [ADR 0008](docs/adr/0008-status-line-or-dialog.md) is stricter: every app has a status line for tasks, progress and results, and everything that needs input opens an overlay, small yes/no questions included. **Apps:** move prompts out of the footer row; only the search bar stays.

## v0.2.0 (2026-12-15)

- `preflight`: the prerequisites check at start, an overlay with numbered, grouped points, advice, and shell fixes to run or copy by key or mouse ([ADR 0007](docs/adr/0007-prerequisites-check.md)).
- `clipboard::copy`.
- `!` is a standard key (`Action::Prerequisites`). **Apps:** free `!` if it means something else, and add an arm where `Action` is matched without `_`. To add the check, see [adoption.md](docs/adoption.md#prerequisites-check).
- Docs: status line for what happened, dialog for what needs a decision ([ADR 0008](docs/adr/0008-status-line-or-dialog.md)). **Apps:** turn "press x to fix" hints into a dialog that fixes the cause and resumes the action.
- Docs: termforge is public; apps fetch it over HTTPS with no access setup ([ADR 0006](docs/adr/0006-public-repository-over-https.md)). Apps on the SSH URL switch to `https://github.com/asconix/termforge.git` and can drop `git-fetch-with-cli` and the CI deploy key.

## v0.1.1 (2026-12-14)

- Unfocused borders are visible: ramp step 6 (Kontrast: step 7) instead of Kvile's border color ([ADR 0005](docs/adr/0005-visible-borders.md)). Apps change nothing.
- `docs/adoption.md`: the CI snippet uses `webfactory/ssh-agent@v0.10.0`.

## v0.1.0 (2026-12-14)

First release.

- `Theme`: Kvile roles for Natt, Skumring, Dag and Kontrast in truecolor, ANSI and no color; `Theme::detect`, `Theme::on` for text on a colored ground.
- `keys`: the standard key map, `expand` for Esc read as Alt, the help sections.
- `layout` and `widgets`: frame, header (the status gives way to the views on narrow screens), footer, panels (`panel_dense` without padding), scrollbar, search bar, scrollable two-column `Help`, `confirm`, `Toast`, empty, loading and error states, too-small screen.
- Gallery app with every element.
