---
title: Frontend App Shell
category: behavior
order: 5
purpose: The state App.tsx owns, when it refetches, and the two shortcuts into the input form.
status: active
updated: 2026-08-16
source: src/App.tsx, src/components/Footer.tsx
confidence: confirmed
keywords: View, reload, focusTick, selectDay, addMonths, previousTotal, Ctrl+N, EMPTY
---

# Frontend App Shell

> `App.tsx` is the only stateful component: two views, one month at a time, and every child fully controlled by props.

## State it owns

| State | Holds |
|---|---|
| `view` | `"calendar"` \| `"settings"` — no router, no URL |
| `year` / `month` | the month being shown |
| `selected` | the selected day key, `YYYY-MM-DD` |
| `data` | the current `MonthData`, starting at the `EMPTY` sentinel |
| `previousTotal` | last month's total, for the delta line |
| `error` | one Vietnamese string, rendered with `role="alert"` |
| `focusTick` | a counter — bumping it focuses the amount field |

`TopBar` is defined inline in `App.tsx` and renders the two nav buttons that set
`view`. When `view === "settings"` the whole calendar side is replaced by
`<Settings>`; the error banner and `Footer` render in both. `Footer` is a static
copyright line with no props and no logic.

## Reload

`reload()` fetches **two** months in parallel: the current one and, via
`addMonths(year, month, -1)`, the previous one. It sets `data` from the current
result and `previousTotal` from the previous month's `monthTotal` — that second
fetch exists purely to feed the "spending vs last month" line in `MonthSummary`.

It runs on mount and whenever `year` or `month` changes. Failures are caught and
funnelled through `api.errorText` into the `error` state.

## Two ways into the input form

Both end the same way — switch to the calendar view, reset `selected` to today,
bump `focusTick`:

- the `open-input` message from the main process, subscribed with
  `api.onOpenInput(openInput)` — the effect returns that call directly, because it
  hands back its own unsubscribe (see
  [renderer-events](../interface/renderer-events.md)) — plus the one-shot
  `api.takePendingInput()` poll on mount;
- **Ctrl+N**, a `window` keydown listener (case-insensitive, preventDefault). The
  shortcut is advertised in the `ExpenseForm` footer.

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
