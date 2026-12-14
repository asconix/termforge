# Changelog

Releases are git tags (`vX.Y.Z`); apps pin one ([ADR 0004](docs/adr/0004-git-dependency-with-tags.md)). Before 1.0 a minor release may need changes in apps: each entry says which.

## Unreleased

- Docs: termforge is public; apps fetch it over HTTPS with no access setup ([ADR 0006](docs/adr/0006-public-repository-over-https.md)). Apps on the SSH URL switch to `https://github.com/asconix/termforge.git` and can drop `git-fetch-with-cli` and the CI deploy key.

## v0.1.1 (2026-12-14)

- Unfocused borders are visible: ramp step 6 (Kontrast: step 7) instead of Kvile's border color ([ADR 0005](docs/adr/0005-visible-borders.md)). Apps change nothing.
- `docs/adoption.md`: the CI snippet uses `webfactory/ssh-agent@v0.10.0`.

## v0.1.0 (2026-12-14)

First release.

- `Theme`: Kvile roles for Natt, Skumring, Dag and Kontrast in truecolor, ANSI and no color; `Theme::detect`, `Theme::on` for text on a colored ground.
- `keys`: the standard key map, `expand` for Esc read as Alt, the help sections.
- `layout` and `widgets`: frame, header (the status gives way to the views on narrow screens), footer, panels (`panel_dense` without padding), scrollbar, search bar, scrollable two-column `Help`, `confirm`, `Toast`, empty, loading and error states, too-small screen.
- Gallery app with every element.
