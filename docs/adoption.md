# Moving an app to termforge

## Steps

1. Add the dependency, pinned to the latest tag ([ADR 0004](adr/0004-git-dependency-with-tags.md)): `termforge = { git = "ssh://git@github.com/asconix/termforge.git", tag = "v0.1.0" }`. Add `.cargo/config.toml` with `[net]` `git-fetch-with-cli = true`, and in CI an SSH agent step with the `TERMFORGE_DEPLOY_KEY` secret (see [Building in CI](#building-in-ci)).
2. Create the theme once: `let theme = Theme::detect();` then apply `--theme`/`--color` flags on top. Keep it in the app state.
3. Replace every `Color::...` with a role (`theme.err`, `theme.muted()`, ...). See [color.md](color.md).
4. Replace the frame: `layout::frame`, `widgets::header`, `widgets::footer`, `widgets::panel`.
5. Route keys through `keys::expand`, `keys::is_force_quit`, then app keys, then `keys::action`. Remove app bindings that clash with the standard keys.
6. Add a help section (`&[Section]`) with the app's keys; keep a `widgets::Help` in the app state, route keys to `Help::on_key` while it is open and draw it last with `Help::render`. Keep descriptions short (about 20 characters).
7. Give every data panel empty, loading and error states.
8. Run the app in all four variants and in `TERMFORGE_COLOR=ansi` and `NO_COLOR=1`.

## Building in CI

termforge is private, so a CI job needs its read-only deploy key. Once per app repository: `gh secret set TERMFORGE_DEPLOY_KEY -R asconix/APP < termforge_deploy_key` (the private key; its public half is the deploy key on `asconix/termforge`). Then, in every job that runs Cargo, before the first Cargo command:

```yaml
      - uses: webfactory/ssh-agent@v0.10.0
        with:
          ssh-private-key: ${{ secrets.TERMFORGE_DEPLOY_KEY }}
```

## Updating termforge in an app

1. Read [CHANGELOG.md](../CHANGELOG.md) from the app's tag to the new one.
2. Set the new tag in the app's `Cargo.toml`, then `cargo update -p termforge`.
3. Make the changes the changelog asks for, and run the app through the checklist below.

To try an unreleased termforge change in an app, patch the dependency to a local checkout in the app's uncommitted `.cargo/config.toml` (ADR 0004), never in `Cargo.toml`.

## Lessons from migrations

- Pick app keys from the letters the standard map leaves free; write the old → new table in the app's own ADR.
- Old tests that assert on key names or rendered text need the new keys; tests that compare colors should take them from `Theme::default()` (Natt, truecolor), not hardcode them.
- An app whose layout is counted to fit 80 columns can use `panel_dense` and a lower minimum size; say so in its docs.
- A large app with many drawing functions doesn't need a theme parameter everywhere: set a thread-local `Theme` at the start of `draw` and read it in a small `theme` module of style functions. Tests then draw in the default theme on their own thread.
- Typing modes (prompts, text fields) take every printable key: check for them before `?`, `T`, digits and `[ ]`.
- Keep an app's old letter keys for its views when they don't clash; add the numbers beside them.
- A long right-hand header status gives way to the views on narrow screens; put the most useful figure first.
- A view that only shows one kind of data can load it on the way in (for example a log view that fetches the logs when opened), so it needs no letter of its own.
- A confirmation that is stronger than `y` (typing a host name) is a text-input overlay: every key is text, so check for it before any other key.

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
