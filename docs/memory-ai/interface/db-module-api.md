---
title: db.js and reminder.js Module API
category: interface
order: 3
purpose: The plain functions behind the IPC handlers, and the rule that keeps them testable.
status: active
updated: 2026-08-16
source: electron/db.js, electron/reminder.js
confidence: confirmed
verified_at: 2026-11-24
keywords: open, initSchema, insertExpense, removeExpense, monthData, dayTotal, allCategories, insertCategory, renameCategory, removeCategory, allSettings, setting, putSetting, validDate, sqlErr, shouldRemind, parseHhmm, dateKey, DatabaseSync
---

# `db.js` and `reminder.js` Module API

> Every query is a plain function taking a `DatabaseSync` as its first argument, and neither module imports `electron`. That is what makes the tests run under bare `node --test`.

## The rule that replaced the `with_conn!` macro

The Rust version had one shared `Mutex<Connection>` and a macro that locked it for
every command. There is no lock now: `node:sqlite` is synchronous and the Electron
main process is single-threaded, so `let conn` in `main.js` is simply passed to each
function. The IPC handlers are one-liners:

```
handle("list-month", (year, month) => db.monthData(conn, year, month));
```

The uniform error envelope lives in `main.js`'s `handle()`, not in these modules —
they just throw. See [ipc-contract](ipc-contract.md).

**The hard rule: `db.js` and `reminder.js` must never import `electron`.** Anything
needing `app`, `dialog`, `Tray` or `Notification` belongs in `main.js`. This is why
`dbPath()` lives in `main.js` and not next to `open()`.

## `electron/db.js`

Everything throws an `Error` whose `message` is the Vietnamese sentence shown to
the user; nothing returns an error value.

| Signature (as text) | Notes |
|---|---|
| `open(file: string) -> DatabaseSync` | opens and calls `initSchema`; both failures are reported with the "folder may not be writable" message naming the path |
| `initSchema(db)` | exported, idempotent DDL + seed |
| `validDate(s: string) -> boolean` | exported for its test; see [date-and-money-formats](../data/date-and-money-formats.md) |
| `insertExpense(db, amount, categoryId, spentOn, note) -> number` | returns the new row id |
| `removeExpense(db, id)` | |
| `monthData(db, year, month) -> MonthData` | joins categories, orders `spent_on DESC, id DESC`, accumulates totals in one pass |
| `dayTotal(db, spentOn) -> number` | `COALESCE(SUM(amount_vnd), 0)`; **no IPC channel exposes it** — called by the scheduler |
| `allCategories(db) -> Category[]` | |
| `insertCategory(db, name, icon) -> number` | |
| `renameCategory(db, id, name, icon)` | |
| `removeCategory(db, id)` | usage-guarded |
| `allSettings(db) -> Record<string,string>` | |
| `setting(db, key) -> string \| null` | single-key read; no IPC channel exposes it |
| `putSetting(db, key, value)` | upsert |
| `SEED_CATEGORIES` | exported so the test can assert the count without repeating it |

Private: `message(e)`, `sqlErr(e)` (`"Lỗi cơ sở dữ liệu: {e}"`),
`duplicateOrSqlErr(e, name)`, `isSqliteError(e)`, and the constant
`SQLITE_CONSTRAINT_UNIQUE = 2067`.

**`isSqliteError` is load-bearing.** Several functions throw their own Vietnamese
`Error` from inside a `try` that also wraps SQL calls. The catch has to tell the
two apart, or a deliberate message like *"Loại chi tiêu không tồn tại."* would be
re-wrapped as *"Lỗi cơ sở dữ liệu: …"*. It distinguishes them by the presence of
the driver's `errcode` property.

Two functions are deliberately not on the IPC surface: `dayTotal` and `setting`
exist for the scheduler. The renderer reads settings in bulk via `get-settings`.

## `electron/reminder.js`

Pure. No I/O, no `electron`, no database.

| Signature (as text) | Notes |
|---|---|
| `parseHhmm(s) -> number \| null` | `"HH:MM"` as minutes since midnight; `null` for anything malformed |
| `dateKey(d: Date) -> string` | local `YYYY-MM-DD` |
| `shouldRemind(now: Date, reminderHhmm, hasEntryToday, lastFiredDate) -> boolean` | the whole decision |

Exported constants: `KEY_TIME`, `KEY_ENABLED`, `KEY_LAST_FIRED`, `DEFAULT_TIME`
(`"20:00"`), `POLL_MS` (30000), `AUTOSTART_FLAG` (`"--autostart"`).

## Why the split

`monthData(db, …)` can be called against `new DatabaseSync(":memory:")` in a unit
test, with no Electron binary, no display and no app lifecycle. All tests target
these plain functions. See [testing-conventions](../rule/testing-conventions.md).

## See also

- [ipc-contract](ipc-contract.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [reminder-scheduler](../behavior/reminder-scheduler.md)
