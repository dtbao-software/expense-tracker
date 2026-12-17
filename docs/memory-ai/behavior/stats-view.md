---
title: Stats Tab - Spending Chart and Month Comparison
category: behavior
order: 20
purpose: What the Thống kê tab shows - the five chart ranges and how their dates are computed, the SVG chart's interaction, and the month-over-month comparison.
status: active
updated: 2026-12-17
source: src/components/StatsView.tsx, src/components/SpendingChart.tsx, src/components/MonthCompare.tsx, src/lib/stats.ts, src/lib/stats.test.js, src/lib/navigation.ts, src/lib/navigation.test.js, src/App.tsx, crates/expense-core/src/store.rs, crates/expense-server/src/api.rs, src/lib/format.ts, src/components/SideSwitch.tsx, src/components/ui/badge.tsx
confidence: confirmed
verified_at: 2026-12-10
keywords: StatsView, SpendingChart, MonthCompare, RangeKind, rangeFor, fillDays, fillMonths, niceMax, summarize, axisLabels, periodLabel, comparisonRanges, change, categoryRows, qlct.stats.range, "#thong-ke", day_totals_between, month_totals_between, category_totals_between, MAX_RANGE_DAYS, /api/stats/days, /api/stats/months, /api/stats/categories, compactVnd, changeTone, rangeDescription, statsSide, SideSwitch, /api/stats/income, good, bad
---

# Stats Tab - Spending Chart and Month Comparison

> A third tab, "Thống kê" (`#thong-ke`), between "Lịch chi tiêu" and "Cài đặt":
> a bar chart over one of five ranges ending with the month on screen, its total /
> average / peak, and a comparison with the previous month.

Asked for by the owner on 2026-12-10: daily over 1, 3, 6, 12 months and monthly
over a year; compare last month and this month by amount and percent (the
existing `MonthSummary` badge already did whole months; the owner chose to add
the same-period and per-category comparison).

## Chi and Thu

A `SideSwitch` beside the range picker turns the chart, its figures and the month
comparison to spending or income together (`statsSide` in `App`, back to Chi on a
reload). Income bars are green (`--accent`), spending blue. `changeTone(side, delta)`
names a change `good` or `bad` (the kit `Badge` variants, formerly `down` / `up`): more
income is good, more spending is bad. The side is part of the stale-response key, and
until the new side answers the figures read "…" rather than the other side's numbers.
See [income-side](../data/income-side.md).

## Ranges (`rangeFor(kind, year, month, today)`, pure)

The header keeps the calendar's month navigation; the month on screen anchors
every range. `from` = first day of the earliest whole month, `to` = today when the
anchor month holds today, else its last day; `end` = the anchor month's last day.

| Kind | Label | Bars |
|---|---|---|
| `1m` | 1 tháng | days of the anchor month |
| `3m` / `6m` | 3 / 6 tháng | days of 3 / 6 whole months |
| `12m` | 1 năm | days of 12 whole months (≤ 366, the server cap) |
| `year` | Theo tháng | 12 months |

Data: `GET /api/stats/days|months/{from}/{to}` (SQL `GROUP BY substr(spent_on,…)`,
empty periods absent). The chart is filled to `end` with zeros (`fillDays` /
`fillMonths`) so the running month draws at full width; total, average (per bar,
zeros included) and peak count only bars up to `to`. The picked kind is kept in
`localStorage` `qlct.stats.range`. Reloads on window focus; the tab unmounts when
hidden, so opening it always fetches fresh. A response for a range no longer on
screen is dropped (`latest` ref vs the range key), so fast switching on a slow
link cannot draw old data.

## Chart (`SpendingChart`)

SVG sized by a `ResizeObserver` to the real width (text never stretches); plot 200
px + 10 px top pad; y axis `niceMax` (1/2/2.5/5 × 10ⁿ) with two dashed grid lines
labelled by `compactVnd`; x labels weekly (`8/11`) for ≤ 31 bars, else per month
(`T11`), every other month past six. Bar gaps shrink to 0 for a year of days.
Mouse hover, touch tap, or the arrow keys / Home / End (SVG is focusable) pick a
bar: the others dim, a tooltip shows `periodLabel` + amount ("Không chi" /
"Không thu" for 0).
The stats column is `grid-cols-[minmax(0,1fr)]` so the fixed-width SVG can shrink
(it once forced a horizontal scrollbar).

## Month comparison (`MonthCompare`)

Figures are stored with the `Question` (side + `ComparisonRanges`) they answer and
shown only while it is current: a month change never renders last month's numbers (it
once crashed reading the missing same-period range). `comparisonRanges`: current = anchor month to today (or whole); previous = the
month before, whole; `previousSame` (running month only) = previous month day 1
to the same day number, capped at its last day. Three `categoryTotals` calls;
lines "Cùng kỳ" and "Tháng này tới hôm nay / Cả tháng N" with `change(now,
before)` = delta + rounded percent (null when before = 0 → badge "Mới"). The
category list (`categoryRows`) uses the same-period basis while the month runs,
biggest absolute change first. Badges say "Tăng"/"Giảm" plus red/green — never
colour alone.

## Verified (2026-12-10)

`pnpm test` (stats, navigation). On a local server with a seeded year: each of
the five ranges' totals equalled the sum of `/api/stats/...`, bar counts equalled
non-empty periods; the same-period figures equalled a hand computation
(−415.000 ₫, −65 %). Screenshots dark desktop and light 390 px phone.

## See also

- [frontend-app-shell](frontend-app-shell.md), [rest-api](../interface/rest-api.md)
- [date-and-money-formats](../data/date-and-money-formats.md) (`compactVnd`: whole
  tens of millions keep their zeros since 2026-12-10)
