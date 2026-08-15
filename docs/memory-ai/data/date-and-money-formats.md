---
title: Date and Money Formats
category: data
order: 4
purpose: The date-string invariant, its known hole, and how amounts are stored and displayed.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs:128-144, src/lib/format.ts
confidence: confirmed
keywords: valid_date, dateKey, todayKey, formatVnd, compactVnd, groupDigits, parseDigits, WEEKDAYS
---

# Date and Money Formats

> Dates are `YYYY-MM-DD` strings validated by hand, amounts are integer VND with no decimals, and both are formatted for a Vietnamese reader.

## Dates

Every date crossing a boundary is a `YYYY-MM-DD` string — the SQL column, the
`dayTotals` key, the `spentOn` field, and `reminder_last_fired` all use it.

**Rust side.** `valid_date(s)` checks length 10, dashes at index 4 and 7, all other
characters ASCII digits, month in 1..=12 and day in 1..=31. It is deliberately
hand-rolled rather than using `chrono` for parsing.

🟡 **Known hole, unverified by any test:** the day check is a bare 1..=31 range, so
`"2026-02-31"` and `"2026-04-31"` pass validation and would be stored. Nothing
downstream rejects them; they would simply render as a day that does not exist.
A rebuild should either parse with `chrono::NaiveDate::parse_from_str` or add the
per-month day-count check.

`valid_date` is applied on insert only. Reads never re-validate.

**Frontend side.** `dateKey` / `todayKey` build the string from **local** date
fields explicitly. `toISOString()` is avoided on purpose: it converts to UTC first,
which shifts the day for timezones east of London — the exact bug this app would
hit in Vietnam (UTC+7) every evening.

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
