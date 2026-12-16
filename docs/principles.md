# Principles

These decide the cases the other docs don't cover.

1. **Same key, same meaning, every app.** Muscle memory from one app must work in the next. An app may leave a standard key unused, but it never gives it a different meaning. See [keys.md](keys.md).
2. **Color carries meaning, not decoration.** Titles are bold, not colored. Accent means focus, status colors mean status, and series colors mean data. Every meaning also has a symbol or modifier, so the app still reads with `NO_COLOR` and for colorblind users.
3. **One focus.** Exactly one panel has the accent border. Keys act on that panel.
4. **The frame doesn't move.** Header on top, footer at the bottom, both one row. People learn where to look once.
5. **Calm by default.** Kvile is built for long sessions, so the UI should be too. No blinking, no flashing on refresh, no color animation. A spinner is the only motion, and only while waiting.
6. **Discoverable.** The footer shows the keys for the focused view, `?` lists all of them, and views are numbered in the header. Both are made from the keymap, so they name the keys that really work.
7. **Never lose work by accident.** Destructive actions confirm first and say what will be lost. `Esc` never quits, and `Enter` alone never confirms something destructive. Quitting asks first if there is unsaved state.
8. **Degrade, don't break.** It works below the minimum size (with a clear message), in 16 colors, with no color, and over SSH.
