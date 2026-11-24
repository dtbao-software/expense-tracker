---
title: SQLite Schema
category: data
order: 1
purpose: Every table, constraint, index and seed row the database is created with.
status: active
updated: 2026-08-16
source: electron/db.js:66-98, electron/main.js:65-71
confidence: confirmed
verified_at: 2026-11-24
keywords: categories, expenses, settings, amount_vnd, spent_on, idx_expenses_spent_on, initSchema, data.db, dev-data.db, node:sqlite
---

# SQLite Schema

> Three tables — `categories`, `expenses`, `settings` — created idempotently on every open, with no migration system and no schema-version row.

## Where the file lives

`dbPath()` in `electron/main.js` resolves to
`<folder containing the running executable>/data.db` — a sibling of the `.exe`,
**not** an OS app-data directory. The rationale: backing up the app means copying
its install folder. The cost is that installing into a read-only location breaks
writes; that path fails with a Vietnamese error dialog naming the offending path
and suggesting a reinstall, rather than crashing.

An unpackaged run (`app.isPackaged === false`) uses `<repo root>/dev-data.db`
instead — a different name so a dev run can never touch installed data.

The driver is Node's built-in `node:sqlite` (`DatabaseSync`), so every call is
synchronous and there is no native module in the tree. The **file format is
unchanged** from the `rusqlite` era: an existing `data.db` opens as-is.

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

- Deleting a category that still has expenses is blocked **in `db.js`**, not by the
  FK — there is no `ON DELETE` clause. See
  [expense-and-category-rules](../behavior/expense-and-category-rules.md).
- `spent_on` is a plain TEXT column; the `YYYY-MM-DD` shape is enforced only on
  insert. See [date-and-money-formats](date-and-money-formats.md).

## Seed data

On a fresh database (checked with `COUNT(*)` on `categories`, so it is idempotent
across repeated `initSchema` calls) eight Vietnamese categories are inserted, each
with an emoji icon and `sort_order` equal to its index:

Ăn uống 🍜 · Đi lại 🛵 · Nhà ở 🏠 · Hóa đơn 🧾 · Sức khỏe 💊 · Mua sắm 🛍️ ·
Giải trí 🎬 · Khác 📦

## Migrations

🔴 **gap** — there is none. `initSchema` is `CREATE TABLE IF NOT EXISTS` plus the
seed check, run on every `open()`. There is no `schema_version` table and no
upgrade path, so adding a column to an existing user's database is currently
unsolved. A rebuild that plans to evolve the schema must add this. The platform
conversion did not change this either way.

## See also

- [domain-types](domain-types.md) — the shapes these rows become
- [db-module-api](../interface/db-module-api.md)
