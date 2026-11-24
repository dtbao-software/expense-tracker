---
title: Active Context
updated: 2026-11-24
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

Fast keyboard entry, shipped in the working tree on 2026-11-24 and not yet
committed: the new product goal [rule/fast-entry-goal.md](rule/fast-entry-goal.md)
("fast and clean, optimise input time", also in `CLAUDE.md`) and the code that
meets it. Earlier the same day the memory bank was re-verified against the source
and the first sync baseline was recorded at `5f71680`.

## Recent changes

- **Fast entry.** New `src/lib/quick-entry.ts` (+12 tests in
  `src/lib/quick-entry.test.js`, wired into `pnpm test`); `ExpenseForm.tsx`
  rewritten for the keyboard path (see
  [behavior/expense-entry-form.md](behavior/expense-entry-form.md)); `main.js`
  registers the global `Control+Alt+N` and a new `hide-window` channel
  (preload + `api.ts`). The save error now goes through `api.errorText`, fixing the
  `Error: ` prefix. Design guidance from `/ui-ux-pro-max` and `/apple-design`
  applied per [rule/ui-design-skills.md](rule/ui-design-skills.md).
- **Found while testing:** `window.close()` from the renderer destroys the page
  instead of hiding the window — hence `hide-window`. Recorded in
  [interface/ipc-contract.md](interface/ipc-contract.md).
- **Environment:** `node_modules` had to be rebuilt (`CI=true pnpm install
  --frozen-lockfile`) because the repo moved from
  `E:\Baotd\source_code\software\expense-tracker` and pnpm's symlinks still pointed
  there; `tsc` and Electron were unreachable until then. The lockfile is unchanged.
- New rule [rule/ui-design-skills.md](rule/ui-design-skills.md) (project owner's
  decision, 2026-11-24): any UI design work loads `/ui-ux-pro-max:ui-ux-pro-max`
  and `/apple-design` first; project tokens and conventions still win. Pointer
  added to `CLAUDE.md`.
- `CLAUDE.md`'s Project Memory block replaced with the current skill block:
  sessions start from `context` / state files, not the full `memory.md`.
- Bootstrap review of all 30 pre-existing durable docs: factual fixes (14 IPC
  channels not 15; the FK does refuse a category delete; Ctrl+N keeps the
  selected day; the open-input dedupe flow; `openPicker` takes the event; the real
  `src/` diff of the conversion; commit types and branches actually used), stale
  line ranges re-derived with `grep -n`, `verified_at` added. Warning notes inside
  confirmed docs now use ⚠️ so 🟡 only ever means inferred.
- The review found ten confirmed defects in code, scripts and repo state; they
  are listed in [progress.md](progress.md) under Known issues. No application
  source was changed. (The bank's old signing advice was also wrong — electron-builder
  26 keeps certificate options under `win.signtoolOptions` — and is corrected in
  [rule/release-process.md](rule/release-process.md).)

Verification actually run on 2026-11-24 for fast entry: `pnpm build` clean,
`pnpm test` 28/28, and a dev run driven over CDP with real key events — autofocus,
`50k`/`2tr`, Enter save + saved line, `Alt+3`, Alt-held badges, Tab into the
group, arrows, Enter-on-chip save, the category remembered across an app restart,
Esc clear, Esc hide (page still alive), then a real OS-level Ctrl+Alt+N bringing
the window back with the amount focused. The test dev database was deleted
afterwards.

Verification for the earlier bank review: `pnpm test` 16/16; `compactVnd` executed
for 1.25M–100M; an in-memory SQLite raw `DELETE` of a used category fails with
`FOREIGN KEY constraint failed`; Electron 43.4.0 reports Node 24.18.1; every
`file:line` in the bank checked to be within its file, and a sample checked to
point at the described code. Session record:
[sessions/4739417468984676989aa3d9.md](sessions/4739417468984676989aa3d9.md).

## Next steps

1. Commit the fast-entry work and walk the standard path once in the packaged
   build (the global shortcut and `hide-window` were tested only in a dev run).
2. Fix `compactVnd` and add `src/lib/format.ts` tests that pin it.
3. Give the day-detail list room at the default window size (the category chips
   take three rows).
4. Fix `bump-version.py` to validate the changelog before writing anything, and
   prove `release.yml` on a throwaway tag before the next real release.
5. Bring `main` up to date with `developing` (the release flow assumes it).
6. Decide on a linter and on a schema-migration approach before adding a column.

## Active decisions

- **Input time is the product metric** — see [rule/fast-entry-goal.md](rule/fast-entry-goal.md).
- **UI design goes through two skills** — see [rule/ui-design-skills.md](rule/ui-design-skills.md).
- **The renderer never closes the window**; it asks the main process to hide it
  (`hide-window`).
- **`node:sqlite` over `better-sqlite3`**: no native module to rebuild, nothing to
  unpack from the asar. Accepted risk: not yet stable in Node 24.
- **The version lives only in `package.json`.**
- **`db.js` and `reminder.js` never import `electron`**, so `pnpm test` runs on
  plain Node in CI.
- **Preload is `.cjs`** because `sandbox: true` forbids an ESM preload.
- The reminder relies on the single-threaded main process and a fully synchronous
  `tick` instead of the old Rust `FireLock` — an invariant to protect. See
  [rule/platform-conversion.md](rule/platform-conversion.md).
