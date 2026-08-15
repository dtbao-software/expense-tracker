---
title: Expense and Category Rules
category: behavior
order: 4
purpose: What the write paths validate, refuse, and how they detect a duplicate.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs:152-341
confidence: confirmed
keywords: insert_expense, remove_category, duplicate_or_sql_err, UNIQUE, sort_order
---

# Expense and Category Rules

> Validation lives in Rust, not in the schema: the amount check is the only rule SQLite enforces on its own.

## Adding an expense

`insert_expense` checks, in order:

1. `amount > 0` → *"Số tiền phải lớn hơn 0."* (the `CHECK` constraint backs this up,
   but the Rust check is what produces the readable message);
2. `valid_date(spent_on)` → *"Ngày \"{date}\" không hợp lệ (định dạng
   YYYY-MM-DD)."*;
3. the category exists → *"Loại chi tiêu không tồn tại."*

The note is trimmed and defaults to an empty string. On success the new row id is
returned.

## Deleting

`remove_expense` reports *"Không tìm thấy khoản chi cần xóa."* when zero rows were
affected — a delete of a missing id is an error, not a silent no-op.

`remove_category` **counts referencing expenses first** and refuses while any
remain: *"Không thể xóa: còn {n} khoản chi thuộc loại này…"*. This is the guard
that protects spending history, and it lives entirely in Rust — the FK has no
`ON DELETE` clause, so the database would happily allow the delete on its own.
The Settings screen surfaces this as a hint before the user tries.

## Category names

`insert_category` and `rename_category` both trim the name and reject an empty one
(*"Tên loại chi tiêu không được để trống."*). A new category gets
`sort_order = max + 1`, so it lands at the end of the list.

## Duplicate detection

⚠️ Worth knowing before changing anything here: a duplicate name is detected by
**stringifying the rusqlite error and checking whether it contains `"UNIQUE"`**
(`duplicate_or_sql_err`), then reporting *"Loại chi tiêu \"{name}\" đã tồn
tại."*; anything else falls through to the generic `sql_err` formatter.

That is fragile — it depends on the driver's English error text, so a rusqlite
upgrade that rewords the message turns a friendly duplicate warning into a raw
database error. A more robust equivalent matches
`rusqlite::Error::SqliteFailure` with the `ConstraintViolation` /
`SQLITE_CONSTRAINT_UNIQUE` code. The existing tests assert on the Vietnamese
message, so they would catch the regression — see
[testing-conventions](../rule/testing-conventions.md).

## See also

- [sqlite-schema](../data/sqlite-schema.md)
- [tauri-commands](../interface/tauri-commands.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
