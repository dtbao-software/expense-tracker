---
title: Frontend App Shell
category: behavior
order: 5
purpose: The sign-in gate, the state the Shell owns, the header and layout (desktop and phone), when it refetches, and the two shortcuts into the input form.
status: active
updated: 2026-11-24
source: src/App.tsx, src/index.css, src/lib/api.ts, src/components/Login.tsx, src/components/Footer.tsx, src/components/ExpenseForm.tsx, src/components/Settings.tsx, src/components/ui/tabs.tsx, src-tauri/tauri.conf.json
confidence: confirmed
verified_at: 2026-11-24
keywords: App, Shell, currentUser, onAuthRequired, key user.id, visibilitychange, focus reload, 900px, View, VIEWS, showView, reload, focusTick, selectDay, goToMonth, direction, justAddedId, addMonths, previousTotal, MonthNav, Tabs, segmented control, Ctrl+N, Ctrl+Alt+N, EMPTY
---

# Frontend App Shell

> `App` first resolves who is signed in and shows `Login` or the `Shell`; the `Shell` owns the app-level state — two views, one month at a time, the category list — while `ExpenseForm` and `Settings` keep their own local state.

## The sign-in gate (`App`)

`App` holds `user: User | null | undefined`. On mount it calls `api.currentUser()`
(desktop: the stored session from `connection_info`; web: `GET /api/auth/me`, 401 →
`null`; any error → `null`) and subscribes `api.onAuthRequired(() => setUser(null))`.

- `undefined` (still checking) → renders nothing, to avoid flashing the login form;
- `null` → `<Login onLoggedIn={setUser} />` (see
  [sign-in-and-accounts-ui](sign-in-and-accounts-ui.md));
- a user → `<Shell key={user.id} …>` — **keyed by account**, so signing in as
  someone else remounts everything and never shows the previous account's state.

Any 401 later (session expired, password changed elsewhere, admin reset) returns to
`Login`; sign-out from Settings calls `onLoggedOut`.

## State it owns

| State | Holds |
|---|---|
| `view` | `"calendar"` \| `"settings"` — no router, no URL |
| `year` / `month` | the month being shown |
| `selected` | the selected day key, `YYYY-MM-DD` |
| `categories` | the category list, loaded on mount and on window focus; `reloadCategories` is handed to `Settings` as `onCategoriesChanged` |
| `data` | the current `MonthData`, starting at the `EMPTY` sentinel |
| `previousTotal` | last month's total, for the delta line |
| `error` | one Vietnamese string, rendered with `role="alert"`; a successful `reload()` clears it |
| `focusTick` | a counter — bumping it focuses the amount field |
| `direction` | `-1 \| 0 \| 1`: which way the last month change went, so the grid slides in from that side; reset to 0 whenever a view is entered (`showView`) |
| `justAddedId` | id returned by `addExpense`, set after the refetch; `DayDetail` animates that row in once. Cleared after 1.6 s (`JUST_ADDED_MS`) |

## Header and layout

The whole screen is one kit `Tabs` (Radix) controlled by `view`. One header row:
on the left `MonthNav` (month title + `‹ Hôm nay ›`, see
[calendar-month-view](calendar-month-view.md)) or the heading "Cài đặt"; on the
right the segmented `TabsList` ("Lịch chi tiêu" | "Cài đặt"), whose thumb index is
`VIEWS.indexOf(view)`. Arrow keys move between the two tabs. There is no in-app
app title any more: the window's title bar already carries "Quản lý chi tiêu".

The error banner is a kit `Alert` under the header, in both views. Each view is a
`TabsContent` with `tabIndex={-1}` (Radix would otherwise add the panel itself as
a Tab stop). From 900 px the calendar view is a two-column grid,
`minmax(0,1fr) | minmax(340px,380px)` — the desktop window never gets narrower
(`minWidth` 960). **Below 900 px only a phone browser remains**: one column with the
entry form and day list first (`order-1`) and the calendar card after, and
`index.css` lets the body scroll (`overflow: auto`, `#root` height auto) instead of
the fixed-height, never-scrolling desktop layout. Left: one card holding
`MonthSummary` and `Calendar`. Right: an `aside` with `ExpenseForm` above
`DayDetail`, rows `auto | minmax(11rem,1fr)`. On a short window the list keeps
11rem and the whole aside scrolls (`overflow-y-auto`, with a negative-margin +
padding pair so card shadows are not clipped). Measured on 2026-11-24: at the
default content size (1166×761) the aside does not scroll and the list card is
183px; at the minimum (944×601) the list is 176px and the aside scrolls 153px.

`Footer` (the copyright line) now renders only at the bottom of the Settings
view, not under the entry screen.

Not every child is controlled by props. `Calendar`, `MonthSummary` and `DayDetail`
are; `ExpenseForm` keeps its own form state (amount text, chosen category, note,
inline error, saving flag, the "saved" line, the remembered category, the Alt-held
flag) and reads `getSettings()` itself on mount for the remembered category; and
`Settings` keeps its own reminder, autostart, edit and notice state and
fetches those settings itself through `api.ts` on mount. Both mount and unmount with the
view, so their local state resets when the user switches views.

## Reload

`reload()` fetches **two** months in parallel: the current one and, via
`addMonths(year, month, -1)`, the previous one. It sets `data` from the current
result and `previousTotal` from the previous month's `monthTotal` — that second
fetch exists purely to feed the "spending vs last month" line in `MonthSummary`.

It runs on mount and whenever `year` or `month` changes. Failures are caught and
funnelled through `api.errorText` into the `error` state.

**Reload on return.** The same account is edited from other places (web, phone,
another PC), so a `window` `focus` or a `visibilitychange` to visible re-runs
`reload()` and refetches the categories (category errors ignored). There is no
polling or push; a window left in front does not update by itself.

## Two ways into the input form

Both switch to the calendar view through `showView("calendar")` (which also
resets `direction`) and bump `focusTick`, but only the first one moves the
selection:

- the `open-input` event from Rust, subscribed with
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

The system-wide **Ctrl+Alt+N** is not a frontend listener: `lib.rs` registers it
and runs `reminder::open_input`, so it arrives here as the first path above —
`open-input`, selection reset to today. See
[tray-and-window-lifecycle](tray-and-window-lifecycle.md).

`focusTick` is a counter rather than a boolean so that repeating the same action
still triggers the effect.

## Crossing months by clicking a day

`selectDay(key)` parses the key and calls `goToMonth(y, m)`, which does nothing for
the month already shown and otherwise sets `direction` and calls
`setYear`/`setMonth`, cascading into `reload()`. So selecting a day that belongs to
an adjacent month navigates there (with the slide) rather than showing stale data.
`shiftMonth` and `goToday` go through `goToMonth` too.

## After a save

`saveExpense` awaits `addExpense` (which returns the new id), then `reload()`, then
sets `justAddedId`, so the row exists before it is asked to animate.

## See also

- [calendar-month-view](calendar-month-view.md)
- [expense-entry-form](expense-entry-form.md)
- [settings-screen](settings-screen.md)
- [vietnamese-error-strings](../rule/vietnamese-error-strings.md)
