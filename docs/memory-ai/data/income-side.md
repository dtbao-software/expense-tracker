---
title: Income Side (Thu and Chi)
category: data
order: 8
purpose: How income and spending are told apart, why old data is unaffected, and which surfaces stay spending-only.
status: active
updated: 2026-12-17
source: crates/expense-core/src/model.rs, crates/expense-core/src/store.rs, crates/expense-core/src/audit.rs, crates/expense-core/src/legacy.rs, crates/expense-server/src/api.rs, crates/expense-server/src/mcp.rs, crates/expense-server/tests/api.rs, crates/expense-server/tests/mcp.rs, src/components/SideSwitch.tsx, src/components/Settings.tsx, src/lib/api.ts, docs/deploy/server.md
confidence: confirmed
verified_at: 2026-12-17
keywords: income, expense, Thu, Chi, Kind, kind, SEED_INCOME_CATEGORIES, add_income_side, back_up, bak.db, SideSwitch, sideForKey, set_category_kind, incomes, incomeTotal, incomeDayTotals, last_income_category_id, Chuyển sang Thu, schema version 4
---

# Income Side (Thu and Chi)

> A **category** is on one side, `expense` or `income`; a record is on the side of its category. Nothing on the `expenses` table says which side a row is on, so the two can never disagree.

Asked for by the owner on 2026-12-17 (record income, classify Thu / Chi, do not
affect old data). Delivered in `d7fd28a`..`b248944`.

## Rules

- `categories.kind TEXT NOT NULL DEFAULT 'expense'` (schema version 4). The
  `expenses` table keeps its name and holds both sides; amounts stay positive.
- **Everything that existed before means spending only**: the old REST fields and
  routes, the MCP lists and totals, `day_total` (the reminder's question),
  `frequent_amounts`, and `reconcile_statement`. Income travels in new fields
  and routes, so an older desktop app shows the same figures as before.
- A store read that sums or lists takes a `Kind`; a new one must too, or a salary
  lands in a spending total.
- Moving a category (`PUT /api/categories/{id}` with `kind`, Settings "Chuyển sang
  Thu" / "Chuyển sang Chi") moves all its records at once without touching one row
  of `expenses`; moving it back restores the same totals.

## Upgrade of an existing database

`store::open` on an older file first writes `server-v<old>-<YYYYMMDD-HHMMSS>.bak.db`
beside it (`back_up`, `VACUUM INTO`) and refuses to upgrade when that fails. Then, in
one immediate transaction, the column is added (every old category becomes
`expense`) and each account gets Lương 💰, Thưởng 🎁, Làm thêm 💼, Thu khác 💵. A name
the account already uses is skipped, so an existing "Lương" stays an expense
category until the owner moves it. The seeding runs only when the column was just
added: a deleted income category does not come back.

A 0.6.0 server refuses a version-4 file. Rolling back means putting the `.bak.db`
in place, which loses what was logged since (`docs/deploy/server.md`).

## Where each side shows

| Surface | Doc |
|---|---|
| Entry form: `Chi / Thu` switch, `+` / `-` | [expense-entry-form](../behavior/expense-entry-form.md) |
| Calendar chip, "Tổng thu", "Còn lại" | [calendar-month-view](../behavior/calendar-month-view.md) |
| Stats switch | [stats-view](../behavior/stats-view.md) |
| Settings: categories per side, moving one | [settings-screen](../behavior/settings-screen.md) |
| MCP `list_incomes` | [mcp-server](../behavior/mcp-server.md) |

Not in scope (stated in the accepted plan): a running balance across months,
budgets, account balances, matching bank credits with income.

## Verified (2026-12-17)

A database made by the real 0.6.0 server (2 accounts, 240 records) was opened by the
final build: `users`, `expenses`, `settings`, `audit_log`, the old categories and
every old REST reply were identical apart from added fields. Restoring the `.bak.db`
under the 0.6.0 server gave the same replies again. Walked in a browser and in an
isolated `tauri dev` window (`--config` with another `identifier`): `50k` Enter saves
an expense, `+15tr` Enter an income, and deleting both gives back the old month.
🟡 Not run on a copy of the owner's live database.

## See also

- [sqlite-schema](sqlite-schema.md), [rest-api](../interface/rest-api.md)
- [core-store-api](../interface/core-store-api.md)
