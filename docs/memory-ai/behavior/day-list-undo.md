---
title: Day List Delete and Undo
category: behavior
order: 16
purpose: How deleting an expense from the day list works - one click, no dialog - and the five-second undo line that replaces the row.
status: active
updated: 2026-12-17
source: src/components/DayDetail.tsx, src/App.tsx, src/index.css
confidence: confirmed
verified_at: 2026-11-24
keywords: DayDetail, Removed, UNDO_MS, undoRemove, removeExpense, viaKeyboard, restoring, fade-in, Hoàn tác, Undo2, pointer-coarse
---

# Day List Delete and Undo

> Delete stays one click with no dialog; the row is replaced in place by "Đã xóa 23.000 ₫ · 🍜 Ăn uống · Hoàn tác" for 5 s, and Hoàn tác re-adds the expense.

Added on 2026-11-24 from the apple-design audit (forgiveness: easy undo instead of
confirmation dialogs, which [fast-entry-goal](../rule/fast-entry-goal.md) forbids
on the entry path). See [apple-design-audit](../rule/apple-design-audit.md).

The list holds expenses and incomes; both delete and undo the same way.

## Delete

The row's destructive icon button calls `onDelete({ expense, index, viaKeyboard })`;
`viaKeyboard` is `event.detail === 0` (Enter/Space activation). On a mouse it is
revealed by row hover or focus; on a coarse pointer (touch) it is always visible
(`pointer-coarse:opacity-100`) and 44 px.

`App.removeExpense` deletes on the server, stores `removed`, reloads the month. The
day list filters out `removed.expense.id` at once, so the row leaves before the
reload lands.

## Undo line

While `removed` is set and its `spentOn` is the shown day, `DayDetail` splices an
undo `<li>` at the deleted row's index: `min-h-11` (same height as a row, nothing
moves), `.fade-in` (200 ms opacity), text in `role="status"`, a ghost `Button`
"Hoàn tác" in primary colour with `autoFocus` only when the delete came from the
keyboard. `UNDO_MS = 5000` clears it.

`undoRemove` re-adds the expense with the same amount, category, day and note
(`POST /expenses` → a **new id**), clears `removed`, reloads, and sets `justAddedId`
so the restored row plays the usual `enter-row` entrance. The change log shows a
delete then an add ([audit-log](../data/audit-log.md)). A category deleted in the
meantime makes the restore fail with the server's sentence in the shell banner.

Walked 2026-11-24: totals 133k → 92k → 133k with the note kept; the line lasted
~4.9 s; keyboard delete put the focus on Hoàn tác and Enter restored.

## See also

- [expense-entry-form](expense-entry-form.md)
