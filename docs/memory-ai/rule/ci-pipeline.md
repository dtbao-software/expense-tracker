---
title: CI Pipeline
category: rule
order: 5
purpose: When CI runs, which gates it applies in what order, and what it deliberately skips.
status: active
updated: 2026-11-24
source: .github/workflows/ci.yml, package.json
confidence: confirmed
verified_at: 2026-11-24
keywords: check job, windows-latest, cancel-in-progress, pnpm build, pnpm test, cargo fmt, clippy, cargo test, rust-cache, frozen-lockfile
---

# CI Pipeline

> One `check` job on `windows-latest`: install, type-check + bundle the frontend, run the frontend unit tests, then rustfmt, clippy and the Rust tests. It skips the installer, which is the whole reason it stays short.

This doc covers the **check** workflow. The separate release workflow is in
[release-process](release-process.md).

## Triggers

Runs on `push` to **every branch** (`branches: ["**"]` — deliberate, so a branch is
checked before it ever becomes a PR) and on `pull_request`. Tags are excluded: a
version tag belongs to the release workflow, which runs the tests itself.

A `concurrency` group keyed `${{ github.workflow }}-${{ github.ref }}` with
`cancel-in-progress: true` kills a stale run when a newer push lands on the same
ref.

The job carries an `if` guard so a **same-repo** pull request does not run twice:
it executes on `pull_request` only when the head repo differs from the base repo,
i.e. only for fork PRs. A same-repo PR is already covered by its push run.

## Runner

`windows-latest`, because the product ships only a Windows NSIS installer and, on
Windows, Tauri needs no system packages installed first. The repo is private, so
Windows minutes bill at 2×.

## Gates, in order

| # | Step | Note |
|---|---|---|
| 1 | `actions/checkout@v4` | |
| 2 | `pnpm/action-setup@v4` (version 10) | must come **before** setup-node, or its pnpm cache cannot resolve |
| 3 | `actions/setup-node@v4` | node 22, `cache: pnpm` |
| 4 | `pnpm install --frozen-lockfile` | |
| 5 | `pnpm build` | tsc + vite — catches type errors and unused locals |
| 6 | `pnpm test` | `node --test` over `src/lib/*.test.js` |
| 7 | `dtolnay/rust-toolchain@stable` | components `rustfmt`, `clippy` |
| 8 | `Swatinem/rust-cache@v2` | workspace `src-tauri` |
| 9 | `cargo fmt --check` | in `src-tauri` |
| 10 | `cargo clippy --all-targets -- -D warnings` | any warning fails the job |
| 11 | `cargo test` | in `src-tauri` |

Any failing step fails the job. Every one of these commands passed locally on
2026-11-24 on the `build/tauri-platform` branch; the workflow itself has not yet run
on GitHub for that branch (not pushed).

**Step 6 needs no display and no Rust.** `src/lib/quick-entry.ts` imports nothing,
and its tests load the `.ts` file through Node's type stripping (default from Node
22.18), so `node-version: 22` must keep resolving to a 22.x at or past that
release. See [testing-conventions](testing-conventions.md).

## Deliberately not in the check job

`tauri build` / NSIS bundling. It costs minutes of Windows runner time on every
push, and `docs/scripts/build-release.py` produces the installer on demand. There
is also no Linux or macOS leg — the product does not ship there.

The consequences:

- **A normal push never proves the installer builds.** That only happens on a
  version tag or a local `build-release.py` run.
- **A Tauri npm/crate version mismatch passes CI.** Only the bundle step checks it
  (see [dependency-pinning](dependency-pinning.md)), so it would first fail in the
  release workflow.

🟡 Also absent on the frontend: any linter or formatter (no ESLint, no Prettier) —
`src/` is checked by `tsc` and the unit tests only. The Rust side has rustfmt and
clippy.

## See also

- [dev-and-release-commands](dev-and-release-commands.md)
- [git-commit-policy](git-commit-policy.md)
- [testing-conventions](testing-conventions.md)
