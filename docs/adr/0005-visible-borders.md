# 0005: Borders from the ramp, not Kvile's border color

**Status:** accepted, 2026-12-14

**Context.** termforge took unfocused borders from Kvile's `neutrals.border`, which is step 3 of each variant's 12-step ramp: about 1.25:1 against the background (Natt `#22292f` on `#0d151b`). In an editor that color draws one-pixel dividers next to large blocks of color, where it is enough. In a terminal a pane's border is a line of box-drawing characters, thinner than a pixel line and with no colored ground beside it: in practice it was barely visible.

**Decision.** `Theme::border` in truecolor is ramp step 6 (2.3:1 to 2.7:1 against the background), and step 7 in Kontrast (3.9:1, over the 3:1 that WCAG 1.4.11 asks of UI outlines). Both stay below the muted text (about 5:1), so borders read as structure, not content. Focused borders keep the accent. The ANSI (`DarkGray`) and no-color mappings do not change.

**Options considered.**

- *Kvile's border.* Faithful to the palette, but invisible in practice.
- *Step 7 everywhere (3:1 to 3.9:1).* Meets 3:1 in every variant, but in Natt it comes within about 1.4:1 of the comment color, so frames compete with dim text.
- *Step 5 (about 1.9:1).* Visible on a good screen, gone on a dim one or over SSH with a washed-out terminal.
- *Ask Kvile for a second border token.* The right place in the long run; the ramp already has the color, so termforge uses it now.

**Consequences.** Every pane, separator, scrollbar track and anything else drawn in `border` is lighter in dark variants (darker in Dag). Still only Kvile colors: the ramp is part of the palette. A patch release: apps change nothing.
