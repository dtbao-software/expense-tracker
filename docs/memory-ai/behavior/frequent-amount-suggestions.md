---
title: Frequent-Amount Suggestions
category: behavior
order: 15
purpose: How amounts a user keeps logging become one-click chips under the amount field - the threshold, the query, the API and the form behaviour.
status: active
updated: 2026-11-24
source: crates/expense-core/src/store.rs, crates/expense-core/src/model.rs, crates/expense-server/src/api.rs, crates/expense-server/tests/api.rs, src/lib/quick-entry.ts, src/lib/quick-entry.test.js, src/lib/api.ts, src/components/ExpenseForm.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: frequent_amounts, frequent_amounts_now, FREQUENT_MIN_COUNT, FREQUENT_WINDOW_DAYS, FREQUENT_LIMIT, FrequentAmount, /api/suggestions, frequentAmounts, usableSuggestions, SUGGESTION_LIMIT, QUICK_AMOUNTS, applySuggestion, loadFrequent, compactVnd
---

# Frequent-Amount Suggestions

> An (amount, category) pair saved at least 3 times with a day in the last 60 days becomes a chip such as `23k ☕` under the amount field; a click fills that amount and category, Enter saves.

Asked for by the owner on 2026-11-24 (example: 23.000 ₫). The threshold was left to
the implementer: 3 times in 60 days (2 is often coincidence; a weekly habit reaches
3 within a month). The owner set the cap at **10** and chose "replace the `+20k`
chips" over a second row.

## Server

`store::frequent_amounts(conn, user_id, today)`: rows of that user with
`spent_on BETWEEN date(today, '-59 days') AND today` (60 days, today included;
future-dated expenses excluded), `GROUP BY amount_vnd, category_id HAVING COUNT(*)
>= 3`, ordered by count desc then `MAX(id)` desc (most recently saved), `LIMIT 10`.
The same amount in two categories is two suggestions. `frequent_amounts_now` takes
today from SQLite `date('now','localtime')` (server local day).
Constants `FREQUENT_MIN_COUNT = 3`, `FREQUENT_WINDOW_DAYS = 60`, `FREQUENT_LIMIT = 10`
in `store.rs` are the one place to tune.

`GET /api/suggestions` (any session) → `[{ amount, categoryId, count }]`, per account.

## Form

`ExpenseForm` loads suggestions on mount and again after each successful save
(`loadFrequent`; a failed read keeps the fixed chips). `usableSuggestions(list,
categories)` (pure, node-tested) joins each to its category, drops ones whose
category was deleted, keeps server order, caps at `SUGGESTION_LIMIT` (10).

With ≥ 1 usable suggestion the chip row shows them instead of `QUICK_AMOUNTS`:
label `compactVnd(amount)` + icon, no `+` (they **set**, the fixed chips **add**),
`aria-label` "Điền 23.000 ₫ · Ăn uống", title with the count. A click
(`applySuggestion`) sets the amount, selects the category, clears saved/error and
refocuses the amount field. Chips keep `tabIndex=-1`: the keyboard path
(`50k Enter`) is unchanged — see [fast-entry-goal](../rule/fast-entry-goal.md).
Up to 10 chips wrap to 2–3 lines in the 340–380 px column; the form grows taller.

Walked on 2026-11-24 against a local server: the chip appeared exactly after the
third `23k Enter`, a click after `Alt+2` restored `Ăn uống`, Enter saved.

## See also

- [expense-entry-form](expense-entry-form.md)
- [rest-api](../interface/rest-api.md)
