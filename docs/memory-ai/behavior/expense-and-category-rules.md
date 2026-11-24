---
title: Expense and Category Rules
category: behavior
order: 4
purpose: What the write paths validate, refuse, and how they detect a duplicate.
status: active
updated: 2026-11-24
source: src-tauri/src/db.rs:154-197, src-tauri/src/db.rs:274-348, src-tauri/src/db.rs:405-420, src-tauri/src/db.rs:532-605
confidence: confirmed
verified_at: 2026-11-24
keywords: insert_expense, remove_expense, insert_category, rename_category, remove_category, duplicate_or_sql_err, SQLITE_CONSTRAINT_UNIQUE, extended_code, sort_order
---

# Expense and Category Rules

> Every readable rule lives in `db.rs`. The schema enforces several rules too — the amount `CHECK`, `NOT NULL`, the `UNIQUE` category name and, with `foreign_keys = ON`, the category foreign key — but only as raw driver errors, so `db.rs` checks first wherever the user needs a sentence.

## Adding an expense

`insert_expense` checks, in order:

1. `amount > 0` → *"Số tiền phải lớn hơn 0."* (the `CHECK` constraint backs this
   up; this check produces the readable message). `amount` is an `i64`, so a
   non-integer never reaches it — 🟡 inferred: Tauri's argument deserialisation
   would reject a fractional number before the command runs, with a non-Vietnamese
   message; the UI only ever sends integers;
2. `valid_date(spent_on)` → *"Ngày \"{date}\" không hợp lệ (định dạng
   YYYY-MM-DD)."* — rejects impossible days such as `2026-02-31` (see
   [date-and-money-formats](../data/date-and-money-formats.md));
3. the category exists → *"Loại chi tiêu không tồn tại."*

The note is trimmed by `insert_expense`; the empty-string default for a missing
note is applied one layer up, in the `add_expense` command wrapper
(`note.as_deref().unwrap_or("")`). On success the new row id
(`last_insert_rowid`) is returned.

## Deleting

`remove_expense` reports *"Không tìm thấy khoản chi cần xóa."* when zero rows were
affected — deleting a missing id is an error, not a silent no-op.

`remove_category` **counts referencing expenses first** and refuses while any
remain: *"Không thể xóa: còn {n} khoản chi thuộc loại này. Hãy xóa hoặc đổi loại
cho các khoản đó trước."* This is the guard that produces the readable message. The
database would refuse too: `init_schema` turns on `PRAGMA foreign_keys = ON` and
`category_id` references `categories(id)` with no `ON DELETE` clause (so
`NO ACTION`); a raw `DELETE` of a referenced category fails with `FOREIGN KEY
constraint failed` (checked against an in-memory database on 2026-11-24), but that
driver error carries no count and no Vietnamese sentence. The Settings screen
surfaces the rule as a hint before the user tries.

A category id that matches no row is also an error: *"Không tìm thấy loại chi tiêu
cần xóa."*

## Category names

`insert_category` and `rename_category` both trim the name (and the icon) and
reject an empty name (*"Tên loại chi tiêu không được để trống."*). A new category
gets `sort_order = COALESCE(MAX(sort_order), -1) + 1` (0 on an empty table), so it
lands at the end of the list. `rename_category` on an id that matches no row
reports *"Không tìm thấy loại chi tiêu cần sửa."*

## Duplicate detection

A duplicate name is detected by **SQLite's extended result code**:
`duplicate_or_sql_err` matches `rusqlite::Error::SqliteFailure(err, _)` with
`err.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE` (2067) and reports
*"Loại chi tiêu \"{name}\" đã tồn tại."*; anything else falls through to `sql_err`
(*"Lỗi cơ sở dữ liệu: …"*). The name column is the only UNIQUE constraint on
`categories`, so a UNIQUE violation there can only mean the name is taken.

History: v0.1.0 stringified the driver error and searched it for `"UNIQUE"`, which
would break on any reword of the driver's English message. The Electron build
switched to the numeric code; the Tauri code now does the same with rusqlite.

Tests: `category_names_are_unique_and_not_blank` (duplicate insert) and
`renaming_onto_an_existing_name_reports_the_duplicate` (rename onto an existing
name) both assert the "đã tồn tại" message. Observed through the real UI bridge on
2026-11-24 as well. See [testing-conventions](../rule/testing-conventions.md).

## See also

- [sqlite-schema](../data/sqlite-schema.md)
- [ipc-contract](../interface/ipc-contract.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
