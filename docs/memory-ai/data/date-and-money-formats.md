---
title: Date and Money Formats
category: data
order: 4
purpose: The date-string invariant, its known hole, and how amounts are stored and displayed.
status: active
updated: 2026-08-16
source: electron/db.js:100-112, electron/reminder.js:38-46, src/lib/format.ts
confidence: confirmed
keywords: validDate, dateKey, todayKey, formatVnd, compactVnd, groupDigits, parseDigits, WEEKDAYS
---

# Date and Money Formats

> Dates are `YYYY-MM-DD` strings validated by hand, amounts are integer VND with no decimals, and both are formatted for a Vietnamese reader.

## Dates

Every date crossing a boundary is a `YYYY-MM-DD` string — the SQL column, the
`dayTotals` key, the `spentOn` field, and `reminder_last_fired` all use it.

**Main-process side.** `validDate(s)` in `electron/db.js` is two steps: a
`/^\d{4}-\d{2}-\d{2}$/` shape test, then a round-trip —
`new Date(s + "T00:00:00Z").toISOString().startsWith(s)`. The round-trip is what
rejects an impossible day: JavaScript rolls `2026-02-31` forward to `2026-03-03`,
so the prefix no longer matches.

This closes the hole the Rust version had (a bare 1..=31 day range accepted
`2026-02-31`). Covered by `electron/db.test.js` — leap year, non-leap February,
a 30-day month, and an unpadded month.

`validDate` is applied on insert only. Reads never re-validate.

**Two date helpers, deliberately separate.** `dateKey` exists twice: in
`electron/reminder.js` for the scheduler, and in `src/lib/format.ts` for the UI.
Both build the string from **local** date fields explicitly, and both avoid
`toISOString()` for that purpose on purpose — it converts to UTC first, which
shifts the day for timezones east of London, the exact bug this app would hit in
Vietnam (UTC+7) every evening. (`validDate` uses `toISOString` safely because it
pins the input to `T00:00:00Z` first, so no conversion happens.) Duplicating the
helper is the price of `electron/` and `src/` sharing no module.

Display helpers: `longDate` → `"Thứ Năm, 14/08/2026"`, `shortDate` →
`"14/08/2026"`, `monthLabel` → `"Tháng 8 năm 2026"`. `WEEKDAYS` is Monday-first
(`Th 2` … `CN`) and `leadingBlanks` computes the calendar's leading empty cells
consistently with Monday = 0.

## Money

Amounts are **integer VND**. There is no decimal component anywhere — not in the
column (`amount_vnd INTEGER`), not in the type, not in the UI.

| Helper | Output | Used by |
|---|---|---|
| `formatVnd` | grouped `vi-VN` digits + `" ₫"` | totals, list rows |
| `compactVnd` | `"50k"`, `"1,25tr"` (comma decimal, trailing zeros stripped) | calendar cells, where space is tight |
| `groupDigits` / `parseDigits` | strip non-digits, drop leading zeros, regroup | the amount input, on every keystroke |

The amount input never holds a raw number: it re-groups on every keystroke, so a
non-digit can never be typed into it. The parse back to a number happens at submit.

## See also

- [sqlite-schema](sqlite-schema.md)
- [expense-entry-form](../behavior/expense-entry-form.md)
- [ui-conventions](../rule/ui-conventions.md)
