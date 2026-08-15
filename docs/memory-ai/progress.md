---
title: Progress
updated: 2026-08-15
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
- CI on every branch: tsc + vite build, rustfmt, clippy `-D warnings`, `cargo test`.
- 12 Rust tests covering the DB layer and the whole `should_remind` truth table.
- Release pipeline: `bump-version.py` sets the version everywhere from one
  argument, and pushing a tag `v*` builds and publishes the installer as a GitHub
  Release. `src-tauri/Cargo.toml` is the single source of truth.
- `CHANGELOG.md` (Keep a Changelog) and an English `README.md` with badges.

## What's left

- No frontend tests at all — `src/lib/format.ts` is pure and untested. Highest-value
  first step. See [rule/testing-conventions.md](rule/testing-conventions.md).
- No schema migration path. `init_schema` is `CREATE TABLE IF NOT EXISTS` only, with
  no version row, so an existing user's database cannot gain a column.
  See [data/sqlite-schema.md](data/sqlite-schema.md).
- No editing of an existing expense — only add and delete.
- No reporting beyond the month view (no category breakdown, no export).
- No signing of the installer, so Windows SmartScreen warns on first run.

## Known issues

- 🟡 `valid_date` accepts impossible dates such as `2026-02-31` (bare 1..=31 day
  range, no per-month check) and has no test.
  See [data/date-and-money-formats.md](data/date-and-money-formats.md).
- 🟡 Duplicate category names are detected by string-matching `"UNIQUE"` in the
  rusqlite error text; a driver reword turns a friendly message into a raw DB error.
  See [behavior/expense-and-category-rules.md](behavior/expense-and-category-rules.md).
- 🟡 `docs/scripts/build-run-dev.py` writes raw SQL against the schema with no
  shared constant; a schema rename breaks `--remind-now` silently.
  See [behavior/build-scripts.md](behavior/build-scripts.md).
- ⚠️ `cargo build` does not reliably re-embed a changed `.ico`; the exe keeps the old
  icon while the build stays green. `cargo clean -p quan-ly-chi-tieu` first.
  See [rule/app-icon-regeneration.md](rule/app-icon-regeneration.md).
- CI never builds the installer, so a broken NSIS bundle is only caught locally.
  See [rule/ci-pipeline.md](rule/ci-pipeline.md).
- `src-tauri/Cargo.toml` shows as modified in a fresh clone on Windows, but the
  diff is empty — it is line-ending normalisation (LF in the index, CRLF in the
  working copy), not a pending change. The repo has no `.gitattributes` pinning
  `eol`, so this will keep reappearing.
