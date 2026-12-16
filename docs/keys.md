# Keys

One key map for every app. It is in `termforge::keys`, so apps match on `Action`s instead of raw keys for everything standard.

## Standard keys

| Keys | Action | Notes |
|---|---|---|
| `q` | Quit | Asks first if there is unsaved work |
| `Ctrl-c` | Quit now | Always works, even in dialogs and text input |
| `?` / `F1` | Help overlay | `?`, `Esc` or `q` closes it; movement keys scroll it |
| `Esc` | Back | Close overlay → clear search/filter → leave detail → focus first panel. **Never quits** |
| `↑↓` / `j k` | Up, down | |
| `←→` / `h l` | Left, right | In trees: collapse, expand |
| `g G` / `Home End` | Top, bottom | |
| `Ctrl-u Ctrl-d` | Half page | |
| `PgUp PgDn` / `Ctrl-b Ctrl-f` | Page | |
| `Tab` / `Shift-Tab` | Next, previous panel | |
| `1`-`9` | Go to view n | Views are numbered in the header |
| `[ ]` | Previous, next view | |
| `Enter` | Open, drill in, confirm | |
| `Space` | Toggle | Select item; in live views: pause / resume |
| `/` | Search or filter | `Enter` keeps the filter, `Esc` clears it |
| `n N` | Next, previous match | |
| `r` | Refresh, reload | |
| `y` | Copy (yank) | Shows a toast saying what was copied |
| `+ - =` | More, less, reset | Zoom, rate, interval: whatever "amount" the view has |
| `T` | Next Kvile variant | |
| `!` | Prerequisites check | In apps that have one. Inside it `Enter` runs the chosen command, `y` copies it, `r` checks again |

## App keys

- Use any letter not in the table above, lowercase first. `Shift`+letter is for the reverse or stronger form of the lowercase action (`s` sort, `S` reverse sort), but never for a destructive action that skips its confirmation.
- Pick the mnemonic letter (`s` sort, `f` follow, `e` edit, `d` delete, `a` add, `o` open externally, `p` pin, `m` mark, `w` wrap, `c` columns).
- Every app key appears in the help overlay under the app's own section, and the 4-6 most used keys for the focused view appear in the footer.
- Destructive keys always open a confirmation dialog.

## Never bind

| Keys | Why |
|---|---|
| `Ctrl-s`, `Ctrl-q` | Flow control (XON/XOFF) in many terminals |
| `Ctrl-z` | Suspend |
| `Ctrl-\` | SIGQUIT |
| `Ctrl-h/i/m/[` | Same bytes as Backspace, Tab, Enter, Esc |
| `Alt-<key>` | Unreliable on macOS. termforge reads Alt-x as `Esc` then `x` (`keys::expand`), because that's what a fast `Esc x` looks like to the terminal |
| `Ctrl-Shift-<key>` | Indistinguishable from `Ctrl-<key>` in most terminals |

## Dispatch order

```rust
for key in keys::expand(key) {           // Alt-x → Esc, x
    if !keys::is_press(&key) { continue } // Windows sends releases too
    if keys::is_force_quit(&key) { quit } // 1. Ctrl-c
    if overlay_open { overlay.on_key(key); continue } // 2. topmost overlay swallows everything
    if app.on_key(key) { continue }        // 3. app keys for the focused view
    match keys::action(&key) { ... }       // 4. standard actions
}
```

Text input (search, forms) is an overlay: while it is open, letters are text, so `q` types a q. In other overlays (help, dialogs) `q` closes the overlay; it never quits from one.

## In text input

| Keys | Action |
|---|---|
| `Enter` | Submit (nothing while the text is empty or can't be used) |
| `Esc` | Cancel |
| `←→`, `Home End` / `Ctrl-a Ctrl-e` | Move in the text |
| `Backspace`, `Delete` | Delete a character |
| `Ctrl-w`, `Ctrl-u` | Delete the word, everything before the cursor |

## In dialogs

| Keys | Action |
|---|---|
| `y` / `Enter` | Confirm |
| `n` / `Esc` | Cancel |
