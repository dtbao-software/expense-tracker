---
title: SQLite Schema (Server, Multi-User)
category: data
order: 1
purpose: Every table, constraint, index and seed row of the server database, how a v0.1.0 file is recognised, and the schema version.
status: active
updated: 2026-12-17
source: crates/expense-core/src/store.rs, crates/expense-core/src/audit.rs, crates/expense-core/src/model.rs:75-85, crates/expense-core/src/legacy.rs:167-187, crates/expense-server/src/cli.rs:91-100
confidence: confirmed
verified_at: 2026-11-24
keywords: audit_log, access_tokens, idx_access_tokens_user, users, sessions, categories, expenses, settings, user_id, token_hash, expires_at, amount_vnd, spent_on, idx_expenses_user_day, idx_sessions_user, init_schema, SCHEMA_VERSION, user_version, is_legacy, server.db, SEED_CATEGORIES, COLLATE NOCASE, ON DELETE CASCADE, kind, SEED_INCOME_CATEGORIES, add_income_side, back_up
---

# SQLite Schema (Server, Multi-User)

> Five tables in `server.db` — `users`, `sessions`, and per-user `categories`, `expenses`, `settings` — created idempotently on every open, plus the append-only `audit_log` (version 2) and `access_tokens` (version 3), with `categories.kind` (version 4), stamped `PRAGMA user_version = 4`, with WAL journaling.

## Where the file lives

`<data dir>/server.db`, the data dir being `--data` or `data/` beside the server
binary (see [server-deployment](../architecture/server-deployment.md)). The desktop
app has no database since 0.2.0.

`store::open(path)`:

1. opens (creating) the file; failure → *"Không mở được tệp dữ liệu tại "{path}".
   Kiểm tra quyền ghi của thư mục. Chi tiết: …"*;
2. **refuses a v0.1.0 desktop `data.db`** (`is_legacy`) with a message pointing at
   `import-db` — silently adding the new tables beside the old ownerless ones would
   strand the old rows;
3. **refuses a file stamped newer than `SCHEMA_VERSION`** (*"… được tạo bởi một phiên bản
   mới hơn của máy chủ …"*) — a newer server may have changed tables this one
   would misread;
4. sets `journal_mode = WAL` (readers proceed during a write);
5. copies an older file to `server-v<old>-<stamp>.bak.db` beside it, and stops if
   that fails — see [income-side](income-side.md);
6. runs `init_schema`, all or nothing in one transaction.

`is_legacy(conn)` is true when a `categories` table exists **without** a `user_id`
column. An empty file or a server file is not legacy.

## Tables

`init_schema` runs `PRAGMA foreign_keys = ON` then `CREATE … IF NOT EXISTS` for:

**users** — `id` INTEGER PK AUTOINCREMENT; `username` TEXT NOT NULL UNIQUE
**COLLATE NOCASE** (so `Bao` and `bao` collide); `password_hash` TEXT NOT NULL
(argon2id PHC string); `is_admin` INTEGER NOT NULL DEFAULT 0; `created_at` TEXT
DEFAULT `datetime('now','localtime')`.

**sessions** — `token_hash` TEXT PK (hex SHA-256 of the bearer secret; the secret
itself is never stored); `user_id` → `users(id)` ON DELETE CASCADE; `expires_at`
INTEGER NOT NULL (Unix seconds); `created_at`. Index `idx_sessions_user(user_id)`.

**categories** — `id` PK AUTOINCREMENT; `user_id` → `users(id)` ON DELETE CASCADE;
`name` TEXT NOT NULL; `icon` TEXT NOT NULL DEFAULT `''`; `sort_order` INTEGER NOT
NULL DEFAULT 0; `kind` TEXT NOT NULL DEFAULT `'expense'` CHECK (`expense` or
`income`), the side of every record in it; **UNIQUE (`user_id`, `name`)** — the same name is fine across users.

**expenses** — `id` PK AUTOINCREMENT; `user_id` → `users(id)` ON DELETE CASCADE;
`amount_vnd` INTEGER NOT NULL CHECK (> 0); `category_id` → `categories(id)` (no ON
DELETE → NO ACTION); `spent_on` TEXT NOT NULL (`YYYY-MM-DD`); `note` TEXT NOT NULL
DEFAULT `''`; `created_at`. Index `idx_expenses_user_day(user_id, spent_on)` —
every read filters by owner and date.

**settings** — `user_id` → `users(id)` ON DELETE CASCADE; `key` TEXT; `value` TEXT
NOT NULL; PRIMARY KEY (`user_id`, `key`). Keys in use: [settings-store](settings-store.md).

Then `PRAGMA user_version = SCHEMA_VERSION` (4). A v0.1.0 file has 0.

**audit_log** (version 2) — no foreign keys, append-only through two
`RAISE(ABORT)` triggers; see [audit-log](audit-log.md).

**access_tokens** (version 3) — `id` PK; `user_id` → `users(id)` ON DELETE
CASCADE; `token_hash` TEXT NOT NULL UNIQUE (SHA-256 of the `qlct_…` secret);
`label` TEXT NOT NULL; `created_at`; `last_used_at` TEXT NULL. Index
`idx_access_tokens_user(user_id)`. Deleted with the sessions by
`set_password_hash`. See [mcp-server](../behavior/mcp-server.md).

## What the schema does and does not enforce

- **Ownership is enforced in queries, not by the schema.** Nothing stops an
  `expenses` row from pointing at another user's category at the SQL level;
  `insert_expense` checks `category_belongs(user_id, category_id)` first. Every
  read and write carries `WHERE … user_id = ?`. See
  [core-store-api](../interface/core-store-api.md).
- Deleting a user would cascade to sessions, categories, expenses and settings;
  🟡 no code path deletes a user today.
- Deleting a category still referenced by expenses is refused by the FK (NO ACTION)
  but `remove_category` counts first and answers with a Vietnamese sentence. See
  [expense-and-category-rules](../behavior/expense-and-category-rules.md).
- `spent_on` shape and calendar validity are checked in Rust on insert only. See
  [date-and-money-formats](date-and-money-formats.md).

## Seed data

Per **account**, not per database: `create_user` inserts the user and the eight
`SEED_CATEGORIES` (`model.rs`) in one transaction, `sort_order` = index:
Ăn uống 🍜 · Đi lại 🛵 · Nhà ở 🏠 · Hóa đơn 🧾 · Sức khỏe 💊 · Mua sắm 🛍️ ·
Giải trí 🎬 · Khác 📦, then the four `SEED_INCOME_CATEGORIES`: Lương 💰 · Thưởng 🎁 ·
Làm thêm 💼 · Thu khác 💵. No settings are seeded; the reminder defaults are applied when
reading (see [settings-store](settings-store.md)).

## Migrations

| Version | Change | Upgrade |
|---|---|---|
| 1 (0.2.0) | the five tables | — |
| 2 | `audit_log` + triggers | additive: `init_schema` creates them on open, then stamps 2 |
| 3 | `access_tokens` | additive, same way; stamps 3. A 0.5.0 server refuses a v3 file |
| 4 | `categories.kind`, income categories for every account | `ALTER TABLE … ADD COLUMN` with a default, after a backup copy; stamps 4. A 0.6.0 server refuses a v4 file |

`open` reads `user_version` and refuses a **newer** file; an older one is upgraded
by `init_schema`. 🟡 A 0.2.0 server (which never reads the version) will still
open a version-2 file; it ignores `audit_log`, so changes it makes go unlogged.
The first non-additive change needs a real step-by-step upgrade. The v0.1.0 →
0.2.0 move is not a migration of the file in place: it is a one-time import into
an account. Tested by `a_version_1_file_gains_the_log_and_is_stamped_current`,
`a_version_2_file_gains_access_tokens_and_keeps_its_rows`,
`open_refuses_a_file_from_a_newer_server`.

## History — the v0.1.0 desktop schema

Until 0.2.0 the desktop app kept `data.db` next to its `.exe` with three ownerless
tables: `categories` (`name` UNIQUE), `expenses` (index `idx_expenses_spent_on`)
and a global `settings(key PK, value)`; seeded once per database. The exact DDL is
preserved as `V010_SCHEMA` in `legacy.rs` tests. Reading such a file is now only
the importer's job — [legacy-import](../behavior/legacy-import.md).

## See also

- [domain-types](domain-types.md)
- [core-store-api](../interface/core-store-api.md)
- [auth-and-sessions](../behavior/auth-and-sessions.md)
