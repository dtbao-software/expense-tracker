---
title: Expense and Category Rules
category: behavior
order: 4
purpose: What the write paths validate, refuse, and how they detect a duplicate.
status: active
updated: 2026-08-16
source: electron/db.js:118-320
confidence: confirmed
keywords: insertExpense, removeCategory, duplicateOrSqlErr, errcode, SQLITE_CONSTRAINT_UNIQUE, sort_order
---

# Expense and Category Rules

> Validation lives in `db.js`, not in the schema: the amount check is the only rule SQLite enforces on its own.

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

The note is trimmed and defaults to an empty string. On success the new row id is
returned, forced through `Number()` because `node:sqlite` may hand back a `bigint`.

## Deleting

`removeExpense` reports *"Không tìm thấy khoản chi cần xóa."* when zero rows were
affected — a delete of a missing id is an error, not a silent no-op.

`removeCategory` **counts referencing expenses first** and refuses while any
remain: *"Không thể xóa: còn {n} khoản chi thuộc loại này…"*. This is the guard
that protects spending history, and it lives entirely in `db.js` — the FK has no
`ON DELETE` clause, so the database would happily allow the delete on its own.
The Settings screen surfaces this as a hint before the user tries.

## Category names

`insertCategory` and `renameCategory` both trim the name and reject an empty one
(*"Tên loại chi tiêu không được để trống."*). A new category gets
`sort_order = max + 1`, so it lands at the end of the list.

## Duplicate detection

A duplicate name is detected by **SQLite's extended result code**:
`duplicateOrSqlErr` checks `e.errcode === 2067` (`SQLITE_CONSTRAINT_UNIQUE`) and
reports *"Loại chi tiêu \"{name}\" đã tồn tại."*; anything else falls through to
the generic `sqlErr` formatter.

This replaces the Rust version's fragile approach of stringifying the driver error
and searching it for `"UNIQUE"`, which would have broken on any reword of the
driver's English message. `node:sqlite` exposes `errcode` on its errors, so the
check is now on a number that is part of SQLite's public API.

Both `db.test.js` and the packaged smoke path assert on the Vietnamese message, so
a regression here is caught — see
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
