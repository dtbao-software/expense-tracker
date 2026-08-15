---
title: Expense Entry Form and Day Detail
category: behavior
order: 7
purpose: How an expense is entered and validated in the UI, and how the selected day is listed.
status: active
updated: 2026-08-15
source: src/components/ExpenseForm.tsx, src/components/DayDetail.tsx
confidence: confirmed
keywords: ExpenseForm, DayDetail, QUICK_AMOUNTS, groupDigits, focusTick, radiogroup, onDelete
---

# Expense Entry Form and Day Detail

> The amount field re-groups its digits on every keystroke so a non-digit can never get in, and the day list re-sums its own total rather than trusting the month aggregate.

## ExpenseForm

```
ExpenseForm({ categories: Category[], spentOn: string,
              onSpentOnChange: (key: string) => void,
              onSubmit: (args: { amount: number; categoryId: number;
                                 spentOn: string; note: string }) => Promise<void>,
              focusTick: number })
```

Renders: the amount input with a ₫ suffix and quick-add chips; a `radiogroup` of
category chips, each tinted by `categoryHue`; a date field using the native picker
overlay; an optional note (`maxLength=120`); inline error text; and a submit button
whose label toggles "Lưu khoản chi" / "Đang lưu…" from local `saving` state.

**The amount field.** Every keystroke runs `parseDigits` then `groupDigits`, so the
displayed value is always `vi-VN`-grouped and always digits only. `QUICK_AMOUNTS`
is `[20000, 50000, 100000, 200000]`; a chip **adds** to the current parsed value
rather than replacing it, then re-groups.

**Validation on submit.** Requires `amount > 0` and a chosen `categoryId`;
otherwise it sets a Vietnamese inline error and refocuses the amount field. The
server re-validates the same things — see
[expense-and-category-rules](expense-and-category-rules.md).

**Focus.** An effect on `focusTick` focuses the amount input and pulses the
`.call-attention` ring, which is what Ctrl+N and the reminder both trigger.

## DayDetail

```
DayDetail({ dateKey: string, expenses: Expense[], onDelete: (id: number) => void })
```

Header shows `longDate(dateKey)` and the day's total. With no rows it shows
"Ngày này chưa có khoản chi nào."; otherwise a scrollable list where each row is a
category-hued icon chip, the category name, the note (rendered only when non-empty),
the formatted amount, and a trash button revealed on hover/focus that calls
`onDelete(e.id)`.

It computes its own `total` by reducing the `expenses` array it was handed — it does
**not** reuse `dayTotals` or `monthTotal`. `App.tsx` passes a filtered array, so the
displayed total always matches the visible rows even mid-refetch.

## See also

- [frontend-app-shell](frontend-app-shell.md)
- [ui-conventions](../rule/ui-conventions.md) — the picker overlay and the hue palette
- [date-and-money-formats](../data/date-and-money-formats.md)
