# Keys

The specification is [TUI-KEYBINDING-STANDARD.md](TUI-KEYBINDING-STANDARD.md). This page says how termforge implements it: the keys in effect, the API, and [where it deviates](#deviations-from-the-standard) ([ADR 0010](adr/0010-keybinding-standard.md)).

Keys are bound to actions, never to code. An app's bindings are in one `keys::Keymap`, which resolves keys by context and makes the footer and the help, so those can't differ from what the keys do.

## Standard keys

The first key is the preferred one, shown in the footer. The others always work too.

| Action | Keys | Notes |
|---|---|---|
| `Confirm` (primary) | `Enter` | The normal action on the selected item |
| `Extended` | `Shift+Enter` | The primary action and a follow-up its label names. Only where offered; needs a [second key](#terminals) |
| `Submit` | `Ctrl+Enter`, `Ctrl+S` | In a form (`keys::FORM`) |
| `Back` (cancel) | `Esc` | Close overlay → clear search/filter → leave detail → focus first panel. **Never quits** |
| `Toggle` | `Space` | Select item; in live views: pause / resume |
| `Save` | `Ctrl+S` | Offered by the app |
| `Create` | `Ctrl+N` | Offered by the app |
| `Edit` | `Ctrl+E` | Offered by the app |
| `Delete` | `Ctrl+D` | Offered by the app. Always asks first |
| `Refresh` | `Ctrl+R`, `r` | |
| `Search` | `Ctrl+F`, `/` | `Enter` keeps the filter, `Esc` clears it |
| `NextMatch`, `PrevMatch` | `n`, `N` | |
| `Yank` | `y` | Copy. A toast says what was copied |
| `Increase`, `Decrease`, `Reset` | `+`, `-`, `=` | Zoom, rate, interval: whatever "amount" the view has |
| `Up`, `Down`, `Left`, `Right` | arrows, `k j h l` | In trees left and right collapse and expand |
| `Top`, `Bottom` | `Home End`, `g G` | |
| `PageUp`, `PageDown` | `PgUp PgDn`, `Ctrl+B` (up) | |
| `HalfPageUp`, `HalfPageDown` | `{ }`, `Ctrl+U` (up) | |
| `FocusNext`, `FocusPrev` | `Tab`, `Shift+Tab` | Panels, fields, buttons |
| `View`, `PrevView`, `NextView` | `1`-`9`, `[ ]` | Views are numbered in the header |
| `Help` | `?`, `F1` | `?`, `Esc` or a quit key closes it |
| `Prerequisites` | `!` | In apps that have the check |
| `CycleTheme` | `T` | Next Kvile variant |
| `Quit` | `Ctrl+Q`, `q` | Asks first if there is unsaved work |
| | `Ctrl+C` | Quits now, always, even in dialogs and text input |

"Offered by the app": the action is off until `keymap.offer(&action, true)`. Off means its key does nothing and it isn't in the help.

A held key repeats only movement and amounts. Everything else acts once per press.

## App keys

- An item's own actions may have a letter besides the standard key (`Ctrl+D d`). Use any letter not in the table, lowercase first. `Shift`+letter is for the reverse or stronger form (`s` sort, `S` reverse sort), never for a destructive action that skips its confirmation.
- Pick the mnemonic letter (`s` sort, `f` follow, `e` edit, `d` delete, `a` add, `o` open externally, `p` pin, `m` mark, `w` wrap, `c` columns).
- The 4-6 most used keys of a view are in the footer (`Entry::hint`, `Keymap::name`), the primary action first. All are in the help.
- Destructive actions ask first: `Entry::confirm` makes the key resolve to `Resolved::Confirm`, so it can't be forgotten.

## The keymap

```rust
enum Cmd { Std(Action), Sort, Connect }

let mut map = Keymap::new(
    vec![
        Entry::new(Cmd::Sort, "sort", "sort", "s").context("hosts").group("Hosts").hint(),
        // An own entry with a standard id replaces it.
        Entry::new(Cmd::Std(Action::Delete), "delete", "delete host", "Ctrl+D d").context("hosts").confirm(),
    ],
    Cmd::Std,
);
map.name("hosts", &[Cmd::Std(Action::Up), Cmd::Std(Action::Down)], "move"); // in the footer

match map.resolve(&["hosts", GLOBAL], &key) {
    Resolved::None => {}
    Resolved::Action(cmd) => app.run(cmd),
    Resolved::Confirm(cmd) => app.ask(cmd),
    Resolved::Disabled(_, why) => app.status.report(Level::Warn, why),
}

status.render(f, footer, &theme, map.hints(&["hosts"]), tick);
help.render_keys(f, area, &theme, &map.help(&["hosts", GLOBAL]));
```

- **Contexts** are active from the most specific to `GLOBAL`. The first that binds the key wins. Leave `GLOBAL` out where the screen below must not react.
- **Conflicts:** `map.problems()` finds the same key on two actions in overlapping contexts, keys no terminal can be relied on for, and actions without a fallback. Assert in a test that it is empty. `Entry::overrides` marks a key that is meant to be taken, such as `Tab` completing text.
- **The user's keys:** `map.rebind("sort", "Ctrl+G z")` for each line of the app's configuration. It changes nothing if there is a problem, and the error says what to change. Help, cancel and quit must keep a key.
- **Disabled:** `map.disable(&cmd, Some("no host selected"))` whenever the state changes. The key then can't start it and the footer drops it.

## Dispatch order

```rust
for key in keys::expand(key) {           // Alt-x → Esc, x
    if !keys::is_press(&key) { continue } // a release is not a press
    if keys::is_force_quit(&key) { quit } // 1. Ctrl+C
    if overlay_open { overlay.on_key(&key); continue } // 2. dialog, help, text input: swallow everything
    match map.resolve(&[widget, screen, GLOBAL], &key) { ... } // 3. widget, screen, global
}
```

An app without a keymap of its own matches on `keys::action(&key)`, the standard map alone.

## In dialogs

| Keys | Action |
|---|---|
| `Tab`, `Shift+Tab`, `← →` | Move between the buttons |
| `Enter` | Press the marked button |
| `Esc`, `n` | Cancel |
| `y` | The action |
| `Shift+Enter`, `o` | The action with its follow-up, if there is one |

The action is marked at first; in a destructive dialog cancel is.

## In text input

Editing comes first: no global key works here except `Ctrl+C`.

| Keys | Action |
|---|---|
| `Enter`, `Ctrl+Enter`, `Ctrl+S` | Submit (nothing while the text is empty or can't be used) |
| `Esc` | Cancel |
| `← →`, `Home End` / `Ctrl+A Ctrl+E` | Move in the text |
| `Backspace`, `Delete` | Delete a character |
| `Ctrl+W`, `Ctrl+U` | Delete the word, everything before the cursor |

## Terminals

Most terminals send the same byte for `Enter`, `Shift+Enter` and `Ctrl+Enter`. `keyboard::Keyboard::enable()` asks for the Kitty keyboard protocol, which tells them apart, and the labels then name the keys this terminal can really send.

```rust
let terminal = ratatui::init();
let keyboard = Keyboard::enable();
let result = run(terminal);
drop(keyboard); // before restore: terminals keep the setting per screen
ratatui::restore();
```

It is also undone on a panic and while a prerequisites fix has the terminal. `TERMFORGE_KEYBOARD=legacy` turns it off. `TERMFORGE_KEY_NOTATION=unicode` writes `⇧↵` instead of `Shift+Enter`.

| Tested | Result |
|---|---|
| tmux (no protocol) | `Shift+Enter` acts as `Enter`; the dialog names `o` instead |
| A test terminal that answers like Kitty | `Shift+Enter` works; the setting is undone on quit, on a panic and around a fix |
| A terminal that doesn't answer the query | Falls back like tmux |

Not tested: real Kitty, Ghostty, WezTerm, iTerm2 or Windows Terminal windows, and SSH.

## Never bind

`Chord::unusable` refuses these.

| Keys | Why |
|---|---|
| `Ctrl+C` | Always quits |
| `Ctrl+Z`, `Ctrl+\` | Suspend or end the process while a command has the terminal |
| `Ctrl+H/I/J/M/[` | Same bytes as Backspace, Tab, Enter, Esc in many terminals |
| `Alt+<key>` | Unreliable on macOS, where Option types characters. termforge reads Alt-x as `Esc` then `x` (`keys::expand`), because that's what a fast `Esc x` looks like |
| `Ctrl+Shift+<key>`, modified `Enter` | Only with a second key: most terminals can't tell them apart |

`Ctrl+S` and `Ctrl+Q` are fine: a TUI's raw mode turns the terminal's flow control off. If something in between still takes them, `q` quits and `Ctrl+Enter` or `Enter` submits.

## Deviations from the standard

| Standard | termforge | Why |
|---|---|---|
| `Alt+O` as the fallback for `Shift+Enter` in the VPN dialog | `o` in every dialog with a follow-up | `Alt+O` types `ø` on macOS, and elsewhere looks like `Esc` then `o`, which would cancel the dialog |
| Text editing before global shortcuts | Except `Ctrl+C` | There must always be a way out |
| `Ctrl+D` delete, `Ctrl+F` search | As the standard says, so they no longer scroll. `{ }` is half a page, `PgUp PgDn` a page | One key, one action. `Ctrl+D` by reflex opens a dialog with cancel marked |
| Preferred keys only | The letters `q / r` and `h j k l g G` stay as second keys | Existing functionality; they work in every terminal |
| `REPORT_ALL_KEYS_AS_ESCAPE_CODES` | Not requested | Modified `Enter` doesn't need it, and it turns plain typing into escape codes |
| Action names `Primary`, `Cancel`, ... | `Confirm`, `Back` | The names apps already match on |
| User overrides | The API (`rebind`); overlays keep the standard keys | termforge has no configuration file: the app reads its own |
