---
title: Expense and Category Rules
category: behavior
order: 4
purpose: What the write paths validate, refuse, and how they detect a duplicate.
status: active
updated: 2026-11-24
source: electron/db.js:37-38, electron/db.js:66-170, electron/db.js:268-362, electron/main.js:227-229, electron/db.test.js
confidence: confirmed
verified_at: 2026-11-24
keywords: insertExpense, removeCategory, duplicateOrSqlErr, errcode, SQLITE_CONSTRAINT_UNIQUE, sort_order
---

# Expense and Category Rules

> Every readable rule lives in `db.js`. The schema enforces several rules too — the amount `CHECK`, `NOT NULL`, the `UNIQUE` category name and, with `foreign_keys = ON`, the category foreign key — but only as raw driver errors, so `db.js` checks first wherever the user needs a sentence.

## Adding an expense

`insertExpense` checks, in order:

1. `Number.isInteger(amount) && amount > 0` → *"Số tiền phải lớn hơn 0."* (the
   `CHECK` constraint backs this up, but this check is what produces the readable
   message, and the integer test is what stops a float from reaching an INTEGER
   column);
2. `validDate(spentOn)` → *"Ngày \"{date}\" không hợp lệ (định dạng
   YYYY-MM-DD)."* — this now rejects impossible days such as `2026-02-31`, which
   the Rust version accepted;
3. the category exists → *"Loại chi tiêu không tồn tại."*

The note is trimmed by `insertExpense`; the empty-string default is applied one
layer up, in the `add-expense` IPC handler in `main.js` (`insertExpense` itself has
no default). On success the new row id is returned, forced through `Number()`
because `node:sqlite` may hand back a `bigint`.

## Deleting

`removeExpense` reports *"Không tìm thấy khoản chi cần xóa."* when zero rows were
affected — a delete of a missing id is an error, not a silent no-op.

`removeCategory` **counts referencing expenses first** and refuses while any
remain: *"Không thể xóa: còn {n} khoản chi thuộc loại này…"*. This is the guard
that produces the readable message. The database would refuse too: `initSchema`
turns on `PRAGMA foreign_keys = ON` and `category_id` references `categories(id)`
with no `ON DELETE` clause (so `NO ACTION`). A raw `DELETE` of a referenced
category fails with `FOREIGN KEY constraint failed` (extended code 787) — checked
against an in-memory database on 2026-11-24 — but that driver error carries no
count and no Vietnamese sentence. The Settings screen surfaces the rule as a hint
before the user tries.

A category id that matches no row is also an error: *"Không tìm thấy loại chi tiêu
cần xóa."*

## Category names

`insertCategory` and `renameCategory` both trim the name (and the icon) and reject
an empty name (*"Tên loại chi tiêu không được để trống."*). A new category gets
`sort_order = max + 1` (0 on an empty table), so it lands at the end of the list.
`renameCategory` on an id that matches no row reports *"Không tìm thấy loại chi
tiêu cần sửa."*

## Duplicate detection

A duplicate name is detected by **SQLite's extended result code**:
`duplicateOrSqlErr` checks `e.errcode === 2067` (`SQLITE_CONSTRAINT_UNIQUE`) and
reports *"Loại chi tiêu \"{name}\" đã tồn tại."*; anything else falls through to
the generic `sqlErr` formatter.

This replaces the Rust version's fragile approach of stringifying the driver error
and searching it for `"UNIQUE"`, which would have broken on any reword of the
driver's English message. `node:sqlite` exposes `errcode` on its errors, so the
check is now on a number that is part of SQLite's public API.

`db.test.js` asserts on the Vietnamese message for both a duplicate insert and a
rename onto an existing name, so a regression here is caught — see
[testing-conventions](../rule/testing-conventions.md).

## Telling a deliberate error from a driver error

Several functions throw their own Vietnamese `Error` from inside a `try` that also
wraps SQL calls. The catch clauses use `isSqliteError(e)` — presence of an
`errcode` property — to decide whether to rethrow as-is or re-wrap as
*"Lỗi cơ sở dữ liệu: …"*. Without that test, *"Loại chi tiêu không tồn tại."* would
reach the user wrapped in a database-error prefix.

## See also

- [sqlite-schema](../data/sqlite-schema.md)
- [ipc-contract](../interface/ipc-contract.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
