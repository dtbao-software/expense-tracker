---
title: Progress
updated: 2026-11-24
---

# Progress

> Current delivery state — what works, what's left, known issues. Update at every checkpoint (feature shipped, milestone, direction change).

## What works

- Month calendar with per-day totals and heat shading; prev/next month and a
  "Hôm nay" jump.
- Expense entry: grouped-digit amount field, quick-add chips, category chips,
  native date picker, optional note. Server-side validation with Vietnamese errors.
- **Fast keyboard entry** (2026-11-24, [rule/fast-entry-goal.md](rule/fast-entry-goal.md)):
  caret in the amount field on open; `50k` / `2tr` suffixes; `Alt+1…9` and arrow
  keys for the category, with badges while Alt is held; the last-used category
  remembered across restarts (`last_category_id`); a "Đã lưu …" line that replaces
  the hint for 3 s; Esc clears the form, or hides the window when empty; a
  system-wide `Ctrl+Alt+N` opens the form from the tray. Walked end to end on a dev
  run with real key events and a real OS-level Ctrl+Alt+N.
- Day detail list with per-row delete.
- Month summary: total, average per spending day, delta vs the previous month.
- User-defined categories: add / rename / change icon / delete, with a guard that
  refuses to delete a category that still has expenses.
- Reminder: configurable time, on/off, fires at most once a day and only when the
  day has no expense; opens the input form via notification, tray, or Ctrl+N.
- Tray-resident lifecycle: X or Esc-on-empty-form hides, single instance, autostart
  with Windows, global Ctrl+Alt+N. 15 IPC channels.
- SQLite stored next to the executable, with the path surfaced in Settings and a
  button to open the folder.
- Per-user NSIS installer (no admin), custom app icon.
- CI on every branch: tsc + vite build, then `node --test`.
- 28 Node tests: 16 over the DB layer, `validDate` and the whole `shouldRemind`
  truth table, plus 12 over the entry helpers in `src/lib/quick-entry.ts` — 28/28
  pass on 2026-11-24; `pnpm build` (tsc + Vite) clean.

**Platform: Electron** (converted from Tauri v2 + Rust on 2026-08-16, committed as
`d05b8ad`, `7fde288`, `5f71680`). See [rule/platform-conversion.md](rule/platform-conversion.md).

**Memory bank:** bootstrap-verified against the source on 2026-11-24 — every
durable doc re-checked claim by claim, line ranges re-derived, `verified_at` set.
22 docs confirmed, 9 inferred (each carries at least one inline 🟡 claim).

## What's left

- `src/lib/format.ts` is still untested (only `quick-entry.ts` has tests). A test
  there would have caught the `compactVnd` defect below. No component tests. See
  [rule/testing-conventions.md](rule/testing-conventions.md).
- No test of the IPC wiring: a channel-id typo between `main.js` and `preload.cjs`
  fails only at runtime.
- No linter; `electron/` is checked by nothing but its tests.
- No schema migration path (`CREATE TABLE IF NOT EXISTS` only, no version row).
  See [data/sqlite-schema.md](data/sqlite-schema.md).
- No editing of an existing expense — only add and delete.
- No reporting beyond the month view (no category breakdown, no export).
- No signing of the installer, so Windows SmartScreen warns on first run.

## Known issues

Confirmed code defects found by the 2026-11-24 review (not fixed yet; the
expense-form `Error: ` prefix from that review is fixed):

- 🟢 `compactVnd` drops digits for amounts that round to a multiple of ten million:
  10M → "1tr", 20M → "2tr", 100M → "1tr" in the calendar cells (run and observed).
  See [data/date-and-money-formats.md](data/date-and-money-formats.md).
- 🟢 The Electron `release.yml` has never produced a release: `v0.1.0` was built by
  the Tauri-era workflow, and a re-run on 2026-08-16 failed at the publish step.
  See [rule/release-process.md](rule/release-process.md).
- 🟢 `bump-version.py` refuses a duplicate changelog section only after it has
  already rewritten `package.json` and the README badge.
- 🟢 `main` (`6f80aba`) is behind `developing` and lacks the release commit; the
  `v0.1.0` tag sits on `developing`. See [rule/git-commit-policy.md](rule/git-commit-policy.md).
- 🟢 `app-icon.svg`'s header comment still says to regenerate `src-tauri/icons/`
  with `pnpm tauri icon`. See [rule/app-icon-regeneration.md](rule/app-icon-regeneration.md).
- 🟢 `electron/main.js` hard-codes the dev URL port 1430; `build-run-dev.py` probes
  the Vite port but sets no `ELECTRON_RENDERER_URL`, so a port change would drift.
- 🟢 `reminder_enabled` is read two ways: the scheduler fires only on `"1"`, the
  Settings switch shows "on" for anything but `"0"`. Only a hand-edited value
  exposes it. See [data/settings-store.md](data/settings-store.md).
- 🟢 The autostart toast reflects the requested value, not the re-read state.
- 🟢 A live `open-input` delivery does not clear the pending flag, so a renderer
  reload re-opens the form. Harmless. See [interface/renderer-events.md](interface/renderer-events.md).
- 🟢 At the default 1180×800 window the day-detail list gets about 60px: the eight
  category chips wrap to three rows and the entry form takes the rest of the
  sidebar. Pre-existing (the fast-entry change added 4px); measured on a dev run,
  not fixed.
- 🟢 The form's hint advertises `Ctrl+Alt+N` even when registering it failed
  because another app owns the chord (the main process only logs a warning).

Standing risks:

- 🟡 `node:sqlite` is a release candidate (Stability 1.2) in Node 24, not yet
  stable; a future Electron that changes it is the standing risk of that choice.
- 🟡 The installer is ≈100 MB and the unpacked app ≈356 MB (measured at the
  2026-08-16 build, not re-measured), against a few MB under Tauri.
- 🟡 `docs/scripts/build-run-dev.py` writes raw SQL against the schema; renaming a
  settings key breaks `--remind-now` silently (renaming a table or column fails
  loudly). See [behavior/build-scripts.md](behavior/build-scripts.md).
- CI never builds the installer, so a broken NSIS bundle is only caught locally.
  See [rule/ci-pipeline.md](rule/ci-pipeline.md).
- The repo has no `.gitattributes` pinning `eol`; line-ending noise can reappear.
