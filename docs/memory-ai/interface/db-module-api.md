---
title: db.rs Internal API (v0.1.0, removed)
category: interface
order: 99
purpose: Historical record of the desktop app's own SQLite module, deleted in 0.2.0 when the data moved to the server.
status: deprecated
superseded_by: interface/core-store-api.md
updated: 2026-11-24
source: crates/expense-core/src/store.rs, crates/expense-core/src/legacy.rs:167-187, src-tauri/src/lib.rs, src-tauri/src/reminder.rs
confidence: confirmed
verified_at: 2026-11-24
keywords: db.rs, with_conn, Db, db_path, data_file_path, ensure_defaults, KEY_LAST_FIRED, v0.1.0
---

# db.rs Internal API (v0.1.0, removed)

> Replaced by the server-side store in `crates/expense-core` — see [core-store-api](core-store-api.md). `src-tauri/src/db.rs` no longer exists (deleted in `cc0323c`); the last version is in git at `cc0323c^`.

## What it was

Until 0.2.0 the desktop app owned its data. `src-tauri/src/db.rs` held:

- `Db(Mutex<Connection>)` managed state and a `with_conn!` macro that locked it
  (poisoned → *"Cơ sở dữ liệu đang bị khóa."*) and forwarded to a plain function;
- `db_path()` = `<exe folder>/data.db`, `open()`, `init_schema()` with three
  ownerless tables (DDL preserved as `V010_SCHEMA` in `legacy.rs` tests);
- the same plain query functions the store has now, minus the `user_id` argument
  (`insert_expense`, `month_data`, `day_total`, category and settings functions),
  and `duplicate_or_sql_err` (now `unique_or_sql_err`);
- ten `#[tauri::command]` wrappers, including `data_file_path` for the Settings
  "open data folder" button.

`reminder.rs` then read settings and `day_total` straight from that connection and
seeded defaults with `ensure_defaults`; `KEY_LAST_FIRED` was an account setting.

## Where each piece went

| v0.1.0 | 0.2.0 |
|---|---|
| query functions | `expense_core::store`, each with `user_id` — [core-store-api](core-store-api.md) |
| 10 data commands | REST routes — [rest-api](rest-api.md); one desktop proxy command `api_request` — [ipc-contract](ipc-contract.md) |
| `data_file_path` / reveal in Explorer | removed (no local data) |
| `ensure_defaults` | read-time defaults — [settings-store](../data/settings-store.md) |
| `reminder_last_fired` setting | `client.json` `reminderLastFired` — [client-config](../data/client-config.md) |
| `fatal()` message box on an unopenable DB | removed with the database — [app-startup](../behavior/app-startup.md) |

## See also

- [core-store-api](core-store-api.md)
- [platform-conversion](../rule/platform-conversion.md)
