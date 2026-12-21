---
title: expense-core API (Model and Store)
category: interface
order: 3
purpose: The public functions and types of the shared core crate - input rules in model.rs and the user-scoped SQLite store in store.rs - and the split that keeps them testable.
status: active
updated: 2026-12-17
source: crates/expense-core/src/lib.rs, crates/expense-core/src/model.rs:7-139, crates/expense-core/src/store.rs:16-754, crates/expense-core/Cargo.toml, crates/expense-server/src/state.rs
confidence: confirmed
verified_at: 2026-11-24
keywords: expense_core, MAX_AMOUNT, model, store, legacy, sqlite feature, valid_date, normalize_username, check_password_strength, USERNAME_MAX, PASSWORD_MIN, SEED_CATEGORIES, open, is_legacy, init_schema, create_user, user_by_name, user_by_id, list_users, count_users, set_password_hash, insert_session, session_user, delete_session, delete_expired_sessions, insert_expense, remove_expense, month_data, day_total, count_expenses, insert_category, rename_category, remove_category, unique_or_sql_err, all_settings, setting, put_setting, UserRecord, sql_err, categories, Kind, set_category_kind, expenses_between, SEED_INCOME_CATEGORIES
---

# expense-core API (Model and Store)

> Every store function is a plain function over `&Connection` plus the acting user's id, returning `Result<_, String>` with a Vietnamese message; the server's handlers only forward to it on the blocking pool.

This replaces the v0.1.0 desktop `db.rs` (deleted in 0.2.0; see
[db-module-api](db-module-api.md) for what it was).

## Crate shape

`lib.rs` re-exports `Category`, `Expense`, `MonthData`, `User`. Modules: `model`
(always), `store` and `legacy` (feature `sqlite`, on by default; it pulls
`rusqlite` with `bundled`).

## model.rs

| Item | Contract |
|---|---|
| `Category`, `Expense`, `MonthData`, `User` | serde camelCase — see [domain-types](../data/domain-types.md) |
| `SEED_CATEGORIES: [(&str, &str); 8]` | name + emoji seeded for every new account |
| `valid_date(s) -> bool` | `YYYY-MM-DD` shape + a real day (`NaiveDate::from_ymd_opt`) |
| `USERNAME_MAX = 64`, `normalize_username(raw) -> Result<String, String>` | trims; refuses empty, > 64 chars, any whitespace or control char |
| `PASSWORD_MIN = 8`, `check_password_strength(pw) -> Result<(), String>` | length in characters only |
| `MAX_AMOUNT = 999_999_999_999` | largest expense in VND; the entry form's `MAX_AMOUNT`, now enforced on the server too |

## store.rs

Errors are Vietnamese; `sql_err` wraps driver errors as *"Lỗi cơ sở dữ liệu: …"*
(→ HTTP 500, see [rest-api](rest-api.md)).

| Signature (as text) | Notes |
|---|---|
| `SCHEMA_VERSION = 4`, `SETTING_KEY_MAX = 64`, `SETTING_VALUE_MAX = 1024` | |
| `open(path) -> Result<Connection, String>` | refuses a v0.1.0 file and a newer-version file, WAL, backup copy of an older file, `init_schema` |
| `atomic(conn, f) -> Result<T, String>` | `SAVEPOINT`-based all-or-nothing unit that nests; drop guard rolls back on error/panic — see [audit-log](../data/audit-log.md) |
| `is_legacy(conn) -> rusqlite::Result<bool>` | `categories` without `user_id` |
| `init_schema(conn)` | idempotent DDL + `user_version` — see [sqlite-schema](../data/sqlite-schema.md) |
| `create_user(conn, username, password_hash, is_admin) -> Result<i64, String>` | normalises the name; one `atomic` unit inserts the user and seeds categories; duplicate → "đã tồn tại" |
| `user_by_name(conn, name) -> Result<Option<UserRecord>, String>` | trims; case-insensitive via `COLLATE NOCASE` |
| `user_by_id`, `list_users` (ordered by id, no hashes), `count_users` | `UserRecord { user, password_hash }` is only for the auth layer |
| `set_password_hash(conn, user_id, hash)` | one `atomic` unit: update + delete **every** session of the user; unknown id → "Không tìm thấy tài khoản." |
| `insert_session(conn, token_hash, user_id, expires_at)` | |
| `session_user(conn, token_hash, now, renew_until) -> Result<Option<User>, String>` | expired → deleted and `None`; live → `expires_at = renew_until` (sliding) |
| `delete_session`, `delete_expired_sessions(conn, now) -> usize` | |
| `insert_expense(conn, user_id, amount, category_id, spent_on, note) -> i64` | 0 < amount ≤ `MAX_AMOUNT` (else *"Số tiền vượt quá giới hạn 999.999.999.999 ₫."*), `valid_date`, category must belong to the user; note trimmed |
| `remove_expense(conn, user_id, id)` | 0 rows → "Không tìm thấy khoản chi cần xóa." |
| `expense_by_id(conn, user_id, id)`, `category_by_id(conn, user_id, id)` | `Option`; another user's id reads as absent (pre-images for log summaries) |
| `frequent_amounts(conn, user_id, today)`, `frequent_amounts_now(conn, user_id)` | `Vec<FrequentAmount>` — see [frequent-amount-suggestions](../behavior/frequent-amount-suggestions.md) |
| `month_data(conn, user_id, year, month) -> MonthData` | month 1..=12; joins categories; `spent_on DESC, id DESC`; both sides split and summed in one pass |
| `day_total(conn, user_id, spent_on) -> i64` | validates the date; `COALESCE(SUM, 0)` — the reminder's question |
| `count_expenses(conn, user_id)` | used by the importer's "account must be empty" guard |
| `categories(conn, user_id, kind)` | one side, `ORDER BY sort_order, id` |
| `expenses_between`, `expenses_in_range`, `day_totals_between`, `month_totals_between`, `category_totals_between` | take a `Kind`: one side per call; `day_total` and `frequent_amounts` are spending only — [income-side](../data/income-side.md) |
| `set_category_kind(conn, user_id, id, kind) -> i64` | moves the category; returns how many records went with it |
| `insert_category`, `rename_category`, `remove_category` | see [expense-and-category-rules](../behavior/expense-and-category-rules.md) |
| `all_settings(conn, user_id) -> BTreeMap`, `setting(conn, user_id, key)`, `put_setting(conn, user_id, key, value)` | size-checked upsert — see [settings-store](../data/settings-store.md) |

**Writers go through `audit.rs`.** The server and CLI call `audit::add_expense`,
`remove_expense`, `add_category`, `update_category`, `remove_category`,
`put_setting`, `change_password`, `reset_password`, `create_user`,
`import_legacy` (each `atomic(store change + audit::record)`), not the raw writers
above — see [audit-log](../data/audit-log.md).

**Isolation contract:** rows of another user behave exactly like rows that do not
exist, so a guessed id reveals nothing. Tested by
`one_user_cannot_see_or_touch_another_users_rows`.

## How the server calls it

`AppState::db(f)` runs `f(&Connection)` on `tokio::task::spawn_blocking` under a
`Mutex<Connection>` (one connection for the whole server) and maps an `Err(String)`
through `ApiError::from_store`. Handlers pass the session user's id; they never
build SQL. A poisoned mutex (a panic in an earlier request) is recovered with
`PoisonError::into_inner` rather than locking everyone out until a restart — the SQL
runs in transactions, so the connection is still sound.

## Why the split

Every function takes `&Connection`, so the tests use
`Connection::open_in_memory()` + `init_schema` (`store::tests::mem()`), with
helpers `user()` and `category_id()`. See
[testing-conventions](../rule/testing-conventions.md).

## See also

- [rest-api](rest-api.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [legacy-import](../behavior/legacy-import.md)
