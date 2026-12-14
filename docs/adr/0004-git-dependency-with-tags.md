# 0004: Apps depend on termforge through git, pinned to a tag

**Status:** accepted, 2026-12-14. Access (SSH, `git-fetch-with-cli`, deploy key) superseded by [ADR 0006](0006-public-repository-over-https.md): the repository is public and fetched over HTTPS.

**Context.** The first apps used a path dependency (`../termforge/crates/termforge`). That builds only with termforge checked out next to the app, so a fresh clone, `cargo install` from another folder and CI all fail. termforge is a private repository and is not published to crates.io: it is the owner's design system, not a general library.

**Decision.**

- Apps depend on the GitHub repository over SSH, pinned to a release tag:
  `termforge = { git = "ssh://git@github.com/asconix/termforge.git", tag = "v0.1.0" }`.
- termforge tags releases `vMAJOR.MINOR.PATCH`, the same as `version` in the workspace `Cargo.toml`. Before 1.0 a minor release may break apps (a renamed function, a changed key meaning); a patch release never does. [CHANGELOG.md](../../CHANGELOG.md) says what changed and what an app must do.
- Each app has `.cargo/config.toml` with `[net] git-fetch-with-cli = true`: Cargo then fetches with the `git` command, which uses the SSH agent and keys git already has. Cargo's built-in git client fails on the private repository ("no authentication methods succeeded").
- CI reads termforge with a read-only deploy key on the termforge repository. Its private half is the secret `TERMFORGE_DEPLOY_KEY` in each app's repository, loaded by an SSH agent step before the first Cargo command.
- To work on termforge and an app together, override the dependency locally instead of editing the app's `Cargo.toml`: in the app's `.cargo/config.toml`, not committed,
  `[patch."ssh://git@github.com/asconix/termforge.git"] termforge = { path = "../termforge/crates/termforge" }`.

**Options considered.**

- *Path dependency.* No release step, but builds only on the owner's machine with both checkouts side by side.
- *Git dependency on `main`.* `Cargo.lock` pins a commit, but `cargo update` then takes whatever `main` is, breaking changes included, with no record of what changed.
- *Publish to crates.io or a private registry.* Versioned properly, but crates.io makes it public, and a registry is a service to run for a handful of apps.
- *Vendor a copy in every app.* No access needed, but the copies drift apart, which is what termforge exists to prevent.

**Consequences.**

- Building an app needs SSH access to `asconix/termforge` (the owner's key, or the deploy key in CI).
- A termforge change reaches an app only when the app moves to the new tag: `tag = "v0.2.0"` in `Cargo.toml`, then `cargo update -p termforge`, then the checks in [adoption.md](../adoption.md).
- Every app repository that builds in CI needs the deploy key secret.
