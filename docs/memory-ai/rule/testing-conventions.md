---
title: Testing Conventions
category: rule
order: 7
purpose: Where tests live, what they run against, and what they deliberately assert on.
status: active
updated: 2026-11-24
source: electron/db.test.js, electron/reminder.test.js, src/lib/quick-entry.test.js, package.json, tsconfig.json
confidence: inferred
verified_at: 2026-11-24
keywords: node:test, node --test, DatabaseSync :memory:, initSchema, shouldRemind, assert.throws, quick-entry.test.js, type stripping
---

# Testing Conventions

> `node:test` only, one file per module under test, running against an in-memory SQLite and, where the wording matters, asserting on the Vietnamese message text. No framework, no fixtures, no mocks.

## What exists

28 tests in three files beside the modules they cover (9 + 7 in `electron/`, 12 in
`src/lib/`):

- **`electron/db.test.js`** — seeding idempotence, month aggregation, the joined
  row shape and ordering, insert/delete validation, `validDate` including impossible
  days, the delete-guard, deleting a missing row, the duplicate-name path (both on
  insert and on rename), settings round-trip.
- **`electron/reminder.test.js`** — `shouldRemind` across its whole truth table:
  silent before the time, fires at and after it, a previous day's stamp does not
  block, silent once something is logged, fires only once per day, a table test for
  malformed times, boundary parsing (`00:00`, `23:59`, whitespace-padded), and
  `dateKey` staying on the local day.
- **`src/lib/quick-entry.test.js`** — the entry form's pure helpers: `k` / `t` /
  `m` scaling (case-insensitive), non-multiplier keys, an empty amount, the
  `MAX_AMOUNT` cap; `defaultCategoryId` keeping a live selection, preferring a live
  remembered id, falling back to the first category, and returning `null` for no
  categories; `categoryAtShortcut` mapping `1`–`9` and ignoring everything else.

Run with `pnpm test`, which is `node --test "electron/*.test.js"
"src/lib/*.test.js"`. The runner is Node's built-in — there is no vitest, no jest,
and no test dependency in `package.json`.

**Frontend tests are plain `.js` importing the `.ts` module** (`./quick-entry.ts`,
extension included). They rely on Node's built-in type stripping, on by default
from Node 22.18; the local Node is 22.23 and CI's `node-version: 22` resolves to a
current 22.x. `tsc` never sees the test files — `tsconfig.json` includes only
`src` without `allowJs`, so `.js` files are skipped — and Vite never bundles them
because nothing imports them. The module under test must therefore stay
type-strippable: no enums, namespaces or parameter properties, no imports that need
a bundler. `src/lib/quick-entry.ts` has no imports at all.

## The four conventions

1. **Tests target the plain module functions, never the IPC handlers.** A handler
   needs a live `app`, a `conn` and an `ipcMain`; a plain function takes a
   `DatabaseSync`. This is the whole reason `db.js` and `reminder.js` never import
   `electron` — see [db-module-api](../interface/db-module-api.md).
2. **The fixture is `new DatabaseSync(":memory:")` + `initSchema`.** No temp files,
   no fixture directory, no migration step — `initSchema` is idempotent DDL plus
   the seed, so every test starts from the same eight seeded categories.
3. **Where the wording matters, assertions match the Vietnamese text**, e.g.
   `assert.throws(fn, /đã tồn tại/)`, rather than an error class or code. That
   covers the delete guard (`/Không thể xóa/`), the missing-row messages
   (`/Không tìm thấy …/`) and the duplicate name on insert and on rename. It is a
   deliberate trade: it couples those tests to user-facing wording, and it is what
   makes a broken error path visible as a failing test rather than as a raw
   database string reaching the user. The input-validation cases — bad amount, bad
   date, unknown category, month 13, blank category name — only assert that the
   call throws, not what it says. See
   [expense-and-category-rules](../behavior/expense-and-category-rules.md).
4. **The glob is quoted in the script.** `node --test electron/` treats the
   directory as a module and fails with `MODULE_NOT_FOUND`; `node --test
   "electron/*.test.js"` makes Node expand it, which also survives npm handing the
   line to `cmd.exe`.

`shouldRemind` is a pure function precisely so it can be tested without a clock, a
database, or a running app. Keep new scheduling logic on that side of the line.

## Gaps

🔴 **`src/lib/format.ts` is still untested.** The first frontend tests cover only
`quick-entry.ts`. The compact-money formatter (with its confirmed ≥10M defect) and
the local-date key that avoids the UTC shift are pure and can be tested the same
way — that is the obvious next gap to close. No React component is tested.

🔴 **Nothing tests the IPC wiring.** A channel id typo between `main.js` and
`preload.cjs`, or a preload function missing from the `ExpenseApi` type, fails only
at runtime — `electron/` is outside the TypeScript project (`tsconfig.json`
includes only `src`). 🟡 inferred: the conversion is said to have checked this once
by driving the running renderer over CDP (`window.api.listCategories()` etc.,
against both a dev run and the packaged build); no commit or file records that run.
Either way the check is not automated. An Electron-aware runner such as
Playwright's `_electron` would close it.

🟡 The `validDate` gap the Rust version had is now closed and covered — see
[date-and-money-formats](../data/date-and-money-formats.md).

## See also

- [ci-pipeline](ci-pipeline.md) — where `pnpm test` runs
- [vietnamese-error-strings](vietnamese-error-strings.md)
