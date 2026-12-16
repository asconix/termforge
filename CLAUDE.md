# termforge

Design system + Rust crate for all of the owner's Ratatui TUIs. The docs in `docs/` are the spec; the crate implements it; `crates/gallery` shows every element.

## Commands
- `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt` (max_width 120)
- `cargo run -p gallery`: check any visual change here in all four Kvile variants (`T`) and three depths (`c`) before an app uses it
- `node tools/gen-palette.mjs [tokens.json]`: regenerate `crates/termforge/src/palette.rs` from Kvile (`~/src/asconix/kvile/dist/tokens.json`). Never hand-edit `palette.rs`.

## Rules
- No colors outside Kvile. Apps and widgets use `Theme` roles, never `Color::Rgb`/named colors (only `theme.rs` maps them).
- A change to a rule in `docs/` and its code happen together. A new decision gets an ADR in `docs/adr/`.
- `docs/TUI-KEYBINDING-STANDARD.md` is the interaction standard; `docs/keys.md` says how termforge follows it and where it deviates.
- Standard keys in `keys.rs` are a contract across apps: don't change a meaning without an ADR and updating `docs/keys.md` + `docs/adoption.md`.
- Status always has a symbol as well as a color (works with `NO_COLOR`).
- When building or changing one of the owner's TUIs, follow `docs/adoption.md`.

## Releases
Apps pin a git tag (`docs/adr/0004-git-dependency-with-tags.md`). To release: bump `version` in the workspace `Cargo.toml`, add a `CHANGELOG.md` entry (what apps must change), commit, tag `vX.Y.Z`, push the commit and the tag. Before 1.0 a breaking change is a minor bump.
