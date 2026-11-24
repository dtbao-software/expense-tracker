---
title: Domain Types on the Wire
category: data
order: 2
purpose: The three payload shapes crossing the IPC boundary, and where camelCase comes from.
status: active
updated: 2026-11-24
source: electron/db.js:18-23, electron/db.js:172-242, electron/db.js:246-266, src/lib/api.ts:1-23, src/vite-env.d.ts, src/App.tsx:12
confidence: confirmed
verified_at: 2026-11-24
keywords: Category, Expense, MonthData, sortOrder, categoryId, spentOn, dayTotals, monthTotal, camelCase, SQL alias
---

# Domain Types on the Wire

> Three plain objects, mirrored by hand as TypeScript types. The camelCase rename happens in the SQL `AS` aliases, and Electron's structured clone carries them unchanged.

## The shapes

**Category**

| SQL column | Wire name | Type |
|---|---|---|
| `id` | `id` | number |
| `name` | `name` | string |
| `icon` | `icon` | string (emoji, may be empty) |
| `sort_order` | `sortOrder` | number |

**Expense**

| SQL column | Wire name | Type |
|---|---|---|
| `e.id` | `id` | number |
| `e.amount_vnd` | `amount` | number — integer VND |
| `e.category_id` | `categoryId` | number |
| `c.name` | `categoryName` | string — denormalised from the join |
| `c.icon` | `categoryIcon` | string — denormalised |
| `e.spent_on` | `spentOn` | string `YYYY-MM-DD` |
| `e.note` | `note` | string |

Note the field is `amount`, not `amount_vnd` — the `_vnd` suffix exists only as the
SQL column name. `categoryName` / `categoryIcon` are carried on every row so the UI
never has to look a category up while rendering a list.

**MonthData**

| Field | Type |
|---|---|
| `expenses` | `Expense[]` |
| `dayTotals` | `Record<"YYYY-MM-DD", number>` |
| `monthTotal` | number |

`dayTotals` and `monthTotal` are accumulated in the same pass that builds
`expenses`, so the calendar renders per-day totals without re-summing.

⚠️ Ordering note: `dayTotals` was a Rust `BTreeMap` (sorted by key) and is now a
plain object built in query order. Nothing depends on the order — consumers do a
key lookup, count `Object.keys`, or take an order-free maximum over
`Object.entries` (the calendar's colour scale) — but a rebuild that starts
iterating it for display must sort explicitly.

## Where the rename happens

Serde's `rename_all = "camelCase"` is gone. Its job is now done in two places in
`electron/db.js`:

1. the SQL `SELECT … AS categoryId` aliases, and
2. an explicit `.map()` over each row.

The map is not redundant. `node:sqlite` returns rows as **null-prototype** objects,
and the map rebuilds each one as a plain object. INTEGER columns already come back
as `number` (the code never turns on `setReadBigInts`); a value beyond 2^53 makes
the read throw rather than return a `bigint`. The `Number()` around every numeric
field is therefore defensive, not a conversion the current driver settings need.

## Frontend mirror

`src/lib/api.ts` declares the same three as TypeScript types, plus `ExpenseApi` —
the full signature of the preload bridge, re-declared on `Window` in
`src/vite-env.d.ts`. They are written by hand; nothing generates them from
`electron/db.js`, so **a renamed field or a renamed IPC channel is a silent break**
until something reads `undefined`. See
[build-and-dev-environment](../architecture/build-and-dev-environment.md) on
`electron/` being outside the type-check.

`App.tsx` keeps an `EMPTY: MonthData` sentinel (`{expenses: [], dayTotals: {},
monthTotal: 0}`) to render before the first fetch resolves.

## See also

- [sqlite-schema](sqlite-schema.md) — the rows behind these shapes
- [ipc-contract](../interface/ipc-contract.md) — which channel returns which
- [date-and-money-formats](date-and-money-formats.md)
