---
title: UI Conventions
category: rule
order: 3
purpose: Three cross-component conventions: category colour, the native picker overlay, and money display.
status: active
updated: 2026-08-15
source: src/lib/format.ts:89-93, src/lib/picker.ts, src/components/ExpenseForm.tsx, src/components/Settings.tsx
confidence: confirmed
keywords: categoryHue, CATEGORY_HUES, openPicker, showPicker, formatVnd, compactVnd
---

# UI Conventions

> Three small rules that are easy to break by writing a component the obvious way instead of the way this app already does it.

## A category's colour is derived, not stored

There is no colour column on `categories`. `categoryHue(id)` indexes a fixed hue
palette — `[214, 152, 25, 340, 265, 190, 45, 0]` — with `abs(id - 1) % 8`, and every
chip renders as `hsl(hue 65% 42% / α)`.

The effect: a category keeps the same accent everywhere (day list, form chips,
settings) with nothing persisted, and the eight seeded categories each get a
distinct hue. The cost: a ninth category reuses the first hue, and reordering ids
would reshuffle every colour. Use `categoryHue` — never pick a colour locally.

## Native date/time pickers are overlaid, not styled

Chromium renders `<input type="date">` in the browser locale, which does not match
the Vietnamese formatting used everywhere else. The workaround, in `src/lib/picker.ts`:

1. show a custom `<span>` with the Vietnamese-formatted label;
2. position a real `<input type="date">` / `type="time"` on top of it with
   `opacity-0`;
3. call `openPicker(el)` → `el.showPicker()` from the click or keydown (Enter /
   Space) handler, because the invisible calendar/clock icon cannot be clicked
   directly.

`showPicker()` throws when there is no user gesture or the picker is already open;
those exceptions are swallowed on purpose. Used by the date field in `ExpenseForm`
and the reminder time field in `Settings`.

## Money is formatted by the helpers, never inline

`formatVnd` for anything with room, `compactVnd` for calendar cells. Do not call
`Intl.NumberFormat` in a component — the suffix, the grouping locale and the
`"1,25tr"` compact form all live in `src/lib/format.ts`. Any element showing an
amount also carries the `.money` class for tabular figures.

## See also

- [theme-tokens](theme-tokens.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
- [expense-entry-form](../behavior/expense-entry-form.md)
