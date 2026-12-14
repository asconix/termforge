# Termforge - Forge better terminal interfaces

A unified design system, component library and application framework for Rust-based terminal interfaces.

Every Ratatui app gets the same look (the [Kvile](https://kvile.dev) palette), the same keys and the same chrome, so moving from one app to the next needs no relearning.

```sh
cargo run -p gallery        # every element, live. T: variant, c: color depth, ?: help
```

## What's here

| Path | What |
|---|---|
| [`docs/`](docs/README.md) | The design system: principles, color, keys, layout, adoption checklist, decisions |
| `crates/termforge` | The library: `Theme` (Kvile roles), `keys` (standard key map), `layout`, `widgets`, `symbols` |
| `crates/gallery` | A demo app that shows every element in every variant and color depth |
| `tools/gen-palette.mjs` | Generates `palette.rs` from Kvile's `dist/tokens.json` |
| [`CHANGELOG.md`](CHANGELOG.md) | Releases (git tags) and what apps must change for each |

## Using it

```toml
# Cargo.toml: pinned to a release tag (see CHANGELOG.md)
[dependencies]
termforge = { git = "ssh://git@github.com/asconix/termforge.git", tag = "v0.1.0" }

# .cargo/config.toml: fetch the private repository with git's own SSH setup
[net]
git-fetch-with-cli = true
```

termforge is private and not on crates.io. Building an app needs SSH access to this repository; CI uses a read-only deploy key ([ADR 0004](docs/adr/0004-git-dependency-with-tags.md), [adoption.md](docs/adoption.md#building-in-ci)).

```rust
use termforge::{Theme, keys::{self, Action}, layout, widgets};

let theme = Theme::detect(); // TERMFORGE_THEME, TERMFORGE_COLOR, NO_COLOR, COLORTERM

// draw
let fr = layout::frame(f.area());
widgets::header(f, fr.header, &theme, "myapp", &["Hosts", "Logs"], view, status_line);
f.render_widget(list.block(widgets::panel(&theme, "Hosts", focused)), fr.body);
widgets::footer(f, fr.footer, &theme, &hints);

// keys
for key in keys::expand(key) {
    if keys::is_force_quit(&key) { return quit() }
    match keys::action(&key) { Some(Action::Quit) => ..., Some(Action::Down) => ..., _ => {} }
}
```

The gallery (`crates/gallery/src/main.rs`) is the reference implementation: copy from it.

## Status

First version, built 2026-12-14. Ratatui 0.30. Released as tags; see [CHANGELOG.md](CHANGELOG.md). [docs/adoption.md](docs/adoption.md) explains how to move an app over.
