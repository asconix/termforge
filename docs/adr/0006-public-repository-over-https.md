# 0006: Public repository, fetched over HTTPS

**Status:** accepted, 2026-12-14. Supersedes the access parts of [ADR 0004](0004-git-dependency-with-tags.md) (SSH, `git-fetch-with-cli`, the CI deploy key); its tags and versioning stand.

**Context.** termforge is now a public repository. ADR 0004 assumed a private one: apps fetched it over SSH, Cargo had to use the `git` command to authenticate, and every app's CI needed a deploy key and a secret.

**Decision.**

- Apps depend on termforge over HTTPS, still pinned to a release tag:
  `termforge = { git = "https://github.com/asconix/termforge.git", tag = "v0.1.1" }`.
- No `.cargo/config.toml`, deploy key or CI secret: Cargo's own git client fetches a public repository.
- The local override for working on termforge and an app together patches the HTTPS source instead:
  `[patch."https://github.com/asconix/termforge.git"] termforge = { path = "../termforge/crates/termforge" }`, in the app's uncommitted `.cargo/config.toml`.
- termforge's docs name no app that uses it: the apps may be private, and a public list would say which of them exist and how they work.

**Options considered.**

- *Keep SSH.* Works, but needs a key on every machine and in every CI for a repository anyone can read.
- *Publish to crates.io.* Possible now that the code is public, but the release step and the name are not worth it while only the owner's apps use it.

**Consequences.**

- Anyone can build an app that uses termforge without access setup.
- Lessons from moving apps over go into [adoption.md](../adoption.md) as general advice, without app names.
