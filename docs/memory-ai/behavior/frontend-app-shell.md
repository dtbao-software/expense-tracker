---
title: Frontend App Shell
category: behavior
order: 5
purpose: The state App.tsx owns, when it refetches, and the two shortcuts into the input form.
status: active
updated: 2026-11-24
source: src/App.tsx, src/components/Footer.tsx, src/components/ExpenseForm.tsx:51-73, src/components/Settings.tsx:60-82
confidence: confirmed
verified_at: 2026-11-24
keywords: View, reload, focusTick, selectDay, addMonths, previousTotal, Ctrl+N, Ctrl+Alt+N, EMPTY
---

# Frontend App Shell

> `App.tsx` owns the app-level state — two views, one month at a time, the category list — while `ExpenseForm` and `Settings` keep their own local state.

## State it owns

| State | Holds |
|---|---|
| `view` | `"calendar"` \| `"settings"` — no router, no URL |
| `year` / `month` | the month being shown |
| `selected` | the selected day key, `YYYY-MM-DD` |
| `categories` | the category list, loaded once on mount; `reloadCategories` is handed to `Settings` as `onCategoriesChanged` |
| `data` | the current `MonthData`, starting at the `EMPTY` sentinel |
| `previousTotal` | last month's total, for the delta line |
| `error` | one Vietnamese string, rendered with `role="alert"`; a successful `reload()` clears it |
| `focusTick` | a counter — bumping it focuses the amount field |

`TopBar` is defined inline in `App.tsx` and renders the two nav buttons that set
`view`. When `view === "settings"` the whole calendar side is replaced by
`<Settings>`; the error banner and `Footer` render in both. `Footer` is a static
copyright line with no props and no logic.

Not every child is controlled by props. `Calendar`, `MonthSummary` and `DayDetail`
are; `ExpenseForm` keeps its own form state (amount text, chosen category, note,
inline error, saving flag, the "saved" line, the remembered category, the Alt-held
flag) and reads `getSettings()` itself on mount for the remembered category; and
`Settings` keeps its own reminder, autostart, data-path, edit and notice state and
fetches those settings itself over IPC on mount. Both mount and unmount with the
view, so their local state resets when the user switches views.

## Reload

`reload()` fetches **two** months in parallel: the current one and, via
`addMonths(year, month, -1)`, the previous one. It sets `data` from the current
result and `previousTotal` from the previous month's `monthTotal` — that second
fetch exists purely to feed the "spending vs last month" line in `MonthSummary`.

It runs on mount and whenever `year` or `month` changes. Failures are caught and
funnelled through `api.errorText` into the `error` state.

## Two ways into the input form

Both switch to the calendar view and bump `focusTick`, but only the first one
moves the selection:

- the `open-input` message from the main process, subscribed with
  `api.onOpenInput(openInput)` — the effect returns that call directly, because it
  hands back its own unsubscribe (see
  [renderer-events](../interface/renderer-events.md)) — plus the one-shot
  `api.takePendingInput()` poll on mount. This path also **resets `selected` to
  today**, so a reminder always lands on today's entry;
- **Ctrl+N**, a `window` keydown listener (case-insensitive, preventDefault). It
  does **not** touch `selected`: the form keeps whatever day is selected, so an
  expense entered after Ctrl+N goes to that day, not necessarily today. It is no
  longer advertised: the form's hint line now shows `Enter` lưu · `Esc` đóng ·
  `Ctrl+Alt+N` mở từ mọi nơi, and since the amount field is focused on mount,
  Ctrl+N mostly matters after focus has moved elsewhere.

The system-wide **Ctrl+Alt+N** is not a renderer listener: the main process
registers it and runs `openInput()`, so it arrives here as the first path above —
`open-input`, selection reset to today. See
[tray-and-window-lifecycle](tray-and-window-lifecycle.md).

`focusTick` is a counter rather than a boolean so that repeating the same action
still triggers the effect.

## Crossing months by clicking a day

`selectDay(key)` parses the key; if its year/month differ from the current state it
calls `setYear`/`setMonth`, which cascades into `reload()`. So selecting a day that
belongs to an adjacent month navigates there rather than showing stale data.

## See also

- [calendar-month-view](calendar-month-view.md)
- [expense-entry-form](expense-entry-form.md)
- [settings-screen](settings-screen.md)
- [vietnamese-error-strings](../rule/vietnamese-error-strings.md)
