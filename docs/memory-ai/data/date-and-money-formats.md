---
title: Date and Money Formats
category: data
order: 4
purpose: The date-string invariant and how amounts are stored and displayed, including the known compactVnd defect.
status: active
updated: 2026-11-24
source: crates/expense-core/src/model.rs, crates/expense-core/src/store.rs, src-tauri/src/reminder.rs:101-107, src/lib/quick-entry.ts, src/lib/format.ts, src/components/Calendar.tsx:71
confidence: confirmed
verified_at: 2026-11-24
keywords: valid_date, MAX_AMOUNT, NaiveDate, from_ymd_opt, dateKey, todayKey, dayLabel, formatVnd, compactVnd, groupDigits, parseDigits, WEEKDAYS
---

# Date and Money Formats

> Dates are `YYYY-MM-DD` strings checked against the real calendar, amounts are integer VND with no decimals, and both are formatted for a Vietnamese reader.

## Dates

Every date crossing a boundary is a `YYYY-MM-DD` string — the SQL column, the
`dayTotals` key, the `spentOn` field, the `/api/days/{date}/total` path segment, and
the desktop's `reminderLastFired` all use it.

**Backend side.** `valid_date(s)` in `expense-core` `model.rs` (shared by the store's
`insert_expense` and `day_total`) is two steps: a shape check (exactly
10 bytes, `-` at positions 4 and 7, ASCII digits elsewhere), then
`chrono::NaiveDate::from_ymd_opt(year, month, day)` must return a date. The second
step rejects a day that does not exist — `2026-02-29`, `2026-02-31`, `2026-04-31`,
month `00`, day `00` — while accepting `2028-02-29` (a leap year). Covered by the
`dates_must_exist` (model) and `rejects_dates_that_do_not_exist` (store) tests, and observed through the real UI bridge on
2026-11-24 (`2026-02-31` refused with "Ngày … không hợp lệ (định dạng YYYY-MM-DD).").

History: the v0.1.0 Rust check only tested month 1..=12 and day 1..=31, so it
accepted `2026-02-31`; the Electron rewrite fixed that and the fix was carried back
with chrono. `valid_date` is applied on insert only. Reads never re-validate.

**Two "today" helpers, deliberately separate.** The desktop scheduler computes today
from `chrono::Local::now().naive_local()` formatted `%Y-%m-%d` (the desktop
machine's clock, not the server's); the UI uses `dateKey` /
`todayKey` in `src/lib/format.ts`, which build the string from **local** date fields
and avoid `toISOString()` on purpose — it converts to UTC first, which would put a
late-evening expense on the wrong day in Vietnam (UTC+7). Both sides are local time,
so they agree on what "today" is.

Display helpers: `longDate` → `"Thứ Năm, 14/08/2026"`, `shortDate` →
`"14/08/2026"`, `monthLabel` → `"Tháng 8 năm 2026"`, and
`dayLabel(key, today)` → `"Hôm nay"` / `"Hôm qua"` / `shortDate(key)` for the entry
form's date field and saved line. `dayLabel` takes `today` as an argument (callers
pass `todayKey()`) so it stays pure; "yesterday" is computed with local
`new Date(y, m - 1, d - 1)`, so month and year boundaries roll over correctly
(tested in `src/lib/format.test.js`). `WEEKDAYS` is Monday-first
(`Th 2` … `CN`) and `leadingBlanks` computes the calendar's leading empty cells
consistently with Monday = 0.

## Money

Amounts are **integer VND**. There is no decimal component anywhere — not in the
column (`amount_vnd INTEGER`), not in the types (`i64` / number), not in the UI.
The range is 1 ..= 999 999 999 999: `MAX_AMOUNT` in `src/lib/quick-entry.ts` caps a
scaled entry in the form, and since `69bd878` the same `MAX_AMOUNT` in
`expense-core` `model.rs` is enforced by `insert_expense` on the server.

| Helper | Output | Used by |
|---|---|---|
| `formatVnd` | grouped `vi-VN` digits + `" ₫"` | totals, list rows, the saved line |
| `compactVnd` | `"50k"`, `"1,25tr"` (comma decimal, trailing zeros stripped — see the defect below) | calendar cells, where space is tight |
| `groupDigits` / `parseDigits` | strip non-digits, drop leading zeros, regroup | the amount input |

The amount input never holds a raw number: it re-groups on every keystroke, so a
non-digit can never be typed into it (the `k` / `tr` suffixes are intercepted on
keydown before they reach it — see [expense-entry-form](../behavior/expense-entry-form.md)).
The parse back to a number happens at submit.

🟢 **Known defect — `compactVnd` at 10 million and above.** From 10,000,000 ₫ the
millions are rounded to a whole number with no decimal comma, and the
trailing-zero strip then eats that number's own zeros — so any amount that rounds
to a multiple of ten million loses one or more digits (amounts such as 15,000,000
→ `"15tr"` are unaffected). Run against the code on 2026-11-24 (the function is
platform-independent and unchanged by the Tauri move):

| Input | Output | Should read |
|---|---|---|
| 50,000 | `"50k"` | `"50k"` |
| 1,250,000 | `"1,25tr"` | `"1,25tr"` |
| 2,000,000 | `"2tr"` | `"2tr"` |
| 10,000,000 | `"1tr"` | `"10tr"` |
| 20,000,000 | `"2tr"` | `"20tr"` |
| 100,000,000 | `"1tr"` | `"100tr"` |

The thousands branch is not affected: its strip only removes a `,0` decimal. The
visible symptom is a calendar cell showing a day total ten or a hundred times too
small; the full `formatVnd` figure in the day detail stays correct.

## See also

- [sqlite-schema](sqlite-schema.md)
- [expense-entry-form](../behavior/expense-entry-form.md)
- [ui-conventions](../rule/ui-conventions.md)
