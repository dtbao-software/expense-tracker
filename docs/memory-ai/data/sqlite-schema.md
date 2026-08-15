---
title: SQLite Schema
category: data
order: 1
purpose: Every table, constraint, index and seed row the database is created with.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs:50-124
confidence: confirmed
keywords: categories, expenses, settings, amount_vnd, spent_on, idx_expenses_spent_on, init_schema, data.db
---

# SQLite Schema

> Three tables — `categories`, `expenses`, `settings` — created idempotently on every open, with no migration system and no schema-version row.

## Where the file lives

`db_path()` resolves to `<folder containing the running executable>/data.db` — a
sibling of the `.exe`, **not** an OS app-data directory. Under `tauri dev` that is
`src-tauri/target/debug/data.db`. The module comment gives the rationale: backing
up the app means copying its install folder. The cost is that installing into a
read-only location breaks writes; that path fails with a Vietnamese error naming
the offending path and suggesting a reinstall, rather than crashing.

## Tables

`PRAGMA foreign_keys = ON` is set on open.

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
| `category_id` | INTEGER | NOT NULL, REFERENCES `categories(id)` — **no ON DELETE clause** |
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

## Invariants the schema does *not* enforce

- Deleting a category that still has expenses is blocked **in Rust**, not by the
  FK — there is no `ON DELETE` clause. See
  [expense-and-category-rules](../behavior/expense-and-category-rules.md).
- `spent_on` is a plain TEXT column; the `YYYY-MM-DD` shape is enforced only on
  insert, and only loosely. See
  [date-and-money-formats](date-and-money-formats.md).

## Seed data

On a fresh database (checked with `COUNT(*)` on `categories`, so it is idempotent
across repeated `init_schema` calls) eight Vietnamese categories are inserted, each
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
- [rust-db-module-api](../interface/rust-db-module-api.md)
