---
title: Testing Conventions
category: rule
order: 7
purpose: Where tests live, what they run against, and what they deliberately assert on.
status: active
updated: 2026-08-16
source: electron/db.test.js, electron/reminder.test.js, package.json
confidence: confirmed
keywords: node:test, node --test, DatabaseSync :memory:, initSchema, shouldRemind, assert.throws
---

# Testing Conventions

> `node:test` only, one file per module under test, running against an in-memory SQLite and asserting on the Vietnamese message text. No framework, no fixtures, no mocks.

## What exists

16 tests in two files beside the modules they cover:

- **`electron/db.test.js`** — seeding idempotence, month aggregation, the joined
  row shape and ordering, insert/delete validation, `validDate` including impossible
  days, the delete-guard, deleting a missing row, the duplicate-name path (both on
  insert and on rename), settings round-trip.
- **`electron/reminder.test.js`** — `shouldRemind` across its whole truth table:
  silent before the time, fires at and after it, a previous day's stamp does not
  block, silent once something is logged, fires only once per day, a table test for
  malformed times, boundary parsing (`00:00`, `23:59`, whitespace-padded), and
  `dateKey` staying on the local day.

Run with `pnpm test`. The runner is Node's built-in — there is no vitest, no jest,
and no test dependency in `package.json`.

## The four conventions

1. **Tests target the plain module functions, never the IPC handlers.** A handler
   needs a live `app`, a `conn` and an `ipcMain`; a plain function takes a
   `DatabaseSync`. This is the whole reason `db.js` and `reminder.js` never import
   `electron` — see [db-module-api](../interface/db-module-api.md).
2. **The fixture is `new DatabaseSync(":memory:")` + `initSchema`.** No temp files,
   no fixture directory, no migration step — `initSchema` is idempotent DDL plus
   the seed, so every test starts from the same eight seeded categories.
3. **Assertions check the Vietnamese message content**, e.g.
   `assert.throws(fn, /đã tồn tại/)`, rather than an error class or code. That is a
   deliberate trade: it couples the tests to user-facing wording, and it is what
   makes a broken error path visible as a failing test rather than as a raw
   database string reaching the user. See
   [expense-and-category-rules](../behavior/expense-and-category-rules.md).
4. **The glob is quoted in the script.** `node --test electron/` treats the
   directory as a module and fails with `MODULE_NOT_FOUND`; `node --test
   "electron/*.test.js"` makes Node expand it, which also survives npm handing the
   line to `cmd.exe`.

`shouldRemind` is a pure function precisely so it can be tested without a clock, a
database, or a running app. Keep new scheduling logic on that side of the line.

## Gaps

🔴 There is **no frontend test at all** — no test file under `src/`. Everything in
`src/lib/format.ts` (the compact-money formatter, the local-date key that avoids
the UTC shift) is untested despite being pure and trivially testable. That is the
most obvious first gap to close.

🔴 **Nothing tests the IPC wiring.** A channel id typo between `main.js` and
`preload.cjs`, or a preload function missing from the `ExpenseApi` type, fails only
at runtime — `electron/` is outside the TypeScript project. The conversion verified
this once by driving the running renderer over CDP (`window.api.listCategories()`
etc., against both a dev run and the packaged build), but that check is not
automated. An Electron-aware runner such as Playwright's `_electron` would close it.

🟡 The `validDate` gap the Rust version had is now closed and covered — see
[date-and-money-formats](../data/date-and-money-formats.md).

## See also

- [ci-pipeline](ci-pipeline.md) — where `pnpm test` runs
- [vietnamese-error-strings](vietnamese-error-strings.md)
