# Moving an app to termforge

## Steps

1. Add the dependency: `termforge = { path = "../termforge/crates/termforge" }` (or a git dependency).
2. Create the theme once: `let theme = Theme::detect();` then apply `--theme`/`--color` flags on top. Keep it in the app state.
3. Replace every `Color::...` with a role (`theme.err`, `theme.muted()`, ...). See [color.md](color.md).
4. Replace the frame: `layout::frame`, `widgets::header`, `widgets::footer`, `widgets::panel`.
5. Route keys through `keys::expand`, `keys::is_force_quit`, then app keys, then `keys::action`. Remove app bindings that clash with the standard keys.
6. Add a help section (`&[Section]`) with the app's keys and show `widgets::help` on `?`.
7. Give every data panel empty, loading and error states.
8. Run the app in all four variants and in `TERMFORGE_COLOR=ansi` and `NO_COLOR=1`.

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
