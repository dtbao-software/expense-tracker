---
title: Active Context
updated: 2026-11-24
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

Moving the app back from Electron to Tauri v2 on branch `build/tauri-platform`
(cut from `developing` at `5333ae8`, owner decision). Code, tooling and the global
shortcut are committed and verified; this memory-bank rewrite plus README /
CHANGELOG / CLAUDE.md is the last commit before review and a `--no-ff` merge into
`developing`.

## Recent changes

On `build/tauri-platform`:

- `3eebf9e` build(tauri) — `src-tauri/` restored from `eee2131`; `valid_date` now
  checks a real calendar day (chrono) and duplicate categories are detected by
  extended code 2067, both with new tests; `hide_window` command added;
  `src/lib/api.ts` back on `invoke` / `listen` / `revealItemInDir` with unchanged
  exports; `electron/`, `electron-builder.yml`, `build/icon.ico` removed.
- `b6bb3ef` fix(deps) — Tauri npm packages pinned to the crate minors (api/cli
  2.11, plugin-opener 2.5); `tauri build` had refused the mismatch. See
  [rule/dependency-pinning.md](rule/dependency-pinning.md).
- `cda5006` ci(build) — CI, release workflow and helper scripts restored to their
  Tauri form, with `pnpm test` added to CI, the release workflow and
  `build-release.py`.
- `b188feb` feat(entry) — system-wide `Ctrl+Alt+N` via
  `tauri-plugin-global-shortcut` ~2.3.1 (held there so `tauri` stays 2.11.5).
- `da9c484` fix(startup) — an unopenable `data.db` shows the Vietnamese message in
  a `MessageBoxW` and exits 1, instead of a silent panic (exit 101) in release.

Earlier the same day, on `developing` (Electron): the fast-entry feature and goal
([rule/fast-entry-goal.md](rule/fast-entry-goal.md)), the UI design skills rule
([rule/ui-design-skills.md](rule/ui-design-skills.md)), and a claim-by-claim
re-verification of the bank. Session record:
[sessions/4739417468984676989aa3d9.md](sessions/4739417468984676989aa3d9.md).

What was verified on the Tauri branch, and what was not, is listed in
[progress.md](progress.md).

## Next steps

1. Review and merge `build/tauri-platform` into `developing` with `--no-ff`; push
   only with the owner's authorization.
2. Before the next release: install the new setup over a real v0.1.0 install on a
   test profile and confirm `data.db` is kept; then prove `release.yml` on the tag.
3. Fix `compactVnd` and add `src/lib/format.ts` tests that pin it.
4. Give the day-detail list room at the default window size.
5. Make `bump-version.py` validate the changelog before writing anything; bring
   `main` up to date with `developing`.
7. Decide on a frontend linter and on a schema-migration approach before adding a
   column.

## Active decisions

- **Tauri v2 is the platform**; Electron is history. See
  [rule/platform-conversion.md](rule/platform-conversion.md).
- **The Windows identity stays the released v0.1.0's** (`Quản lý chi tiêu`,
  `quan-ly-chi-tieu.exe`, `com.dtbao.quanlychitieu`) so an upgrade keeps `data.db`.
- **Input time is the product metric** — [rule/fast-entry-goal.md](rule/fast-entry-goal.md).
- **UI design goes through two skills** — [rule/ui-design-skills.md](rule/ui-design-skills.md).
- **The frontend never closes the window**; it asks Rust to hide it (`hide_window`).
- **The version lives only in `src-tauri/Cargo.toml`.**
- **Tauri npm packages move with the crates, never alone** —
  [rule/dependency-pinning.md](rule/dependency-pinning.md).
- **SQL functions take `&Connection`; commands only lock and forward**, which is
  what keeps `cargo test` free of Tauri state.
