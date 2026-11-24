---
title: UI Conventions
category: rule
order: 3
purpose: Cross-component conventions: category colour, the native picker overlay, money display, and building on the UI kit.
status: active
updated: 2026-11-24
source: src/lib/format.ts, src/lib/picker.ts:10-28, src/components/ExpenseForm.tsx, src/components/DayDetail.tsx, src/components/Settings.tsx, src/components/ui/button.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: categoryHue, CATEGORY_HUES, openPicker, openPickerOnKey, showPicker, formatVnd, compactVnd, components/ui, kit
---

# UI Conventions

> Small rules that are easy to break by writing a component the obvious way instead of the way this app already does it.

## A category's colour is derived, not stored

There is no colour column on `categories`. `categoryHue(id)` indexes a fixed hue
palette — `[214, 152, 25, 340, 265, 190, 45, 0]` — with `abs(id - 1) % 8`, and every
use renders it as `hsl(hue 65% 42% / 0.16)`: the tinted icon tiles in the day list
and in Settings.

The **selected chip in the entry form does not use it** (since 2026-11-24). White
text on `hsl(hue 65% 42%)` measured 2.76:1 (hue 152), 3.10:1 (45) and 3.31:1 (190),
and no single HSL lightness brings every hue to 4.5:1; the selected chip is filled
with `--primary` instead (≥ 4.7:1 in both schemes), and the emoji tells the
categories apart.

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

The overlay input is `opacity-0`, so its own focus outline is invisible too. The
wrapper draws the ring instead (`focus-within:outline-2 outline-offset-2
outline-primary`), which keeps keyboard focus visible on these two fields.

## Money is formatted by the helpers, never inline

`formatVnd` for anything with room, `compactVnd` for calendar cells. Do not call
`Intl.NumberFormat` in a component — the suffix, the grouping locale and the
`"1,25tr"` compact form all live in `src/lib/format.ts`. Any element showing an
amount also carries the `.money` class for tabular figures.

## Styled elements come from the kit

Buttons, text inputs, labels, cards, switches, the view switcher, keycaps, banners
and pills are the shadcn/ui components in `src/components/ui/`, never re-styled
`<button>`s per screen. See [ui-kit](ui-kit.md) for the list and its exceptions
(the category radiogroup, the picker overlays).

## See also

- [ui-kit](ui-kit.md)
- [theme-tokens](theme-tokens.md)
- [ui-design-skills](ui-design-skills.md)
- [date-and-money-formats](../data/date-and-money-formats.md)
- [expense-entry-form](../behavior/expense-entry-form.md)
