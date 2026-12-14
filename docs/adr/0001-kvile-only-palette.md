# 0001: Kvile is the only palette

**Status:** accepted, 2026-12-14

**Context.** Existing apps hardcode ANSI colors (`Color::Cyan`, ...), so they look different from each other and change with every terminal theme.

**Decision.** All color comes from Kvile tokens, generated into `palette.rs` by `tools/gen-palette.mjs`. Apps use semantic roles from `Theme`, never palette entries or raw colors.

**Consequences.** Contrast and colorblind separation are checked once, in Kvile. Adding a variant to Kvile means regenerating here. Apps can't pick "a nicer green"; they have to argue for a new role in termforge.
