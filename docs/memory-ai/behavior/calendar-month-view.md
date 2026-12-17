---
title: Calendar and Month Summary
category: behavior
order: 6
purpose: How the month grid is laid out, shaded and animated, and what the summary at the top of the calendar card computes.
status: active
updated: 2026-12-17
source: src/components/Calendar.tsx, src/components/MonthSummary.tsx, src/App.tsx, src/lib/format.ts, src/index.css
confidence: inferred
verified_at: 2026-11-24
keywords: Calendar, MonthSummary, MonthNav, leadingBlanks, compactVnd, heat, intensity, direction, enter-month, goToMonth, Badge, incomeDayTotals, incomeTotal, Còn lại
---

# Calendar and Month Summary

> A Monday-first grid where each day is shaded in proportion to the biggest spending day of that month, under a summary that compares the month against the previous one; a month change slides the grid in from the side it was asked for.

## Calendar

```
Calendar({ year, month, dayTotals: Record<string, number>,
           selected: string, onSelect: (key: string) => void,
           direction: -1 | 0 | 1 })
```

Renders a 7-column weekday header (`WEEKDAYS`, Monday-first) then a 6-row day grid.
Leading empty cells come from `leadingBlanks(year, month)`, consistent with
Monday = 0. Each day is a borderless button: the day number (a filled `--primary`
circle if it is today; `ink` when the day has spending, muted otherwise) and, only
when the amount is above zero, the `compactVnd` total. The selected day gets a
`ring-2 ring-primary` and `aria-pressed`; cells use the `press` utility.

**Heat shading.** `max` is the largest `dayTotals` value whose key starts with the
visible `YYYY-MM` prefix. Per cell:

```
intensity = amount > 0 && max > 0 ? 0.08 + 0.32 * (amount / max) : 0
background = rgba(var(--heat), intensity)
```

The `0.08` floor keeps a small amount next to one huge day visible. The ceiling is
0.40: at that tint `ink` text measured 9.0:1 (light) and 10.0:1 (dark) on
2026-11-24, which is why a day with spending shows its number in `ink`. A muted
number there fell to 2.7:1. `--heat` is an `"R, G, B"` triple so it can go into
`rgba()`.

Each cell's `aria-label` states the day plus either the formatted amount or
"chưa có khoản chi".

**Month slide.** The grid is keyed by `year-month`, so a month change remounts it.
When `direction` is not 0 it carries `.enter-month`, and `--from-x` is
`direction × 16px`: back slides in from the left, forward from the right (spring,
440ms; a cross-fade under reduced motion). `App` computes the direction in
`goToMonth` by comparing `year × 12 + month`, so the chevrons, "Hôm nay" and a
calendar click into another month all slide the right way. Entering a view
(`showView`) resets it to 0, so coming back from Settings does not replay a slide.
Verified in the browser on 2026-11-24: prev → `-16px`, next → `16px`, Settings and
back → no animation, "Hôm nay" from December → `-16px`.

**Income.** A day with income has a small green `+15tr` chip by its number
(`incomeDayTotals`), on its own surface so it stays legible over the tint. The tint
still means spending only. See [income-side](../data/income-side.md).

## Month navigation

`MonthNav` (inline in `App.tsx`, in the header row) shows the `monthLabel` heading
and Apple Calendar's cluster beside it: a ghost `‹` (`onShift(-1)`), a secondary
"Hôm nay" button and a ghost `›` (`onShift(1)`). In the Settings view the header
shows "Cài đặt" instead.

## MonthSummary

```
MonthSummary({ monthTotal, incomeTotal, previousTotal, daysWithSpending })
```

Sits at the top of the calendar card: "Tổng chi tháng" and the total in
`font-display text-3xl` on the left; on the right a trend `Badge` and the summary
line. It computes:

| Value | Formula |
|---|---|
| `delta` | `monthTotal - previousTotal` |
| `percent` | `previousTotal > 0 ? round(delta / previousTotal * 100) : null` |
| `average` | `daysWithSpending > 0 ? round(monthTotal / daysWithSpending) : 0` |

"Tổng thu" and "Còn lại" (income − spending of the month, a minus sign when negative)
stand beside the total **only once the month has income**, so a book without income
looks as it did.

The summary line reads *"{n} ngày có chi tiêu · trung bình {formatVnd(average)}/ngày"*,
or a zero-state sentence. The badge renders **only when `previousTotal > 0`**:
`bad` (red, `TrendingUp` icon) when spending rose, `good` (green, `TrendingDown`)
when it fell, each with the absolute delta, the percentage when it can be computed
and "so với tháng trước"; an unchanged total shows a neutral "Bằng tháng trước"
(before 2026-11-24 it showed a green down glyph with 0 ₫).

Note the average divides by days that had spending, not by days in the month, so
a sparse month does not read as artificially cheap. 🟡 *Inferred:* that this is a
deliberate choice — no comment in the code states the intent.

## See also

- [frontend-app-shell](frontend-app-shell.md)
- [theme-tokens](../rule/theme-tokens.md)
- [ui-kit](../rule/ui-kit.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
