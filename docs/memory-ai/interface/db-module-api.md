---
title: db.rs and reminder.rs Internal API
category: interface
order: 3
purpose: The plain Rust functions behind the commands, the with_conn! macro, and the split that keeps them testable.
status: active
updated: 2026-11-24
source: src-tauri/src/db.rs:16-17, src-tauri/src/db.rs:61-385, src-tauri/src/db.rs:389-398, src-tauri/src/reminder.rs:18-187
confidence: confirmed
verified_at: 2026-11-24
keywords: with_conn, Db, db_path, open, init_schema, valid_date, sql_err, insert_expense, remove_expense, month_data, day_total, all_categories, insert_category, rename_category, remove_category, duplicate_or_sql_err, all_settings, setting, put_setting, should_remind, parse_hhmm, ensure_defaults, PendingInput, FireLock
---

# db.rs and reminder.rs Internal API

> Every query is a plain function over `&Connection`; the commands are one-line macro calls that lock the mutex and forward. That split is what makes the in-memory tests possible.

## The `with_conn!` macro

```
with_conn!($db:expr, |$conn:ident| $body:expr)
```

It locks `$db.0` (the `Mutex<Connection>` inside `Db`, registered as managed
state); on a poisoned lock it returns `Err("Cơ sở dữ liệu đang bị khóa.")`, so it
only type-checks inside a function returning `Result<_, String>`. It binds `$conn`
to `&*guard` and evaluates `$body` as the result — `$body` must itself be the
`Result<T, String>` the command returns. Every `db::` command is a single call into
this macro except `data_file_path`, which takes no state and calls `db_path()`.

## db.rs functions

| Signature (as text) | Notes |
|---|---|
| `db_path() -> Result<PathBuf, String>` | executable's folder + `data.db` |
| `open(path: &PathBuf) -> Result<Connection, String>` | opens, then `init_schema`; Vietnamese error naming the folder |
| `init_schema(conn) -> rusqlite::Result<()>` | public, idempotent DDL + seed |
| `valid_date(s: &str) -> bool` | private; shape check then `NaiveDate::from_ymd_opt` — see [date-and-money-formats](../data/date-and-money-formats.md) |
| `sql_err(e: rusqlite::Error) -> String` | private; `"Lỗi cơ sở dữ liệu: {e}"` |
| `insert_expense(conn, amount: i64, category_id: i64, spent_on: &str, note: &str) -> Result<i64, String>` | validates, trims note |
| `remove_expense(conn, id: i64) -> Result<(), String>` | not-found when 0 rows |
| `month_data(conn, year: i32, month: u32) -> Result<MonthData, String>` | joins categories, orders `spent_on DESC, id DESC`, accumulates totals in one pass |
| `day_total(conn, spent_on: &str) -> Result<i64, String>` | `COALESCE(SUM(amount_vnd), 0)`; **no command wraps it** — used by the reminder |
| `all_categories(conn) -> Result<Vec<Category>, String>` | `ORDER BY sort_order, id` |
| `insert_category(conn, name: &str, icon: &str) -> Result<i64, String>` | `sort_order = max + 1` |
| `rename_category(conn, id: i64, name: &str, icon: &str) -> Result<(), String>` | not-found when 0 rows |
| `remove_category(conn, id: i64) -> Result<(), String>` | usage-guarded, not-found when 0 rows |
| `duplicate_or_sql_err(e: rusqlite::Error, name: &str) -> String` | private; `SqliteFailure` with `extended_code == SQLITE_CONSTRAINT_UNIQUE` (2067) → "đã tồn tại", else `sql_err` |
| `all_settings(conn) -> Result<BTreeMap<String, String>, String>` | |
| `setting(conn, key: &str) -> Result<Option<String>, String>` | single-key read; no command wraps it |
| `put_setting(conn, key: &str, value: &str) -> Result<(), String>` | upsert |

`day_total` and `setting` exist for the reminder scheduler, not for the webview,
which reads settings in bulk via `get_settings`.

## reminder.rs items

| Item | Notes |
|---|---|
| `KEY_TIME`, `KEY_ENABLED`, `KEY_LAST_FIRED`, `AUTOSTART_FLAG` | `pub const`s: `"reminder_time"`, `"reminder_enabled"`, `"reminder_last_fired"`, `"--autostart"` |
| `DEFAULT_TIME`, `POLL` | private: `"20:00"`, 30 s |
| `PendingInput(pub AtomicBool)`, `FireLock(pub Mutex<()>)` | managed state, both `Default` |
| `ensure_defaults(conn) -> Result<(), String>` | seeds the two reminder keys when absent |
| `parse_hhmm(s: &str) -> Option<NaiveTime>` | private; trims, `split_once(':')`, so `"7:5"` parses |
| `should_remind(now: NaiveDateTime, reminder_hhmm: &str, has_entry_today: bool, last_fired_date: &str) -> bool` | the whole decision, I/O-free |
| `spawn(app: AppHandle)` | starts the polling thread |
| `open_input(app)`, `show_window(app)` | see [renderer-events](renderer-events.md) |
| `build_tray(app) -> tauri::Result<()>` | see [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md) |

## Why the split

`month_data(&conn, …)` and `should_remind(…)` can be called against
`Connection::open_in_memory()` or a fixed `NaiveDateTime` in a unit test;
`list_month(state)` and `tick(app)` cannot, because they need Tauri managed state or
an `AppHandle`. All 14 `cargo test` cases target the plain functions. See
[testing-conventions](../rule/testing-conventions.md).

## See also

- [ipc-contract](ipc-contract.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [reminder-scheduler](../behavior/reminder-scheduler.md)
