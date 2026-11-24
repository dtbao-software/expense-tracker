---
title: UI Conventions
category: rule
order: 3
purpose: Three cross-component conventions: category colour, the native picker overlay, and money display.
status: active
updated: 2026-11-24
source: src/lib/format.ts:89-93, src/lib/picker.ts:10-28, src/components/ExpenseForm.tsx, src/components/Settings.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: categoryHue, CATEGORY_HUES, openPicker, openPickerOnKey, showPicker, formatVnd, compactVnd
---

# UI Conventions

> Three small rules that are easy to break by writing a component the obvious way instead of the way this app already does it.

## A category's colour is derived, not stored

There is no colour column on `categories`. `categoryHue(id)` indexes a fixed hue
palette — `[214, 152, 25, 340, 265, 190, 45, 0]` — with `abs(id - 1) % 8`, and every
use renders it as `hsl(hue 65% 42%)`: with an alpha (`/ 0.18`) for the tinted icon
backgrounds in the day list and Settings, and opaque for the selected chip in the
entry form.

The effect: a category keeps the same accent everywhere (day list, form chips,
settings) with nothing persisted, and the eight seeded categories each get a
distinct hue. The cost: a ninth category reuses the first hue, and reordering ids
would reshuffle every colour. Use `categoryHue` — never pick a colour locally.

## Native date/time pickers are overlaid, not styled

Chromium renders `<input type="date">` / `type="time"` in the webview locale
(`08/14/2026`, `8:00 PM`), which does not match the Vietnamese formatting used
everywhere else. The workaround, in `src/lib/picker.ts`:

1. show a custom `<span>` with the label the app wants (the date field shows
   `dd/mm/yyyy`; the reminder field shows the stored `HH:MM`);
2. position a real `<input type="date">` / `type="time"` on top of it with
   `opacity-0`;
3. wire `onClick={openPicker}` and `onKeyDown={openPickerOnKey}` on that input.
   Both take the **event**, not the element: `openPicker` reads
   `event.currentTarget`, returns early when `showPicker` does not exist, calls
   `preventDefault()`, then `showPicker()`. `openPickerOnKey` forwards only Enter
   and Space to `openPicker`. This is needed because Chromium opens a time picker
   only from its clock icon, which is invisible here, so without it the field
   looked dead.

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
- [ui-design-skills](ui-design-skills.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
- [expense-entry-form](../behavior/expense-entry-form.md)
