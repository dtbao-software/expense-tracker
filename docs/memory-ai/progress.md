---
title: Progress
updated: 2026-08-16
---

# Progress

> Current delivery state — what works, what's left, known issues. Update at every checkpoint (feature shipped, milestone, direction change).

## What works

- Month calendar with per-day totals and heat shading; prev/next month and a
  "Hôm nay" jump.
- Expense entry: grouped-digit amount field, quick-add chips, category chips,
  native date picker, optional note. Server-side validation with Vietnamese errors.
- Day detail list with per-row delete.
- Month summary: total, average per spending day, delta vs the previous month.
- User-defined categories: add / rename / change icon / delete, with a guard that
  refuses to delete a category that still has expenses.
- Reminder: configurable time, on/off, fires at most once a day and only when the
  day has no expense; opens the input form via notification, tray, or Ctrl+N.
- Tray-resident lifecycle: X hides, single instance, autostart with Windows.
- SQLite stored next to the executable, with the path surfaced in Settings and a
  button to open the folder.
- Per-user NSIS installer (no admin), custom app icon.
- CI on every branch: tsc + vite build, then `node --test`.
- 16 Node tests covering the DB layer, `validDate`, and the whole `shouldRemind`
  truth table.
- Release pipeline: `bump-version.py` sets the version everywhere from one
  argument, and pushing a tag `v*` builds and publishes the installer as a GitHub
  Release. `package.json` is the single source of truth.
- `CHANGELOG.md` (Keep a Changelog) and an English `README.md` with badges.

**Platform: Electron.** Converted from Tauri v2 + Rust on 2026-08-16 with full
feature parity and no change to the UI or the `data.db` format. Verified end to end
in both a dev run and the packaged build: the preload bridge, all CRUD, the
Vietnamese error strings, the settings defaults, the data-file path, and the
reminder firing once and only once per day. See
[rule/platform-conversion.md](rule/platform-conversion.md).

## What's left

- No frontend tests at all — `src/lib/format.ts` is pure and untested. Highest-value
  first step. See [rule/testing-conventions.md](rule/testing-conventions.md).
- No test of the IPC wiring: a channel-id typo between `main.js` and `preload.cjs`
  fails only at runtime. Verified once by hand over CDP, not automated.
- No linter. `cargo fmt --check` and `clippy -D warnings` went with the Rust crate
  and nothing replaced them, so `electron/` is checked by nothing but its tests.
- No schema migration path. `initSchema` is `CREATE TABLE IF NOT EXISTS` only, with
  no version row, so an existing user's database cannot gain a column.
  See [data/sqlite-schema.md](data/sqlite-schema.md).
- No editing of an existing expense — only add and delete.
- No reporting beyond the month view (no category breakdown, no export).
- No signing of the installer, so Windows SmartScreen warns on first run.

## Known issues

- 🟡 `node:sqlite` is still flagged experimental by Node. Verified working on
  Electron 43 / Node 24.18; a future Electron that changes or drops it is the
  standing risk of that choice.
- 🟡 The installer is ≈100 MB and the unpacked app ≈356 MB, against a few MB under
  Tauri. That is Chromium.
- 🟡 `docs/scripts/build-run-dev.py` writes raw SQL against the schema with no
  shared constant; a schema rename breaks `--remind-now` silently.
  See [behavior/build-scripts.md](behavior/build-scripts.md).
- 🟡 Changing the app icon now requires regenerating `electron/icons/tray.png` by
  hand — the tray no longer inherits the app icon, and a stale tray icon is silent.
  See [rule/app-icon-regeneration.md](rule/app-icon-regeneration.md).
- 🟡 `setAutostart` reports no error on failure; the Settings screen's re-read of
  `isAutostart` is the only feedback the user gets.
- CI never builds the installer, so a broken NSIS bundle is only caught locally.
  See [rule/ci-pipeline.md](rule/ci-pipeline.md).

## Fixed by the Electron conversion

- `validDate` now rejects impossible dates such as `2026-02-31`, with tests.
- Duplicate category names are detected by SQLite's extended result code (2067)
  rather than by matching `"UNIQUE"` in the driver's English error text.
- A changed `.ico` can no longer fail to reach the built exe while the build stays
  green; electron-builder re-embeds it every package.
- The `src-tauri/Cargo.toml` line-ending noise in a fresh Windows clone is gone with
  the file. The repo still has no `.gitattributes` pinning `eol`, so the same class
  of problem can reappear on another file.
