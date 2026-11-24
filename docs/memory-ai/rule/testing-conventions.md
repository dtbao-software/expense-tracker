---
title: Testing Conventions
category: rule
order: 7
purpose: Where tests live, what they run against, and what they deliberately assert on.
status: active
updated: 2026-11-24
source: src-tauri/src/db.rs:481-618, src-tauri/src/reminder.rs:228-286, src/lib/quick-entry.test.js, src/lib/quick-entry.ts, src/lib/format.test.js, src/lib/format.ts, package.json, tsconfig.json
confidence: confirmed
verified_at: 2026-11-24
keywords: cargo test, cfg(test), open_in_memory, init_schema, should_remind, node:test, node --test, type stripping, quick-entry.test.js, assert contains
---

# Testing Conventions

> Rust unit tests beside the code they cover, against an in-memory SQLite and pure functions; plain `node:test` for the frontend's pure helpers. No framework, no fixtures, no mocks.

## What exists

30 tests: 14 in Rust (`cargo test` — 8 in `db.rs`, 6 in `reminder.rs`) and 16 under
`pnpm test` (12 in `src/lib/quick-entry.test.js`, 4 in `src/lib/format.test.js`).
The 16 JS tests passed on 2026-11-24 after the UI redesign; the Rust suite was not
re-run then (no Rust change).

- **`db.rs` `mod tests`** — seeding idempotence, month aggregation (per-day and
  per-month totals, another month not leaking in, `day_total`), insert validation
  (amount, malformed date, month 13, unknown category), `rejects_dates_that_do_not_exist`
  (Feb 29/31 in a common year, Apr 31, month 00, day 00; Feb 29 in a leap year
  accepted), `renaming_onto_an_existing_name_reports_the_duplicate`, the delete
  guard (refused while an expense remains, allowed after), unique and non-blank
  names, settings round-trip.
- **`reminder.rs` `mod tests`** — `should_remind` across its whole truth table:
  silent before the time, fires at and after it, a previous day's stamp does not
  block, silent once something is logged, fires only once per day, a table of
  malformed times, and `parse_hhmm` boundaries (`00:00`, `23:59`, space-padded).
- **`src/lib/quick-entry.test.js`** — `k` / `t` / `m` scaling (case-insensitive),
  non-multiplier keys, an empty amount, the `MAX_AMOUNT` cap; `defaultCategoryId`
  keeping a live selection, preferring a live remembered id, falling back to the
  first, `null` for no categories; `categoryAtShortcut` mapping `1`–`9` and
  ignoring everything else.
- **`src/lib/format.test.js`** — `dayLabel`: today, yesterday (including across a
  month and a year boundary), any other day as `dd/mm/yyyy`. Written first and seen
  failing (missing export) before the helper existed.

CI runs all three — see [ci-pipeline](ci-pipeline.md).

## The conventions

1. **Tests target the plain functions, never the `#[tauri::command]` wrappers.** A
   command needs `tauri::State` or an `AppHandle`; a plain function takes a
   `&Connection` or plain values. That split is why every query in `db.rs` takes
   `&Connection` — see [db-module-api](../interface/db-module-api.md).
2. **The Rust fixture is `mem()`:** `Connection::open_in_memory()` +
   `init_schema`. No temp files, no migration step — every test starts from the
   same eight seeded categories.
3. **Where the wording matters, assertions match the Vietnamese text** with
   `err.contains("…")` — the delete guard (`"Không thể xóa"`) and the duplicate name
   on insert and on rename (`"đã tồn tại"`). That couples those tests to
   user-facing wording on purpose: a broken error path shows up as a failing test,
   not as a raw database string reaching the user. Input-validation cases only
   assert `is_err()`. See [vietnamese-error-strings](vietnamese-error-strings.md).
4. **Frontend tests are plain `.js` importing the `.ts` module** (`./quick-entry.ts`,
   extension included), relying on Node's type stripping (default from Node 22.18).
   `tsc` never sees them (`allowJs` off) and Vite never bundles them (nothing
   imports them). The module under test must stay type-strippable and import-free:
   no enums, namespaces or parameter properties, no bundler-only imports.
5. **The node glob is quoted** in the `test` script — `node --test src/lib/` fails
   with `MODULE_NOT_FOUND`; the quoted glob lets Node expand it.

`should_remind` and the `quick-entry.ts` helpers are pure precisely so they can be
tested without a clock, a database, a DOM or a running app. Keep new logic on that
side of the line.

## Gaps

🔴 **`src/lib/format.ts` is tested only for `dayLabel`.** Its compact-money
formatter carries a confirmed defect at ≥10M (see
[date-and-money-formats](../data/date-and-money-formats.md)) and still has no test;
`format.test.js` is where that test belongs. No React component is tested.

🔴 **Nothing automated tests the IPC wiring.** Command names and argument keys in
`src/lib/api.ts` are hand-written strings; a typo fails only at runtime. On
2026-11-24 the whole bridge was exercised once by hand over CDP against a
`tauri dev` run (every `api.ts` function, plus the keyboard flow and the global
shortcut) — that is evidence for that commit, not a regression test.

## See also

- [ci-pipeline](ci-pipeline.md)
- [vietnamese-error-strings](vietnamese-error-strings.md)
