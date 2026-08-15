---
title: Release Process
category: rule
order: 9
purpose: Where the version lives, how to cut a release, and what the tag push triggers.
status: active
updated: 2026-08-15
source: src-tauri/Cargo.toml, docs/scripts/bump-version.py, docs/scripts/release-notes.py, .github/workflows/release.yml, CHANGELOG.md
confidence: confirmed
keywords: bump-version.py, release-notes.py, release.yml, CHANGELOG.md, git tag, gh release create
---

# Release Process

> `src-tauri/Cargo.toml` owns the version; everything else either derives it or is checked against it. Pushing a tag `v*` is the only thing that publishes.

## The single source of truth

| Place | Holds the version? |
|---|---|
| `src-tauri/Cargo.toml` | **yes — the only one** |
| `src-tauri/Cargo.lock` | yes, but written by the bump script |
| `src-tauri/tauri.conf.json` | **no key at all** — Tauri falls back to the Cargo package version |
| `package.json` | **no key at all** — the package is `private`, npm never needs it |
| README badge, `CHANGELOG.md` | display only, written by the bump script |
| the git tag | checked against Cargo.toml by CI, never a source |

Verified end to end: with no `version` in `tauri.conf.json`, the built executable
still reports `ProductVersion 0.1.0`, taken from Cargo.

Note this runs against Tauri's own advice — its config schema says *"It's
recommended to manage the app versioning in the Tauri config"*. Both are supported;
this project deliberately chose Cargo as the home. Do not add the key back without
also removing this rule.

## Cutting a release

```bash
python docs/scripts/bump-version.py 0.2.0     # add --allow-same to release the current version
git commit -am "chore(release): v0.2.0"
git tag v0.2.0 && git push origin v0.2.0
```

`bump-version.py` writes `Cargo.toml`, patches the `quan-ly-chi-tieu` entry in
`Cargo.lock` (in place, not via cargo — cargo would need the network to
re-resolve), rewrites the README badge, and turns `## [Unreleased]` into
`## [X.Y.Z] - <today>` with a fresh empty `Unreleased` above it. It refuses to go
backwards, refuses a version that already has a changelog section, and refuses to
reuse the current version unless `--allow-same` is given.

It deliberately does **not** commit and does **not** tag: an edited file can be
reviewed with `git diff`, a pushed tag cannot be taken back.

## What the tag triggers

`.github/workflows/release.yml`, on `windows-latest`:

1. **Guard** — the tag with `v` stripped must equal the `[package]` version in
   `Cargo.toml`, otherwise the job fails before anything is built. This is what
   makes the single source of truth real rather than aspirational.
2. pnpm 10 + node 22 + rust stable + `Swatinem/rust-cache`.
3. `pnpm install --frozen-lockfile`, then `cargo test` — nothing ships untested.
4. `pnpm tauri build` → the NSIS installer.
5. `release-notes.py <version>` extracts that version's changelog section, failing
   if the section is missing or empty.
6. `gh release create` publishes the release with the installer attached and those
   notes. `gh` ships on the runner, so no third-party action is involved.

The job needs `permissions: contents: write`.

`ci.yml` is scoped to `branches: ['**']` so a tag push does not also run the check
workflow — the release job runs the same gates itself.

## Changelog

`CHANGELOG.md` follows Keep a Changelog. Write entries under `## [Unreleased]` as
work lands; the bump script is what closes that section. An empty or missing
section for the version being released fails the release, by design.

## See also

- [ci-pipeline](ci-pipeline.md)
- [dev-and-release-commands](dev-and-release-commands.md)
- [git-commit-policy](git-commit-policy.md)
