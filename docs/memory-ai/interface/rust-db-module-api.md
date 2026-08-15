---
title: db.rs Internal API and the with_conn! Macro
category: interface
order: 3
purpose: The plain functions behind the commands, and the macro every command is built from.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs
confidence: confirmed
keywords: with_conn, db_path, open, init_schema, insert_expense, month_data, day_total, all_categories, insert_category, rename_category, remove_category, all_settings, setting, put_setting, sql_err
---

# db.rs Internal API and the `with_conn!` Macro

> Every query is a plain function over `&Connection`; the commands are one-line macro calls that lock the mutex and forward. That split is what makes the tests possible.

## The macro contract

```
with_conn!($db:expr, |$conn:ident| $body:expr)
```

It locks `$db.0` (a `Mutex<Connection>`); on a poisoned lock it returns
`Err("Cơ sở dữ liệu đang bị khóa.".to_string())`, which means it only type-checks
inside a function already returning `Result<_, String>`. It binds `$conn` to
`&*guard` and evaluates `$body` as the macro's result — so `$body` must itself be
the `Result<T, String>` the command returns.

Every command in the module is a single call into this macro. The one exception is
`data_file_path`, which takes no `Db` state and calls `db_path()` directly.

## Functions

| Signature (as text) | Notes |
|---|---|
| `db_path() -> Result<PathBuf, String>` | executable's folder + `data.db` |
| `open(path: &PathBuf) -> Result<Connection, String>` | opens, then calls `init_schema` |
| `init_schema(conn: &Connection) -> rusqlite::Result<()>` | public, idempotent DDL + seed |
| `valid_date(s: &str) -> bool` | private; see [date-and-money-formats](../data/date-and-money-formats.md) |
| `sql_err(e: rusqlite::Error) -> String` | private; `"Lỗi cơ sở dữ liệu: {e}"` |
| `insert_expense(conn, amount: i64, category_id: i64, spent_on: &str, note: &str) -> Result<i64, String>` | |
| `remove_expense(conn, id: i64) -> Result<(), String>` | |
| `month_data(conn, year: i32, month: u32) -> Result<MonthData, String>` | joins categories, orders `spent_on DESC, id DESC`, accumulates totals in one pass |
| `day_total(conn, spent_on: &str) -> Result<i64, String>` | `COALESCE(SUM(amount_vnd), 0)`; **no command wraps it** — called by the reminder |
| `all_categories(conn) -> Result<Vec<Category>, String>` | |
| `insert_category(conn, name: &str, icon: &str) -> Result<i64, String>` | |
| `rename_category(conn, id: i64, name: &str, icon: &str) -> Result<(), String>` | |
| `remove_category(conn, id: i64) -> Result<(), String>` | usage-guarded |
| `duplicate_or_sql_err(e: rusqlite::Error, name: &str) -> String` | private |
| `all_settings(conn) -> Result<BTreeMap<String, String>, String>` | |
| `setting(conn, key: &str) -> Result<Option<String>, String>` | single-key read; no command wraps it |
| `put_setting(conn, key: &str, value: &str) -> Result<(), String>` | upsert |

Two functions are deliberately internal-only: `day_total` and `setting` exist for
the reminder scheduler, not for the webview. The webview reads settings in bulk via
`get_settings`.

## Why the split

`month_data(&conn, …)` can be called against a `Connection::open_in_memory()` in a
unit test; `list_month(state)` cannot, because it needs Tauri managed state. All
tests target the plain functions. See
[testing-conventions](../rule/testing-conventions.md).

## See also

- [tauri-commands](tauri-commands.md)
- [sqlite-schema](../data/sqlite-schema.md)
