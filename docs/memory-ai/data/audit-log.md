---
title: Audit Log (Nhật ký thay đổi)
category: data
order: 6
purpose: The append-only change log on the server - its table, what writes it, what it records, how atomicity and append-only are enforced, and who can read it.
status: active
updated: 2026-12-17
source: crates/expense-core/src/audit.rs, crates/expense-core/src/store.rs, crates/expense-core/src/model.rs, crates/expense-server/src/api.rs, crates/expense-server/src/cli.rs, crates/expense-server/tests/api.rs, src/components/AuditLog.tsx, src/lib/format.ts
confidence: confirmed
verified_at: 2026-11-24
keywords: audit_log, audit_log_no_update, audit_log_no_delete, AuditEntry, Actor, VIA_API, VIA_CLI, VIA_MCP, Actor::mcp, token.create, token.revoke, UNAUDITED_SETTINGS, last_category_id, PAGE_SIZE, store::atomic, SAVEPOINT atomic_unit, audit::record, audit::list, expense.add, expense.delete, category.add, category.update, category.delete, setting.set, password.change, user.create, user.password_reset, import.legacy, AuditLogSection, auditTime, auditWho, update_category, khoản thu, last_income_category_id
---

# Audit Log (Nhật ký thay đổi)

> Every change to an account's data, through the API or the server CLI, writes one row in `audit_log` in the same atomic unit as the change; the table refuses `UPDATE` and `DELETE`, and only administrators can read it.

Asked for by the owner on 2026-11-24 ("log lưu lại chỉnh sửa kể cả quyền admin");
admin-only visibility chosen the same day.

## Table (schema version 2)

`audit_log(id INTEGER PK AUTOINCREMENT, at TEXT DEFAULT datetime('now','localtime'),
actor_id INTEGER NULL, actor_name TEXT NOT NULL, owner_id INTEGER NULL, owner_name
TEXT NULL, action TEXT NOT NULL, summary TEXT NOT NULL, via TEXT NOT NULL)`.

- **No foreign keys.** Names are copied in (`owner_name` via a sub-select on
  `users` at insert time), so rows outlive renames and a deleted account
  (tested `the_log_outlives_the_account_it_names`).
- **Append-only:** triggers `audit_log_no_update` / `audit_log_no_delete` `RAISE(ABORT,
  'Nhật ký thay đổi chỉ được ghi thêm, …')`. No route or command touches the table
  except through `audit::record` / `audit::list`. Someone with shell access to the
  file can still drop the triggers — the guarantee is "not through the app or CLI".
- No retention/pruning by design; ~150 bytes per row.

Schema bookkeeping is in [sqlite-schema](sqlite-schema.md).

## What writes it

`audit.rs` exposes one operation per change; each runs `store::atomic(change +
record)`, so a refused change leaves no row and a committed one cannot lose it.
Handlers and CLI commands forward to these, never to the raw store writers.

| Operation | `action` | Summary (Vietnamese) |
|---|---|---|
| `add_expense` | `expense.add` | `Thêm khoản chi 23.000 ₫ · 🍜 Ăn uống · 24/11/2026[ · note]` |
| `remove_expense` | `expense.delete` | `Xóa khoản chi …` (pre-image read first) |
| `add_category` | `category.add` | `Thêm loại ☕ Cà phê` (trimmed, read back) |
| `update_category` | `category.update` | `Sửa loại ☕ Cà phê → ☕ Cafe sáng`; a move to the other side has its own row: `Chuyển loại 🤑 Lương từ Chi sang Thu (12 khoản)` |
| `remove_category` | `category.delete` | `Xóa loại ☕ Cafe sáng` |
| `put_setting` | `setting.set` | `Đặt reminder_time = 21:30`; **skipped** for `UNAUDITED_SETTINGS` (`last_category_id`, `last_income_category_id`, changed on every save) |
| `change_password` | `password.change` | `Đổi mật khẩu` (the API re-adds the caller's session in the same unit) |
| `reset_password` | `user.password_reset` | `Đặt lại mật khẩu cho an` |
| `create_user` | `user.create` | `Tạo tài khoản an[ (quản trị)]` |
| `import_legacy` | `import.legacy` | counts of expenses / categories / settings brought over |

| `create_access_token` | `token.create` | `Tạo token MCP "Claude"` |
| `revoke_access_token` | `token.revoke` | `Thu hồi token MCP "Claude"` |

A record in an income category reads "khoản thu" instead of "khoản chi", and a new
income category `Thêm loại thu …`; the `action` values are the same for both sides.

`Actor::user(&User)` (via `api`), `Actor::mcp(&User)` (the token's owner acting
through [MCP](../behavior/mcp-server.md), via `mcp`, shown as "trợ lý AI (MCP)")
or `Actor::cli()` (`CLI (máy chủ)`, via `cli`).
Not logged: sign-ins, sessions, expired-session cleanup.

## `store::atomic`

A `SAVEPOINT atomic_unit` helper: outermost acts as a transaction, inner ones roll
back only their part; a drop guard rolls back on error, on a failed `RELEASE`
(e.g. `SQLITE_BUSY`) and on panic, so the shared connection never stays inside a
transaction. `create_user`, `set_password_hash` and `legacy::import_legacy` use it
so they nest inside logged operations (they used `unchecked_transaction` before,
which cannot nest).

## Reading it

`GET /api/admin/audit` (newest 100, `PAGE_SIZE`) and `GET
/api/admin/audit/before/{id}` (strictly older) — admin only, see
[rest-api](../interface/rest-api.md). The web/desktop view is the admin-only
"Nhật ký thay đổi" card in Settings (`AuditLogSection`): summary, then
`auditTime` (`24/11/2026 20:31`) · `auditWho` (`admin → binh` when someone else's
data) · `dòng lệnh` for CLI rows; "Xem thêm" loads the next page and disappears when
a page comes back short.

## See also

- [sqlite-schema](sqlite-schema.md)
- [core-store-api](../interface/core-store-api.md)
- [settings-screen](../behavior/settings-screen.md)
