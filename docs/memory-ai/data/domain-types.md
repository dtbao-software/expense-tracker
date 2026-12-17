---
title: Domain Types on the Wire
category: data
order: 2
purpose: The JSON payload shapes the REST API exchanges (Category, Expense, MonthData, User, DownloadEntry), and where camelCase comes from.
status: active
updated: 2026-12-17
source: crates/expense-core/src/model.rs, crates/expense-core/src/store.rs, crates/expense-server/src/downloads.rs:19-23, src-tauri/src/client.rs, src/lib/api.ts:5-35, src/App.tsx:17
confidence: confirmed
verified_at: 2026-11-24
keywords: User, isAdmin, DownloadEntry, Category, Expense, MonthData, sortOrder, categoryId, spentOn, dayTotals, monthTotal, camelCase, serde rename_all, BTreeMap, Kind, incomes, incomeDayTotals, incomeTotal, Categories
---

# Domain Types on the Wire

> Rust structs in `expense-core` `model.rs` serialised by serde with `rename_all = "camelCase"` (the same shapes the v0.1.0 Tauri commands returned), carried as REST JSON, and mirrored by hand as TypeScript types in `src/lib/api.ts`.

## The shapes

All derive `Serialize` + `Deserialize` with `#[serde(rename_all = "camelCase")]`,
so a `snake_case` Rust field arrives in JS as `camelCase` (tested by
`json_uses_the_frontend_field_names`).

**User** — `id`, `username`, `isAdmin` (`is_admin`). The API never returns the
password hash (the store keeps it in a separate `UserRecord`). The desktop
`client.rs` declares its own identical `User` for `client.json`.

**DownloadEntry** (`downloads.rs`, server only) — `{ name, size }`, size in bytes.

**Category**

| Rust field | Wire name | Type |
|---|---|---|
| `id` | `id` | i64 → number |
| `name` | `name` | String |
| `icon` | `icon` | String (emoji, may be empty) |
| `sort_order` | `sortOrder` | i64 → number |
| `kind` | `kind` | `Kind` → `"expense" \| "income"` — [income-side](income-side.md) |

**Expense**

| Rust field (SQL source) | Wire name | Type |
|---|---|---|
| `id` (`e.id`) | `id` | number |
| `amount` (`e.amount_vnd`) | `amount` | number — integer VND |
| `category_id` | `categoryId` | number |
| `category_name` (`c.name`) | `categoryName` | string — denormalised from the join |
| `category_icon` (`c.icon`) | `categoryIcon` | string — denormalised |
| `spent_on` | `spentOn` | string `YYYY-MM-DD` |
| `note` | `note` | string |
| `kind` (`c.kind`) | `kind` | the category's side — denormalised |

The field is `amount`, not `amount_vnd` — the `_vnd` suffix exists only as the SQL
column name. `categoryName` / `categoryIcon` ride on every row so the UI never looks
a category up while rendering a list.

**MonthData**

| Rust field | Wire name | Type |
|---|---|---|
| `expenses` | `expenses` | `Vec<Expense>` → `Expense[]` |
| `day_totals` | `dayTotals` | `BTreeMap<String, i64>` → `Record<"YYYY-MM-DD", number>` |
| `month_total` | `monthTotal` | i64 → number |
| `incomes`, `income_day_totals`, `income_total` | `incomes`, `incomeDayTotals`, `incomeTotal` | the same three for income; the first three rows are spending only |

`dayTotals` and `monthTotal` are accumulated in the store's `month_data` in the same pass that
builds `expenses` (rows ordered `spent_on DESC, id DESC`), so the calendar renders
per-day totals without re-summing. The `BTreeMap` serialises with keys sorted;
nothing in the UI depends on that order — consumers do a key lookup, count
`Object.keys`, or take an order-free maximum over `Object.entries` (the calendar's
colour scale).

Amounts are `i64` in Rust and become JS numbers; values beyond 2^53 would lose
precision in JS, far beyond any real expense: one expense is capped at
999 999 999 999 (`MAX_AMOUNT`, enforced by the form and the server).

## Frontend mirror

`src/lib/api.ts` declares `Category`, `Expense`, `MonthData`, `User` and
`DownloadEntry` as TypeScript types. They are written by hand — nothing generates
them from the Rust structs — so **a renamed Rust field is a silent break** until
something reads `undefined`. Same for route paths and body keys; see
[rest-api](../interface/rest-api.md).

`App.tsx` keeps an `EMPTY: MonthData` sentinel (empty lists and maps, zero
totals, for both sides) to render before the first fetch resolves.

## See also

- [sqlite-schema](sqlite-schema.md) — the rows behind these shapes
- [rest-api](../interface/rest-api.md) — which route returns which
- [date-and-money-formats](date-and-money-formats.md)
