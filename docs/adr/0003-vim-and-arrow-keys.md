# 0003: Vim keys and arrows, both always

**Status:** accepted, 2026-12-14; `Ctrl-d` (and `Ctrl-f`) no longer scroll since [ADR 0010](0010-keybinding-standard.md)

**Context.** Existing apps already mix `hjkl` and arrows. Users of these tools mostly know vim, but not everyone does.

**Decision.** Every movement has both a vim key and an arrow/Home/End/PgUp key. Other standard keys follow vim or less where they exist (`g G`, `/ n N`, `y`, `Ctrl-u/d`), and `q` / `?` follow common TUI practice (htop, lazygit, k9s).

**Consequences.** `h j k l g G n N y` are not available as app keys.
