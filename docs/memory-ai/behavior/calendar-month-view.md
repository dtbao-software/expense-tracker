---
title: Calendar and Month Summary
category: behavior
order: 6
purpose: How the month grid is laid out and shaded, and what the summary header computes.
status: active
updated: 2026-11-24
source: src/components/Calendar.tsx, src/components/MonthSummary.tsx, src/lib/format.ts, src/index.css
confidence: inferred
verified_at: 2026-11-24
keywords: Calendar, MonthSummary, leadingBlanks, compactVnd, heat, intensity, onShift, onToday
---

# Calendar and Month Summary

> A Monday-first grid where each day is shaded in proportion to the biggest spending day of that month, above a header that compares the month against the previous one.

## Calendar

```
Calendar({ year, month, dayTotals: Record<string, number>,
           selected: string, onSelect: (key: string) => void })
```

Renders a 7-column weekday header (`WEEKDAYS`, Monday-first) then a 6-row day grid.
Leading empty cells come from `leadingBlanks(year, month)`, consistent with
Monday = 0. Each day is a button showing the day number — a filled circle if it is
today, a ring if it is `selected` — and, only when the amount is above zero, the
`compactVnd` total.

**Heat shading.** `max` is the largest `dayTotals` value whose key starts with the
visible `YYYY-MM` prefix. Per cell:

```
intensity = amount > 0 && max > 0 ? 0.1 + 0.45 * (amount / max) : 0
background = rgba(var(--heat), intensity)
```

The `0.1` floor matters: without it a small amount next to one huge day would be
invisible (the code comment says as much). The ceiling is 0.55; 🟡 *inferred:* it
is kept that low so the text stays readable. `--heat` is stored as an
`"R, G, B"` triple rather than a hex value precisely so it can be dropped into
`rgba()`.

Each cell's `aria-label` states the day plus either the formatted amount or
"chưa có khoản chi".

## MonthSummary

```
MonthSummary({ year, month, monthTotal, previousTotal, daysWithSpending,
               onShift: (delta: number) => void, onToday: () => void })
```

Renders prev/next chevrons calling `onShift(-1 | 1)`, the `monthLabel` heading, a
"Hôm nay" button, a summary line, and the total.

It computes:

| Value | Formula |
|---|---|
| `delta` | `monthTotal - previousTotal` |
| `percent` | `previousTotal > 0 ? round(delta / previousTotal * 100) : null` |
| `average` | `daysWithSpending > 0 ? round(monthTotal / daysWithSpending) : 0` |

The summary line reads *"{n} ngày có chi tiêu · trung bình {formatVnd(average)}/ngày"*,
or a zero-state sentence. The delta line renders **only when `previousTotal > 0`**,
with an up/down glyph coloured `--danger` when spending rose and `--accent` when it
fell (an unchanged total also gets the down glyph and `--accent`), plus the
percentage when it can be computed.

Note the average divides by days that had spending, not by days in the month, so
a sparse month does not read as artificially cheap. 🟡 *Inferred:* that this is a
deliberate choice — no comment in the code states the intent.

## See also

- [frontend-app-shell](frontend-app-shell.md)
- [theme-tokens](../rule/theme-tokens.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
