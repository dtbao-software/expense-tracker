---
title: Importing a v0.1.0 data.db
category: behavior
order: 12
purpose: How a single-user v0.1.0 desktop database is copied into one server account, what is matched, skipped and refused.
status: active
updated: 2026-12-17
source: crates/expense-core/src/legacy.rs, crates/expense-core/src/store.rs, crates/expense-server/src/cli.rs:71-80, crates/expense-server/src/cli.rs:167-177, docs/deploy/server.md
confidence: confirmed
verified_at: 2026-11-24
keywords: import-db, import_legacy, ImportReport, is_legacy, DEVICE_SETTINGS, reminder_last_fired, categories_matched, categories_added, SQLITE_OPEN_READ_ONLY, v0.1.0, data.db, income category name clash
---

# Importing a v0.1.0 data.db

> `expense-server import-db --user <name> <data.db>` copies every expense, category and account-level setting of a v0.1.0 desktop file into one existing, still-empty account, in one transaction, without touching the source file.

## Why it exists

v0.1.0 kept everything in `data.db` beside the installed `.exe` (by default under
`%LOCALAPPDATA%\Quản lý chi tiêu\`). Installing 0.2.0 does not touch that file and
the new desktop app no longer reads it; this import is the only way the old records
reach the server. The server's own `store::open` refuses such a file as its data
file, pointing here.

## Steps (`legacy::import_legacy(conn, path, user_id)`)

1. Open the source **read-only, without create** (`SQLITE_OPEN_READ_ONLY`), so a
   mistyped path fails instead of leaving an empty file. Failure → *"Không mở được
   tệp "{path}" để nhập. Chi tiết: …"*.
2. Refuse a file that is not a v0.1.0 database (`is_legacy` false) → *"… không phải
   tệp dữ liệu của bản desktop 0.1.0."*
3. Refuse an account that already has expenses → *"Tài khoản này đã có dữ liệu chi
   tiêu; chỉ nhập được vào tài khoản chưa có khoản chi nào."* — so running it twice
   can never double the records.
4. Read all categories (`sort_order, id`), expenses (by id, including
   `created_at`) and settings; close the source.
5. In one transaction on the server DB:
   - a still-empty default **income** category with the name of one in the file
     ("Lương") first becomes an expense category: a v0.1.0 file holds spending only,
     and matching it as it was would turn that spending into income;
   - **categories by name**: a name the account already has (the seeded defaults
     have the same names) maps to that category (`categories_matched`); any other
     name is inserted at the end of the account's order (`categories_added`);
   - **expenses**: inserted with the re-mapped category id and the original
     `created_at`; an expense whose category id is unknown aborts the import
     (*"Tệp nguồn có khoản chi trỏ tới loại chi tiêu không tồn tại (id …)."*);
   - **settings** through `put_setting`, **except** `DEVICE_SETTINGS =
     ["reminder_last_fired"]`, which described one installation, not the account
     (the marker now lives in each device's `client.json`);
   - commit.
6. Return `ImportReport { categories_added, categories_matched, expenses, settings }`;
   the CLI prints *"Đã nhập vào "{user}": {n} khoản chi, {a} loại chi tiêu mới ({m}
   loại trùng tên được gộp), {s} cài đặt."*

The importer copies amounts and dates as stored; it does not re-run `valid_date` or
the amount checks on old rows.

The "account already has expenses" check (step 3) runs **inside** the import
transaction (`69bd878`): with the server running (WAL), an expense written between
the check and the inserts makes the commit fail with `SQLITE_BUSY` instead of
mixing the two. So steps 3 and 5 are one atomic unit.

## Tests

`imports_every_row_onto_the_right_categories` (fixture: seeded categories in
v0.1.0 order but different ids, one custom category, five expenses over two months,
three settings — the device marker is not imported),
`refuses_an_account_that_already_has_expenses`,
`refuses_a_file_that_is_not_a_v010_database`, and in `store.rs`
`open_refuses_a_v010_desktop_file`. 🟡 Not run against the owner's real v0.1.0
`data.db`.

## See also

- [sqlite-schema](../data/sqlite-schema.md) — both schemas
- [server-cli](../interface/server-cli.md)
- [settings-store](../data/settings-store.md)
