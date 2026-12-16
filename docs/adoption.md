# Moving an app to termforge

## Steps

1. Add the dependency, pinned to the latest tag ([ADR 0004](adr/0004-git-dependency-with-tags.md), [ADR 0006](adr/0006-public-repository-over-https.md)): `termforge = { git = "https://github.com/asconix/termforge.git", tag = "v0.3.0" }`. Nothing else is needed to build it, in CI either.
2. Create the theme once: `let theme = Theme::detect();` then apply `--theme`/`--color` flags on top. Keep it in the app state.
3. Replace every `Color::...` with a role (`theme.err`, `theme.muted()`, ...). See [color.md](color.md).
4. Replace the frame: `layout::frame`, `widgets::header`, `widgets::footer` (or a [status line](#status-line-and-input)), `widgets::panel`.
5. Put all bindings in one `Keymap` ([keys.md](keys.md#the-keymap)) and route keys through `keys::expand`, `keys::is_force_quit`, the open overlay, then `Keymap::resolve`. Add a test that `problems()` is empty. Turn the keyboard protocol on with `Keyboard::enable()`.
6. Keep a `widgets::Help` in the app state, route keys to `Help::on_key` while it is open and draw it last with `Help::render_keys`. Keep labels short (about 20 characters).
7. Give every data panel empty, loading and error states.
8. If the app needs anything outside itself, add the [prerequisites check](#prerequisites-check).
9. Run the app in all four variants and in `TERMFORGE_COLOR=ansi` and `NO_COLOR=1`.

## Status line and input

Keep a `widgets::StatusLine` in the app state and draw it where `footer` was, with the same hints:

```rust
status.start("Copying 12 files…");          // a task starts
status.progress(done, total);               // optional: shows a percentage
status.update("Checking the copies…");      // optional: its next step
status.finish(Level::Ok, "Copied 12 files"); // or Level::Err and why
status.report(Level::Info, "Cancelled.");   // a result without a task

status.render(f, fr.footer, &theme, &hints, tick);
```

An app that waits for input without a timeout needs one while `status.active()`, about 80 ms, or the spinner stands still.

For text to enter, keep an `Option<Input>` (with what it is for) and route every key to it after force quit, before the app's own keys:

```rust
let mut input = Input::new("Lines to show", "show").placeholder("e.g. 500");

match input.on_key(&key) {
    InputEvent::None => {}
    InputEvent::Changed => input.note(meaning(&input.text())), // Ok("the last 500 lines") or Err("not a number")
    InputEvent::Submit(text) => { /* close it, use the text */ }
    InputEvent::Cancel => { /* close it */ status.report(Level::Info, "Cancelled.") }
}
```

If the first value already needs a note or is refused (a typed confirmation), call `note` when you open it too. Draw it after the body: `input.render(f, f.area(), &theme)`.

## Prerequisites check

List what the app needs in one function. Group by topic, say what each is for, and give a command only if it really fixes the point and is safe to run twice. Choose the command for the platform (`cfg!(target_os = "macos")`).

```rust
fn checks() -> Vec<Check> {
    vec![
        Check::program("Tools", "just")
            .advice("Runs the project's recipes. Install it with Homebrew.")
            .fix("brew install just"),
        Check::new("Access", "SSH key", key.is_file())
            .detail(key.display().to_string())
            .advice("Needed to reach the hosts.")
            .fix("ssh-keygen -t ed25519"),
        Check::program("Tools", "delta").advice("Colors the diffs.").fix("brew install git-delta").optional(),
    ]
}
```

Keep `Preflight::new(checks())` in the app state and, if `summary()` gives a text, show it as a toast. Then:

1. Keys: while `preflight.open`, after force quit and before everything else, `outcome = preflight.on_key(&key)`. `Action::Prerequisites` calls `toggle()`.
2. Event loop: pass `Event::Mouse` to `preflight.on_mouse` while it is open; after each event `preflight.apply(outcome, &mut terminal, checks)?` and `preflight.sync_mouse()?`.
3. Draw it last: `preflight.render(f, f.area(), &theme)`.
4. Offer `Action::Prerequisites` in the keymap, so it is in the help.

The gallery does exactly this. Checks run at every start: look for files and programs, don't call the network.

## Updating termforge in an app

1. Read [CHANGELOG.md](../CHANGELOG.md) from the app's tag to the new one.
2. Set the new tag in the app's `Cargo.toml`, then `cargo update -p termforge`.
3. Make the changes the changelog asks for, and run the app through the checklist below.

To try an unreleased termforge change in an app, patch the dependency to a local checkout in the app's uncommitted `.cargo/config.toml` (ADR 0006), never in `Cargo.toml`.

## Lessons from migrations

- Pick app keys from the letters the standard map leaves free; write the old → new table in the app's own ADR.
- Old tests that assert on key names or rendered text need the new keys; tests that compare colors should take them from `Theme::default()` (Natt, truecolor), not hardcode them.
- An app whose layout is counted to fit 80 columns can use `panel_dense` and a lower minimum size; say so in its docs.
- A large app with many drawing functions doesn't need a theme parameter everywhere: set a thread-local `Theme` at the start of `draw` and read it in a small `theme` module of style functions. Tests then draw in the default theme on their own thread.
- Typing modes (prompts, text fields) take every printable key: check for them before `?`, `T`, digits and `[ ]`.
- Keep an app's old letter keys for its views when they don't clash; add the numbers beside them.
- A long right-hand header status gives way to the views on narrow screens; put the most useful figure first.
- A view that only shows one kind of data can load it on the way in (for example a log view that fetches the logs when opened), so it needs no letter of its own.
- A confirmation that is stronger than `y` (typing a host name) is `Input` with `danger()`; refuse every text but the name through `note`.

## Checklist

- [ ] No `Color::` outside the theme
- [ ] `Esc` never quits; `Ctrl-c` always does
- [ ] Footer and help are made from the keymap, and `problems()` is empty in a test
- [ ] `Enter` does the obvious thing; a follow-up action names both parts and has a second key
- [ ] Destructive actions ask (`Entry::confirm`), and the dialog starts on cancel
- [ ] No task can be started twice (`StatusLine::try_start`)
- [ ] One focused panel, accent border
- [ ] Status always with a symbol
- [ ] Empty, loading, error states
- [ ] Running tasks, progress and results in the status line; every question and text input (except search) in an overlay
- [ ] A dialog for a stopped action fixes the cause and resumes it
- [ ] Prerequisites checked at start, if there are any; `!` opens them
- [ ] Below 60×16 shows the too-small screen
- [ ] Looks right in Natt, Skumring, Dag, Kontrast, ANSI and no color
