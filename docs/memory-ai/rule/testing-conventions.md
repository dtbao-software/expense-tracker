---
title: Testing Conventions
category: rule
order: 7
purpose: Where tests live, what they run against, and what they deliberately assert on.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs:474-582, src-tauri/src/reminder.rs:219
confidence: confirmed
keywords: cfg(test), open_in_memory, init_schema, should_remind, cargo test
---

# Testing Conventions

> Rust only, colocated in the module under test, running against an in-memory SQLite and asserting on the Vietnamese message text.

## What exists

12 tests, all in `src-tauri`, in two `#[cfg(test)] mod tests` blocks:

- **`db.rs`** — insert/delete expenses, category CRUD, the duplicate-name path, the
  delete-guard, month aggregation.
- **`reminder.rs`** — `should_remind` across its whole truth table: silent before
  the time, fires at and after it, a previous day's stamp does not block, silent
  once something is logged, fires only once per day, a table test for malformed
  times, and boundary parsing (`00:00`, `23:59`, whitespace-padded).

Run with `cd src-tauri && cargo test`.

## The three conventions

1. **Tests target the plain functions, never the `#[tauri::command]` wrappers.**
   A command needs Tauri managed state; a plain function takes `&Connection`. This
   is the whole reason `db.rs` is split that way — see
   [rust-db-module-api](../interface/rust-db-module-api.md).
2. **The fixture is `Connection::open_in_memory()` + `init_schema`.** No temp files,
   no fixture directory, no migration step — `init_schema` is idempotent DDL plus
   the seed, so every test starts from the same eight seeded categories.
3. **Assertions check the Vietnamese message content**, e.g.
   `.contains("đã tồn tại")`, rather than an error type or code. That is a
   deliberate trade: it couples the tests to user-facing wording, which is exactly
   what makes the fragile `"UNIQUE"` string-sniffing detectable if rusqlite ever
   rewords its errors. See
   [expense-and-category-rules](../behavior/expense-and-category-rules.md).

`should_remind` is a pure function precisely so it can be tested without a clock, a
database, or a running app. Keep new scheduling logic on that side of the line.

## Gaps

🔴 There is **no frontend test at all** — no vitest, no jest, no test file under
`src/`, and no test dependency in `package.json`. Everything in `src/lib/format.ts`
(the compact-money formatter, the local-date key that avoids the UTC shift) is
untested despite being pure and trivially testable. That is the most obvious first
gap to close.

🟡 The `valid_date` hole (accepts `2026-02-31`) has no test either — see
[date-and-money-formats](../data/date-and-money-formats.md).

## See also

- [ci-pipeline](ci-pipeline.md) — where `cargo test` runs
- [vietnamese-error-strings](vietnamese-error-strings.md)
