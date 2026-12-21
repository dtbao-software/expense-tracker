---
title: Expense Entry Form and Day Detail
category: behavior
order: 7
purpose: How an expense is entered and validated in the UI, and how the selected day is listed.
status: active
updated: 2026-12-17
source: src/components/ExpenseForm.tsx, src/components/DayDetail.tsx, src/App.tsx, src/lib/quick-entry.ts, src/lib/format.ts, src/lib/api.ts:213-214, src/lib/api.ts:233-238, src-tauri/src/reminder.rs:208-216, src/index.css, src/components/SideSwitch.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: ExpenseForm, DayDetail, dayLabel, amountSize, justAddedId, enter-row, scroll-fade, QUICK_AMOUNTS, groupDigits, scaleAmount, MAX_AMOUNT, defaultCategoryId, categoryAtShortcut, LAST_CATEGORY_KEY, last_category_id, SAVED_MS, hideWindow, requestSubmit, aria-keyshortcuts, focusTick, radiogroup, onDelete, SideSwitch, sideForKey, Categories, Thu, income
---

# Expense Entry Form and Day Detail

> A keyboard-first form: the caret starts in the amount field, `k`/`tr` scale the amount, Enter saves with the remembered category, Esc clears or hides the window; the day list re-sums its own total rather than trusting the month aggregate.

## Chi and Thu

A `SideSwitch` leads the form. In the amount field `+` switches to Thu and `-` to Chi
(`sideForKey`); neither is part of an amount. Each side keeps its own picked category,
quick amounts and remembered category (`last_income_category_id`), and `Alt+1…9` acts on
the side shown. The form returns to Chi after every save, Esc, Ctrl+N and the global
shortcut, so an expense takes the same keys as before and is never saved as income by
a switch left over from last time. `categories` is `Categories` (both sides). The day
list shows both, income with `+` in green, with the day's Thu and Chi when it has
income. Phone keyboards may not send `+` as a key: the switch is the way there
(inferred). See [income-side](../data/income-side.md).

## ExpenseForm

```
ExpenseForm({ categories: Categories, spentOn: string,
              onSpentOnChange: (key: string) => void,
              onSubmit: (args: { amount: number; categoryId: number;
                                 spentOn: string; note: string }) => Promise<void>,
              focusTick: number })
```

A kit `Card` holding a `<form aria-label="Thêm khoản chi">` (no visible heading:
the amount field leads the card). Top to bottom: a label row "Số tiền" with the
hint `k` nghìn · `tr` triệu in kit `Kbd` keycaps; the amount field as the hero (a
64px filled field, right-aligned like a calculator display, `font-display` 32px
semibold, stepping down to `text-2xl` past 11 characters and `text-xl` past 15 via
`amountSize`, with a ₫ suffix); quick-add pills (`Button` secondary `xs`); a label
row "Loại chi tiêu" with the hint `Alt` + số; a `radiogroup` of pill chips, where
the **selected** chip is filled with `--primary` and the others sit on `--fill`
(see [ui-conventions](../rule/ui-conventions.md) for why not `categoryHue`); a date
field using the native picker overlay, labelled with `dayLabel` ("Hôm nay",
"Hôm qua", else `dd/mm/yyyy`); an optional note (kit `Input`, `maxLength=120`); an
inline error (kit `Alert`); the submit `Button` (`lg`, full width) whose label
toggles "Lưu khoản chi" / "Đang lưu…" from local `saving` state; and a
fixed-height line under it that shows either the shortcut hint or the "saved"
status. The layout serves [fast-entry-goal](../rule/fast-entry-goal.md): the
keyboard path is amount → Enter.

**Focus.** An effect keyed on `spentOn` focuses the amount input (with
`preventScroll`). It runs on mount, so the caret is in the amount field as soon as
the calendar view appears, and again whenever the day changes through a calendar
click or the date picker. A separate effect on `focusTick` focuses it and pulses
the `.call-attention` ring; that is what Ctrl+N, the reminder and the global
Ctrl+Alt+N shortcut trigger (`ExpenseForm.tsx:98-107`).

**The amount field.** Every keystroke runs `groupDigits` alone — it strips every
non-digit and leading zeros itself — so the displayed value is always
`vi-VN`-grouped and digits only; typing also clears the "saved" line. A `keydown`
handler runs first: for a single-character key with no Ctrl/Alt/Meta it calls
`scaleAmount(parseDigits(current), key)` from `src/lib/quick-entry.ts`. `k`
multiplies by 1.000, `t` or `m` by 1.000.000 (case-insensitive); on a non-null
result the key is swallowed and the field set to the scaled, re-grouped value. So
`50k` shows `50.000` and `2tr` shows `2.000.000` (the `r` is a non-digit the field
drops). `scaleAmount` returns `null` for any other key, for an empty amount, and
for a result above `MAX_AMOUNT` (999.999.999.999); the key then falls through to
normal handling. There is no decimal form: 1,5 triệu is typed `1500k`.

**Quick-add chips.** Once the account has frequent amounts, the row shows those
instead (they **set** amount and category) — see
[frequent-amount-suggestions](frequent-amount-suggestions.md). Otherwise
`QUICK_AMOUNTS` is `[20000, 50000, 100000, 200000]`; a chip
**adds** to the current parsed value rather than replacing it, then re-groups. The
chips have `tabIndex=-1`: they are a pointer convenience, and keeping them out of
the tab order puts the category group one Tab away from the amount.

**Category group.** A roving tabindex makes the whole group one tab stop: only the
selected chip has `tabIndex=0` (or the first chip while nothing is selected).
Inside the group, ArrowRight/ArrowDown and ArrowLeft/ArrowUp move the selection
with wrap-around, Home/End jump to the ends, and focus follows the selected chip.
Enter on a chip calls `form.requestSubmit()` instead of the button's own click, so
the expense saves straight from the group. Each of the first nine chips carries
`aria-keyshortcuts` `Alt+1` … `Alt+9`.

**Window-level keys** — one listener set while the form is mounted, i.e. only on
the calendar view:

- `Alt+1` … `Alt+9` (no Ctrl/Meta) select the category at that position via
  `categoryAtShortcut`; other digits, or positions past the list, do nothing.
- Number badges on the first nine chips show only while **Alt alone** is held: an
  Alt keydown sets the flag only when Ctrl and Meta are up; a Ctrl or Meta keydown,
  an Alt keyup, any keyup without Alt, and window blur all clear it. That keeps the
  badges from flashing when Ctrl+Alt+N brings the window up (verified 2026-11-24).
  The badges sit absolutely positioned on the chip corner, so showing them causes
  no layout shift.
- `Escape` (not already handled, no modifiers): when the form is dirty (amount,
  note or error non-empty) it clears amount, note and error and refocuses the
  amount; otherwise it calls `api.hideWindow()`, which puts the window in the tray
  exactly like its X button. `hideWindow` invokes the `hide_window` command — see
  [tray-and-window-lifecycle](tray-and-window-lifecycle.md). The frontend never
  closes the window itself (a lesson from the Electron period, recorded in
  [platform-conversion](../rule/platform-conversion.md)). In a browser tab there is
  no tray: `hideWindow` resolves without doing anything, so Esc stops at clearing.

**Default category.** On mount the form reads `api.getSettings()` once and takes
`last_category_id` (`LAST_CATEGORY_KEY`) as the remembered category when it parses
as a positive integer, else `null`; a failed read also gives `null`. No default is
applied until that read finishes. From then an effect keeps
`categoryId = defaultCategoryId(categories, categoryId, remembered)`: the current
selection while it still exists, else the remembered one if it still exists, else
the first category. That also recovers when the selected category is deleted in
Settings. Saving never needs a category click, and the category of the last saved
expense survives a restart.

**Validation on submit.** Requires `amount > 0` — otherwise *"Nhập số tiền lớn hơn
0."* and the amount field is refocused — and a `categoryId` present in the current
list — otherwise *"Chọn một loại chi tiêu."*, with no refocus. Because of the
default above, the second branch is reached only while the list or the
remembered-category read is still pending. The server re-validates the same things
— see [expense-and-category-rules](expense-and-category-rules.md).

**On success** the amount and note are cleared (category and date stay), the amount
field is refocused, and the "saved" line reads *"Đã lưu 50.000 ₫ · 🍜 Ăn uống"*
(amount via `formatVnd`, the category's icon and name, plus `· Hôm qua` or
`· dd/mm/yyyy` from `dayLabel` when the day is not today). The form then writes the category id to `last_category_id` with
`api.setSetting`; a failure there is swallowed on purpose — remembering the
category is a convenience and must not turn a successful save into an error.

**On failure** the form shows `api.errorText(err)`, the bare Vietnamese sentence
the Rust command rejected with (`ExpenseForm.tsx:204-236`). A Tauri rejection is
already a plain string, so `errorText` passes it through; the earlier `String(err)`
path (which showed an `Error: ` prefix under Electron) is gone.

**The saved line.** It shares one fixed-height (20px) slot under the submit button
with the shortcut hint — desktop: `Enter` lưu · `Esc` đóng · `Ctrl+Alt+N` mở từ mọi
nơi; web: `Enter` lưu · `Esc` xóa (no global shortcut, no window to hide). The
two paragraphs are stacked, so the button never moves: the hint lifts 8px out as
the confirmation rises 8px in, and back when it clears (opacity + translate on the
spring, 440ms).
The status paragraph has `role="status"` and is always in the DOM; the hint is
`aria-hidden` while the status shows. The text uses the `ink` colour for contrast;
only the check icon uses `accent`. A timer clears the line after 3 s (`SAVED_MS`).
Under reduced motion the global rule in `src/index.css` drops the translate and
keeps the cross-fade.

## DayDetail

```
DayDetail({ dateKey, expenses, onDelete: (removed: Removed) => void,
            justAddedId, removed, onUndo, restoring })
```

A kit `Card`; the header shows `longDate(dateKey)` and the day's total. With no
rows it shows "Ngày này chưa có khoản chi nào."; otherwise a scrollable list (no
row borders; a row highlights on hover) where each row is a category-hued icon
tile, the category name, the note (rendered only when non-empty), the formatted
amount, and a `destructive` icon `Button` revealed on hover/focus (always shown on touch) that
deletes straight away, with no confirmation; a 5 s in-place undo line follows —
see [day-list-undo](day-list-undo.md).

The row whose id equals `justAddedId` carries `.enter-row`: it drops in 6px from
above (towards the form it came from) and flashes `--primary-soft` once. Observed
running on 2026-11-24 (`getAnimations()` → `enter-row`, `flash-row`). The list has
`.scroll-fade`, so its top or bottom edge fades only when more rows are hidden
there.

It computes its own `total` by reducing the `expenses` array it was handed — it does
**not** reuse `dayTotals` or `monthTotal`. `App.tsx` passes a filtered array, so the
displayed total always matches the visible rows even mid-refetch.

## See also

- [frontend-app-shell](frontend-app-shell.md)
- [ui-conventions](../rule/ui-conventions.md) — the picker overlay and the hue palette
- [date-and-money-formats](../data/date-and-money-formats.md)
