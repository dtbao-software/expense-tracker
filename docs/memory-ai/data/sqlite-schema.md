---
title: SQLite Schema
category: data
order: 1
purpose: Every table, constraint, index and seed row the database is created with.
status: active
updated: 2026-11-24
source: src-tauri/src/db.rs:49-126, src-tauri/src/lib.rs:35-41
confidence: confirmed
verified_at: 2026-11-24
keywords: categories, expenses, settings, amount_vnd, spent_on, idx_expenses_spent_on, init_schema, db_path, data.db, rusqlite, SEED_CATEGORIES
---

# SQLite Schema

> Three tables — `categories`, `expenses`, `settings` — created idempotently on every open, with no migration system and no schema-version row.

## Where the file lives

`db::db_path()` resolves to `<folder containing the running executable>/data.db` —
a sibling of the `.exe`, **not** an OS app-data directory. The rationale: backing
up the app means copying its install folder. The cost is that installing into a
read-only location breaks writes; `db::open` turns that into a Vietnamese message
naming the folder and suggesting a reinstall elsewhere. `lib.rs` `run()` opens the
database before the Tauri builder exists and `expect`s on failure, so a database
that cannot open stops the app at launch.

Under `tauri dev` the same rule yields `src-tauri/target/debug/data.db`; see
[build-and-dev-environment](../architecture/build-and-dev-environment.md).

The driver is `rusqlite` 0.40 with the `bundled` feature (SQLite compiled in). The
file format is plain SQLite and was not changed by the Tauri → Electron → Tauri
round trip: a `data.db` from any of them opens as-is.

## Tables

`PRAGMA foreign_keys = ON` is set in `init_schema`, on every open.

**categories**

| Column | Type | Constraints |
|---|---|---|
| `id` | INTEGER | PRIMARY KEY AUTOINCREMENT |
| `name` | TEXT | NOT NULL, UNIQUE |
| `icon` | TEXT | NOT NULL DEFAULT `''` |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 |

**expenses**

| Column | Type | Constraints |
|---|---|---|
| `id` | INTEGER | PRIMARY KEY AUTOINCREMENT |
| `amount_vnd` | INTEGER | NOT NULL, CHECK(`amount_vnd` > 0) |
| `category_id` | INTEGER | NOT NULL, REFERENCES `categories(id)` — no ON DELETE clause, i.e. NO ACTION |
| `spent_on` | TEXT | NOT NULL, `YYYY-MM-DD` |
| `note` | TEXT | NOT NULL DEFAULT `''` |
| `created_at` | TEXT | NOT NULL DEFAULT `datetime('now','localtime')` |

Index `idx_expenses_spent_on` on `expenses(spent_on)` — every read path filters or
groups by date.

**settings**

| Column | Type | Constraints |
|---|---|---|
| `key` | TEXT | PRIMARY KEY |
| `value` | TEXT | NOT NULL |

A free-form key/value store; the keys actually in use are listed in
[settings-store](settings-store.md).

## What the schema does and does not enforce

- Deleting a category that still has expenses would be refused by the foreign key
  (enforced, NO ACTION) — but only with a raw driver error. `remove_category`
  counts the expenses first and refuses with a Vietnamese message carrying the
  count, so the FK never fires in practice. See
  [expense-and-category-rules](../behavior/expense-and-category-rules.md).
- `spent_on` is plain TEXT; the `YYYY-MM-DD` shape and a real calendar day are
  enforced only on insert, in Rust. See [date-and-money-formats](date-and-money-formats.md).

## Seed data

On a fresh database (checked with `COUNT(*)` on `categories`, so it is idempotent
across repeated `init_schema` calls) the eight `SEED_CATEGORIES` are inserted, each
with an emoji icon and `sort_order` equal to its index:

Ăn uống 🍜 · Đi lại 🛵 · Nhà ở 🏠 · Hóa đơn 🧾 · Sức khỏe 💊 · Mua sắm 🛍️ ·
Giải trí 🎬 · Khác 📦

## Migrations

🔴 **gap** — there is none. `init_schema` is `CREATE TABLE IF NOT EXISTS` plus the
seed check, run on every `open()`. There is no `schema_version` table and no
upgrade path, so adding a column to an existing user's database is currently
unsolved. A rebuild that plans to evolve the schema must add this.

## See also

- [domain-types](domain-types.md) — the shapes these rows become
- [db-module-api](../interface/db-module-api.md)
