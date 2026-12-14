# Color

All color comes from [Kvile](https://kvile.dev): four variants, contrast- and colorblind-checked. termforge never introduces a color of its own.

| Variant | Mode | Use |
|---|---|---|
| **Natt** (night) | dark | Default |
| **Skumring** (dusk) | dark | Softer, lower contrast |
| **Dag** (day) | light | Bright rooms |
| **Kontrast** | dark | High contrast, accessibility |

## Roles, not colors

Apps use roles from `termforge::Theme`, never `Color::Rgb(..)` or `Color::Cyan`. Lint for it: `grep -rn 'Color::' src/` should only find `theme.rs` in an app.

| Role | Kvile source | Used for |
|---|---|---|
| `bg` | neutrals.bg | App background |
| `surface` | neutrals.surface | Header and footer bars |
| `raised` | neutrals.raised | Popups, dialogs, help, toasts, gauge track |
| `border` | ramp step 6 (Kontrast: step 7), not neutrals.border ([ADR 0005](adr/0005-visible-borders.md)) | Unfocused borders, separators, axes |
| `selection` | neutrals.selection | Selected row (focused panel) |
| `fg` | neutrals.fg | Body text, values |
| `muted` | neutrals.muted | Labels, key descriptions, table headers |
| `dim` | neutrals.comment | Timestamps, placeholders, disabled |
| `accent` | accents.function (blue) | Focus border, active tab, key names, cursor |
| `accent_alt` | accents.keyword (violet) | Overlay titles (help), marked items |
| `highlight` | accents.number (orange) | Search matches |
| `info` `ok` `warn` `err` | as in Kvile's own ports (`roles.mjs`) | Status |
| `series[0..8]` | the eight accents, fixed order | Charts, one color per series |

Styles built from these (`theme.selected()`, `theme.key()`, `theme.badge(level)`, ...) are in `crates/termforge/src/theme.rs`. Prefer them to building your own `Style`.

### Rules

- **Status color always comes with a symbol:** `✓ ok`, `▲ warn`, `✗ err`, `● info`. Never color alone.
- **Series colors in order.** Kvile checks the separation of adjacent accents for deuteranopia, protanopia and tritanopia; picking favorites undoes that. With more than eight series, group the rest as "other".
- **Thresholds, not gradients.** Gauges switch from `ok` to `warn` at 70 % and `err` at 85 % (or the app's own documented thresholds).
- **Badges sparingly**, at most one per row: they are the loudest element on the screen.
- **Don't color whole rows** by status. Color the status cell.

## Color depth

`Theme::detect()` chooses the depth. Command-line flags override it, then env vars, then detection:

| Depth | When | Behavior |
|---|---|---|
| `truecolor` | `COLORTERM=truecolor/24bit`, or unknown | Exact Kvile RGB; the app paints its own `bg` |
| `ansi` | Apple Terminal, Linux console, `TERMFORGE_COLOR=ansi` | 16 named colors; the terminal's background shows through. If the terminal runs a Kvile port it still looks like Kvile |
| `none` | `NO_COLOR` set, `TERMFORGE_COLOR=none` | No color. Selection is reverse video, errors are bold, matches are underlined |

Environment: `TERMFORGE_THEME=natt|skumring|dag|kontrast`, `TERMFORGE_COLOR=truecolor|ansi|none`, `NO_COLOR`. Apps should also accept `--theme` and `--color`. `T` cycles the variant at runtime.

## Updating the palette

`crates/termforge/src/palette.rs` is generated. After changing Kvile:

```sh
(cd ~/src/asconix/kvile && node generate.mjs)   # checks must pass
node tools/gen-palette.mjs                       # or pass the tokens.json path
cargo run -p gallery                             # look at all four variants
```
