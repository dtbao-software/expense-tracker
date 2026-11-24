---
title: Domain Types on the Wire
category: data
order: 2
purpose: The three payload shapes crossing the IPC boundary, and where camelCase comes from.
status: active
updated: 2026-11-24
source: src-tauri/src/db.rs:19-47, src-tauri/src/db.rs:200-243, src/lib/api.ts:5-27, src/App.tsx:12
confidence: confirmed
verified_at: 2026-11-24
keywords: Category, Expense, MonthData, sortOrder, categoryId, spentOn, dayTotals, monthTotal, camelCase, serde rename_all, BTreeMap
---

# Domain Types on the Wire

> Three Rust structs serialised by serde with `rename_all = "camelCase"`, mirrored by hand as TypeScript types in `src/lib/api.ts`.

## The shapes

All three derive `Serialize` with `#[serde(rename_all = "camelCase")]`, so a
`snake_case` Rust field arrives in JS as `camelCase`.

**Category**

| Rust field | Wire name | Type |
|---|---|---|
| `id` | `id` | i64 → number |
| `name` | `name` | String |
| `icon` | `icon` | String (emoji, may be empty) |
| `sort_order` | `sortOrder` | i64 → number |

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

The field is `amount`, not `amount_vnd` — the `_vnd` suffix exists only as the SQL
column name. `categoryName` / `categoryIcon` ride on every row so the UI never looks
a category up while rendering a list.

**MonthData**

| Rust field | Wire name | Type |
|---|---|---|
| `expenses` | `expenses` | `Vec<Expense>` → `Expense[]` |
| `day_totals` | `dayTotals` | `BTreeMap<String, i64>` → `Record<"YYYY-MM-DD", number>` |
| `month_total` | `monthTotal` | i64 → number |

`dayTotals` and `monthTotal` are accumulated in `month_data` in the same pass that
builds `expenses` (rows ordered `spent_on DESC, id DESC`), so the calendar renders
per-day totals without re-summing. The `BTreeMap` serialises with keys sorted;
nothing in the UI depends on that order — consumers do a key lookup, count
`Object.keys`, or take an order-free maximum over `Object.entries` (the calendar's
colour scale).

Amounts are `i64` in Rust and become JS numbers; values beyond 2^53 would lose
precision in the webview, far beyond any real expense (the entry form caps a
scaled amount at 999 999 999 999).

## Frontend mirror

`src/lib/api.ts` declares the same three as TypeScript types. They are written by
hand — nothing generates them from the Rust structs — so **a renamed Rust field is
a silent break** until something reads `undefined`. Same for command names and
argument keys; see [ipc-contract](../interface/ipc-contract.md).

`App.tsx` keeps an `EMPTY: MonthData` sentinel (`{expenses: [], dayTotals: {},
monthTotal: 0}`) to render before the first fetch resolves.

## See also

- [sqlite-schema](sqlite-schema.md) — the rows behind these shapes
- [ipc-contract](../interface/ipc-contract.md) — which command returns which
- [date-and-money-formats](date-and-money-formats.md)
