---
title: Release Process
category: rule
order: 9
purpose: Where the version lives, how to cut a release, and what the tag push triggers.
status: active
updated: 2026-11-24
source: src-tauri/Cargo.toml, src-tauri/tauri.conf.json, docs/scripts/bump-version.py:23-143, docs/scripts/release-notes.py, .github/workflows/release.yml, CHANGELOG.md
confidence: confirmed
verified_at: 2026-11-24
keywords: bump-version.py, release-notes.py, release.yml, CHANGELOG.md, Cargo.toml, Cargo.lock, git tag, gh release create, pnpm tauri build, --allow-same
---

# Release Process

> `src-tauri/Cargo.toml` owns the version; everything else either derives it or is checked against it. Pushing a tag `v*` is the only thing that publishes.

## The single source of truth

| Place | Holds the version? |
|---|---|
| `src-tauri/Cargo.toml` `[package]` | **yes — the only one** |
| `src-tauri/Cargo.lock` | a copy of the package's own version; the bump script patches it in place |
| `tauri.conf.json` | **no key at all** — Tauri falls back to the Cargo package version |
| `package.json` | **no key** — the npm package is private |
| README badge, `CHANGELOG.md` | display only, written by the bump script |
| the git tag | checked against `Cargo.toml` by the release workflow, never a source |

Tauri uses that one value for the installer filename
(`Quản lý chi tiêu_<version>_x64-setup.exe`) and the exe version resource.

## Cutting a release

```bash
python docs/scripts/bump-version.py 0.2.0     # add --allow-same to release the current version
git commit -am "chore(release): v0.2.0"
git tag v0.2.0 && git push origin v0.2.0
```

`bump-version.py` rewrites the version line inside `[package]` of `Cargo.toml`
**with a regex scoped to that section** (a dependency's `version = …` must not
match), patches the `quan-ly-chi-tieu` entry in `Cargo.lock` in place (no cargo
call, so it works offline; if the entry is not found it prints a warning instead of
failing), rewrites the README badge, and turns `## [Unreleased]` into
`## [X.Y.Z] - <today>` with a fresh empty `Unreleased` above it. A dry run on a
scratch copy (2026-11-24) updated all four files.

It refuses in two places, and they behave differently:

- **Before writing anything:** a non-semver argument, a version lower than the
  current one, or the current version itself without `--allow-same`.
- **Halfway through:** the writes run in the order `Cargo.toml` → `Cargo.lock` →
  README badge → `CHANGELOG.md`, and the changelog step is where it refuses a
  version that already has a `## [X.Y.Z]` section, or a changelog with no
  `## [Unreleased]` heading. By then the first three files have **already been
  rewritten**. After such a refusal, check `git diff` and revert them (or fix the
  changelog and re-run with `--allow-same`).

It deliberately does **not** commit and does **not** tag: an edited file can be
reviewed with `git diff`, a pushed tag cannot be taken back.

## What the tag triggers

`.github/workflows/release.yml`, on `windows-latest`, `permissions: contents: write`:

1. **Guard** — the tag with `v` stripped must equal the `[package]` version read
   from `src-tauri/Cargo.toml` (by `sed`), otherwise the job fails before anything
   is built.
2. pnpm 10 + node 22 (`cache: pnpm`), the stable Rust toolchain, `rust-cache` on
   `src-tauri`.
3. `pnpm install --frozen-lockfile`, then `pnpm test` and `cargo test` — nothing
   ships untested.
4. `pnpm tauri build` → the NSIS setup under
   `src-tauri/target/release/bundle/nsis/`. This is also the step that checks the
   Tauri npm/crate minors agree — see [dependency-pinning](dependency-pinning.md).
5. `release-notes.py <version>` extracts that version's changelog section, failing
   if the section is missing or empty.
6. `gh release create` publishes the release with the setup attached and those
   notes. `gh` ships on the runner, so no third-party action is involved.

`ci.yml` is scoped to `branches: ["**"]`, so a tag push does not also run the check
workflow.

History: this is the workflow that published `v0.1.0` (2026-08-15). During the
Electron period it was replaced, and the Electron version never produced a release
(its one run failed at the publish step); it was restored from `eee2131` on
2026-11-24 with `pnpm test` added. It has not run since the restore.

## What is still missing

⚠️ The installer is **unsigned**. Windows SmartScreen warns on first run. There is
no signing configuration in `tauri.conf.json`.

## Changelog

`CHANGELOG.md` follows Keep a Changelog. Write entries under `## [Unreleased]` as
work lands; the bump script is what closes that section. An empty or missing
section for the version being released fails the release, by design.

## See also

- [ci-pipeline](ci-pipeline.md)
- [dev-and-release-commands](dev-and-release-commands.md)
- [git-commit-policy](git-commit-policy.md)
