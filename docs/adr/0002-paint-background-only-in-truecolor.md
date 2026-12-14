# 0002: Paint the background only in truecolor

**Status:** accepted, 2026-12-14

**Context.** Kvile's contrast checks assume Kvile's background. In 16-color mode we can't produce Kvile's exact colors, but a terminal running a Kvile port maps the ANSI slots to Kvile anyway.

**Decision.** Truecolor paints `bg` across the whole screen. ANSI and no-color modes use `Color::Reset` for backgrounds and text and only named ANSI colors for accents.

**Consequences.** Dag (light) in truecolor looks right even in a dark terminal. In ANSI mode the app follows the terminal theme, which is the only sane choice when exact colors aren't available.
