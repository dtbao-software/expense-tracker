---
title: CI Pipeline
category: rule
order: 5
purpose: When CI runs, which gates it applies in what order, and what it deliberately skips.
status: active
updated: 2026-11-24
source: .github/workflows/ci.yml, package.json, src/lib/quick-entry.ts
confidence: inferred
verified_at: 2026-11-24
keywords: check job, windows-latest, cancel-in-progress, pnpm build, pnpm test, frozen-lockfile
---

# CI Pipeline

> One `check` job on `windows-latest` with six steps: checkout, pnpm, node, install, type-check + bundle, test. It skips the installer, which is the whole reason it stays short.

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

`windows-latest`, because the product ships only a Windows NSIS installer. Note
this repo is private, so Windows minutes bill at 2×.

🟡 Nothing in the check job is actually Windows-specific any more — the Rust
toolchain that made the choice load-bearing is gone, and `pnpm test` runs on plain
Node. Moving to `ubuntu-latest` would cut the bill; the cost is that CI would then
run on an OS the product never ships to. Left on Windows deliberately, not by
inertia.

## Gates, in order

| # | Step | Note |
|---|---|---|
| 1 | `actions/checkout@v4` | |
| 2 | `pnpm/action-setup@v4` (version 10) | must come **before** setup-node, or its pnpm cache cannot resolve |
| 3 | `actions/setup-node@v4` | node 22, `cache: pnpm` |
| 4 | `pnpm install --frozen-lockfile` | |
| 5 | `pnpm build` | tsc + vite — catches type errors and unused locals |
| 6 | `pnpm test` | `node --test` over `electron/*.test.js` and `src/lib/*.test.js` |

Any failing step fails the job.

**Step 6 needs no Electron binary and no display.** Neither `db.js` nor
`reminder.js` imports `electron`: `db.js` uses only `node:sqlite`, and
`reminder.js` imports nothing at all. That is exactly what makes this one line
instead of a headless-display setup. Breaking that rule breaks CI. The same holds
for `src/lib/quick-entry.ts`, which imports nothing; its tests load the `.ts` file
through Node's type stripping (default from Node 22.18), so `node-version: 22`
must keep resolving to a 22.x at or past that release.
See [tech-stack-and-layout](../architecture/tech-stack-and-layout.md).

Step 4 runs Electron's postinstall, because `package.json` lists `electron` under
`pnpm.onlyBuiltDependencies`; that postinstall downloads the Electron binary
(~100 MB). 🟡 inferred: `cache: pnpm` caches the pnpm store, not Electron's own
download cache, so the download likely happens on every run even though the tests
never use the binary. The logs of past runs have expired, so this is unconfirmed;
on the 2026-08-16 run the whole install step took 14 s.

## Deliberately not in the check job

electron-builder / NSIS bundling. It costs minutes of Windows runner time on every
push, and it is the release workflow's job. There is also no Linux or macOS leg —
the product does not ship there.

The consequence: **a normal push never proves the installer builds.** That only
happens on a version tag, or from a local `build-release.py` run.

🟡 Also absent: any linter or formatter. The Rust side had `cargo fmt --check` and
`clippy -D warnings`; there is no ESLint or Prettier equivalent configured, so
`electron/` is checked by nothing but the tests, and `src/` by nothing but `tsc`.
That is a real gate the conversion dropped.

## See also

- [dev-and-release-commands](dev-and-release-commands.md)
- [git-commit-policy](git-commit-policy.md)
- [testing-conventions](testing-conventions.md)
