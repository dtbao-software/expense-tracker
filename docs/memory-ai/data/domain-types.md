---
title: Domain Types on the Wire
category: data
order: 2
purpose: The three payload shapes crossing the IPC boundary, in Rust and in TypeScript.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs:19-47, src/lib/api.ts:3-25, src/App.tsx:13
confidence: confirmed
keywords: Category, Expense, MonthData, sortOrder, categoryId, spentOn, dayTotals, monthTotal, camelCase
---

# Domain Types on the Wire

> Three `Serialize` structs with `#[serde(rename_all = "camelCase")]`, mirrored by hand as TypeScript interfaces — the rename is the whole contract.

## The shapes

All three derive `Debug, Serialize, PartialEq` and carry
`#[serde(rename_all = "camelCase")]`.

**Category**

| Rust field | Wire name | Type |
|---|---|---|
| `id` | `id` | i64 / number |
| `name` | `name` | String |
| `icon` | `icon` | String (emoji, may be empty) |
| `sort_order` | `sortOrder` | i64 |

**Expense**

| Rust field | Wire name | Type |
|---|---|---|
| `id` | `id` | i64 |
| `amount` | `amount` | i64 — integer VND |
| `category_id` | `categoryId` | i64 |
| `category_name` | `categoryName` | String — denormalised from the join |
| `category_icon` | `categoryIcon` | String — denormalised |
| `spent_on` | `spentOn` | String `YYYY-MM-DD` |
| `note` | `note` | String |

Note the field is `amount`, not `amount_vnd` — the `_vnd` suffix exists only as the
SQL column name. `categoryName` / `categoryIcon` are carried on every row so the UI
never has to look a category up while rendering a list.

**MonthData**

| Rust field | Wire name | Type |
|---|---|---|
| `expenses` | `expenses` | Vec\<Expense\> |
| `day_totals` | `dayTotals` | BTreeMap\<"YYYY-MM-DD", i64\> |
| `month_total` | `monthTotal` | i64 |

`dayTotals` and `monthTotal` are accumulated server-side in the same pass that
builds `expenses`, so the calendar renders per-day totals without re-summing.

## Frontend mirror

`src/lib/api.ts` declares the same three as TypeScript interfaces. They are written
by hand — nothing generates them from the Rust types, so **a renamed Rust field is
a silent break** until something reads `undefined`. A rebuild should either
generate them or add a test that round-trips one of each.

`App.tsx` keeps an `EMPTY: MonthData` sentinel (`{expenses: [], dayTotals: {},
monthTotal: 0}`) to render before the first fetch resolves.

## See also

- [sqlite-schema](sqlite-schema.md) — the rows behind these shapes
- [tauri-commands](../interface/tauri-commands.md) — which command returns which
- [date-and-money-formats](date-and-money-formats.md)
