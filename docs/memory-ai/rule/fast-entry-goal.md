---
title: Fast, Clean Expense Entry
category: rule
order: 0
purpose: The product goal every change is judged against - logging an expense must be fast, keyboard-only and uncluttered.
status: active
updated: 2026-11-24
source: conversation, src/components/ExpenseForm.tsx, src/lib/quick-entry.ts, src-tauri/src/lib.rs:6-31, src-tauri/src/lib.rs:65-74, src-tauri/src/reminder.rs:208-216
confidence: confirmed
verified_at: 2026-11-24
keywords: product goal, input time, fast entry, keyboard-first, quick capture, clean UI, Ctrl+Alt+N
---

# Fast, Clean Expense Entry

> The app exists to collect expenses; the time it takes to log one is the metric that matters most, and the entry screen stays clean so that time stays low.

Decided by the project owner on 2026-11-24: "an app to collect expenses — goal fast
and clean, goal optimise input time".

## The standard path

Logging a typical expense — today, a category used before — must need **no
pointer at all**:

1. a shortcut brings the entry form up with the caret already in the amount field,
   from anywhere in Windows;
2. the amount is typed in its short form (`50k`, `2tr`);
3. Enter saves;
4. Esc puts the window away.

Budget: a 50.000 ₫ expense in the remembered category is **one chord plus five
keys** (`Ctrl+Alt+N`, `5`, `0`, `k`, `Enter`, then `Esc`). A change that adds a key,
a click or a wait to this path needs a reason that outweighs the cost.

## Principles

- **Default everything.** The date defaults to the selected day (today on open),
  the category to the last one used, the note to empty. Only the amount is
  required.
- **Every entry control is reachable from the keyboard** in one step: Tab moves
  amount → category group → date → note → save; arrows move inside the category
  group; `Alt+1…9` picks a category from anywhere on the calendar view.
- **No confirmation dialogs on the entry path.** Mistakes are cheap to undo (delete
  from the day list, and a deleted row offers *Hoàn tác* for 5 s —
  [day-list-undo](../behavior/day-list-undo.md)); a dialog is not.
- **Feedback is immediate and near the cause.** A save shows what was saved right
  under the save button, in the hint line's slot so nothing moves, and clears
  itself after 3 s; errors appear just above the button, in Vietnamese.
- **Clean means every element earns its place.** Hints are short muted text beside
  the labels and one line under the button, shortcut badges appear only while Alt
  alone is held, and nothing decorative competes with the
  amount field. Removing an element is preferred to adding one.

## Where it is implemented

The decision is the owner's (source `conversation`); the code that meets it, as of
2026-11-24:

- `src/components/ExpenseForm.tsx` — focus on open, `k`/`tr` suffixes, the
  category radiogroup and `Alt+1…9`, the remembered category, the saved line, Esc.
- `src/lib/quick-entry.ts` — the pure decisions behind those, unit-tested.
- `src-tauri/src/lib.rs` — the system-wide `ctrl+alt+n` registration
  (`register_quick_entry`); `src-tauri/src/reminder.rs` — the `hide_window`
  command Esc uses.

The standard path was walked end to end on 2026-11-24 against a `tauri dev` run
(and before that against the Electron build): Esc to the tray, a real OS-level
Ctrl+Alt+N from the hidden state, `50k`, Enter; see
[expense-entry-form](../behavior/expense-entry-form.md) and
[tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md).

## How to apply it

Before merging a change to the entry form, the window lifecycle or the calendar
view, walk the standard path with the keyboard only and count the keys. If the
count grew, or a step now needs the pointer, the change must say why.

UI work still loads the design skills — see [ui-design-skills](ui-design-skills.md);
this goal decides between their suggestions when they conflict.

## See also

- [expense-entry-form](../behavior/expense-entry-form.md)
- [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md)
- [ui-conventions](ui-conventions.md)
