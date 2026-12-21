---
title: Expense and Category Rules
category: behavior
order: 4
purpose: What the write paths validate, refuse, and how they detect a duplicate, per account.
status: active
updated: 2026-12-17
source: crates/expense-core/src/store.rs, crates/expense-core/src/model.rs, crates/expense-server/src/api.rs, crates/expense-server/src/error.rs, crates/expense-server/tests/hardening.rs
confidence: confirmed
verified_at: 2026-11-24
keywords: insert_expense, remove_expense, insert_category, rename_category, remove_category, category_belongs, unique_or_sql_err, SQLITE_CONSTRAINT_UNIQUE, extended_code, sort_order, MAX_AMOUNT, user_id, kind, category_name_err, set_category_kind
---

# Expense and Category Rules

> Every readable rule lives in `expense-core` `store.rs` and acts on one account; the schema backs several of them up (amount `CHECK`, `UNIQUE (user_id, name)`, the category FK) but only with raw driver errors, so the store checks first wherever the user needs a sentence.

Since 0.2.0 the rules run on the server; the HTTP status each message maps to is in
[rest-api](../interface/rest-api.md) (*"Không tìm thấy…"* → 404, *"…đã tồn tại"* →
409, other validation → 400).

## Adding an expense

`insert_expense(conn, user_id, …)` checks, in order:

1. `amount > 0` → *"Số tiền phải lớn hơn 0."*;
2. `amount <= MAX_AMOUNT` (999 999 999 999 VND, the entry form's own cap, `69bd878`)
   → *"Số tiền vượt quá giới hạn 999.999.999.999 ₫."* — also keeps every sum far
   from `i64` overflow (`amounts_past_the_app_limit_are_refused`);
3. `valid_date(spent_on)` → *"Ngày "{date}" không hợp lệ (định dạng YYYY-MM-DD)."*
   — rejects impossible days such as `2026-02-31` (see
   [date-and-money-formats](../data/date-and-money-formats.md));
4. the category exists **and belongs to this user** (`category_belongs`) → else
   *"Loại không tồn tại."* — another account's category id reads as missing.

The same checks serve income: the category's `kind` makes the record an income, see
[income-side](../data/income-side.md). The note is trimmed; a missing `note` in the JSON body becomes `""` in the handler.
A non-integer `amount` fails JSON deserialisation (422, turned into *"Dữ liệu gửi
lên thiếu hoặc sai trường."* by `json_errors`). Returns the new row id (201 `{ id }`).

## Deleting

`remove_expense` deletes `WHERE id = ? AND user_id = ?`; zero rows → *"Không tìm thấy
khoản chi cần xóa."*

`remove_category` first checks ownership (*"Không tìm thấy loại cần xóa."*),
then **counts referencing expenses** and refuses while any remain: *"Không thể xóa:
còn {n} khoản chi (or khoản thu) thuộc loại này. Hãy xóa hoặc đổi loại cho các khoản đó trước."*
The FK (`NO ACTION`, `foreign_keys = ON`) would refuse too, but with a raw driver
error. The Settings screen states the rule as a hint.

## Category names

`insert_category` and `rename_category` trim name and icon and reject an empty name
(*"Tên loại không được để trống."*). A new category gets
`sort_order = COALESCE(MAX(sort_order), -1) + 1` within the account. Renaming an id
that is not this account's → *"Không tìm thấy loại cần sửa."* Names are
unique per account **across both sides**, so the duplicate message names the side that
has it (*"Loại thu "…" đã tồn tại."*); two accounts may both have "Cà phê".

## Duplicate detection

`unique_or_sql_err(e, message)` matches `rusqlite::Error::SqliteFailure` with
`extended_code == SQLITE_CONSTRAINT_UNIQUE` (2067) → *"Loại chi tiêu "{name}" đã tồn
tại."* (also used for usernames: *"Tài khoản "{name}" đã tồn tại."*); anything else
→ `sql_err`. History: v0.1.0 searched the English driver message for `"UNIQUE"`;
the numeric code survives driver rewording.

## Tests

`store.rs`: `rejects_bad_amount_date_and_category` (including `MAX_AMOUNT + 1`),
`rejects_dates_that_do_not_exist`, `category_names_are_unique_and_not_blank`,
`renaming_onto_an_existing_name_reports_the_duplicate`,
`delete_category_blocked_while_expenses_remain`,
`one_user_cannot_see_or_touch_another_users_rows`,
`the_same_category_name_is_fine_across_users`; over HTTP `tests/api.rs`
`categories_and_settings_crud`, `another_users_rows_are_not_found`. See
[testing-conventions](../rule/testing-conventions.md).

## See also

- [sqlite-schema](../data/sqlite-schema.md)
- [core-store-api](../interface/core-store-api.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
