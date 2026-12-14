# Moving an app to termforge

## Steps

1. Add the dependency: `termforge = { path = "../termforge/crates/termforge" }` (or a git dependency).
2. Create the theme once: `let theme = Theme::detect();` then apply `--theme`/`--color` flags on top. Keep it in the app state.
3. Replace every `Color::...` with a role (`theme.err`, `theme.muted()`, ...). See [color.md](color.md).
4. Replace the frame: `layout::frame`, `widgets::header`, `widgets::footer`, `widgets::panel`.
5. Route keys through `keys::expand`, `keys::is_force_quit`, then app keys, then `keys::action`. Remove app bindings that clash with the standard keys.
6. Add a help section (`&[Section]`) with the app's keys; keep a `widgets::Help` in the app state, route keys to `Help::on_key` while it is open and draw it last with `Help::render`. Keep descriptions short (about 20 characters).
7. Give every data panel empty, loading and error states.
8. Run the app in all four variants and in `TERMFORGE_COLOR=ansi` and `NO_COLOR=1`.

## Lessons from migrations

- Pick app keys from the letters the standard map leaves free; write the old → new table in the app's own ADR.
- Old tests that assert on key names or rendered text need the new keys; tests that compare colors should take them from `Theme::default()` (Natt, truecolor), not hardcode them.
- An app whose layout is counted to fit 80 columns can use `panel_dense` and a lower minimum size; say so in its docs.
- A large app with many drawing functions doesn't need a theme parameter everywhere: set a thread-local `Theme` at the start of `draw` and read it in a small `theme` module of style functions. Tests then draw in the default theme on their own thread.
- Typing modes (prompts, text fields) take every printable key: check for them before `?`, `T`, digits and `[ ]`.
- Keep an app's old letter keys for its views when they don't clash; add the numbers beside them.
- A long right-hand header status gives way to the views on narrow screens; put the most useful figure first.

## Checklist

- [ ] No `Color::` outside the theme
- [ ] `Esc` never quits; `Ctrl-c` always does
- [ ] Every app key is in the help overlay
- [ ] Footer shows the focused view's keys, `? help  q quit` on the right
- [ ] One focused panel, accent border
- [ ] Status always with a symbol
- [ ] Empty, loading, error states
- [ ] Below 60×16 shows the too-small screen
- [ ] Looks right in Natt, Skumring, Dag, Kontrast, ANSI and no color
