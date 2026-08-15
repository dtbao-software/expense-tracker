---
title: CI Pipeline
category: rule
order: 5
purpose: When CI runs, which gates it applies in what order, and what it deliberately skips.
status: active
updated: 2026-08-15
source: .github/workflows/ci.yml
confidence: confirmed
keywords: check job, windows-latest, cancel-in-progress, cargo fmt --check, clippy -D warnings, Swatinem/rust-cache
---

# CI Pipeline

> One `check` job on `windows-latest` gating everything that can break, minus the NSIS bundle — which is the whole reason it stays short.

This doc covers the **check** workflow. The separate release workflow is in
[release-process](release-process.md).

## Triggers

Runs on `push` to **every branch** (`branches: ['**']` — deliberate, so a branch is
checked before it ever becomes a PR) and on `pull_request`. Tags are excluded: a
version tag belongs to the release workflow, which runs the same gates itself.

A `concurrency` group keyed `${{ github.workflow }}-${{ github.ref }}` with
`cancel-in-progress: true` kills a stale run when a newer push lands on the same
ref.

The job carries an `if` guard so a **same-repo** pull request does not run twice:
it executes on `pull_request` only when the head repo differs from the base repo,
i.e. only for fork PRs. A same-repo PR is already covered by its push run, which
reports on the same head commit.

## Runner

`windows-latest`, because the product ships only an NSIS installer and Windows needs
no extra system packages for Tauri — unlike Linux, which would need webkit2gtk and
friends installed first. Note this repo is private, so Windows minutes bill at 2×.

## Gates, in order

| # | Step | Note |
|---|---|---|
| 1 | `actions/checkout@v4` | |
| 2 | `pnpm/action-setup@v4` (version 10) | must come **before** setup-node, or its pnpm cache cannot resolve |
| 3 | `actions/setup-node@v4` | node 22, `cache: pnpm` |
| 4 | `pnpm install --frozen-lockfile` | |
| 5 | `pnpm build` | tsc + vite — catches type errors and unused locals |
| 6 | `dtolnay/rust-toolchain@stable` | components `rustfmt, clippy` |
| 7 | `Swatinem/rust-cache@v2` | `workspaces: src-tauri` |
| 8 | `cargo fmt --check` | in `src-tauri` |
| 9 | `cargo clippy --all-targets -- -D warnings` | warnings are errors |
| 10 | `cargo test` | in `src-tauri` |

Any failing step fails the job.

## Deliberately not in the check job

`tauri build` / NSIS bundling. It costs minutes of Windows runner time on every
push, and it is the release workflow's job. There is also no Linux or macOS leg —
the product does not ship there.

The consequence: **a normal push never proves the installer builds.** That only
happens on a version tag, or from a local `build-release.py` run.

## Keeping it green

Steps 8 and 9 mean formatting and lint are not optional. Run `cargo fmt` before
committing Rust; the repo was rustfmt-clean as of the commit that added this
workflow.

## See also

- [dev-and-release-commands](dev-and-release-commands.md)
- [git-commit-policy](git-commit-policy.md)
- [testing-conventions](testing-conventions.md)
