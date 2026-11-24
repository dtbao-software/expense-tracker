---
title: Settings Key/Value Store
category: data
order: 3
purpose: The keys the settings table actually holds, their formats and defaults.
status: active
updated: 2026-11-24
source: electron/reminder.js:7-14, electron/main.js:159-163, electron/main.js:174, electron/db.js:366-411, src/components/Settings.tsx:72-114, src/lib/quick-entry.ts:8, src/components/ExpenseForm.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: reminder_time, reminder_enabled, reminder_last_fired, last_category_id, LAST_CATEGORY_KEY, ensureDefaults, setSetting
---

# Settings Key/Value Store

> Three string keys drive the reminder and one remembers the last-used category; the store itself is untyped and ungated, so the key strings are the contract.

## The keys

| Key | Format | Default | Written by |
|---|---|---|---|
| `reminder_time` | `"HH:MM"` | `"20:00"` | `ensureDefaults` at startup; the Settings screen via `setSetting` |
| `reminder_enabled` | `"1"` / `"0"` as written; see the two readings below | `"1"` | same |
| `reminder_last_fired` | `"YYYY-MM-DD"` | *absent* | the scheduler when it fires; cleared to `""` by the Settings screen |
| `last_category_id` | a category id as a decimal string, e.g. `"4"` | *absent* | the entry form via `setSetting`, after each successful save |

## `last_category_id`

Written only by the renderer — the main process never reads or seeds it. The
constant is `LAST_CATEGORY_KEY` in `src/lib/quick-entry.ts`; the entry form writes
the saved expense's category id after every successful save and ignores a failed
write. The key is absent until the first save. On load the form reads it through
`getSettings()` and ignores it unless it parses as a positive integer **and** names
a category that still exists — a deleted category falls back to the first one in
the list (`defaultCategoryId`). See
[expense-entry-form](../behavior/expense-entry-form.md). Deleting a category does
not clear the key; the stale id is simply never matched.

## How the defaults are seeded

`ensureDefaults()` runs once inside `app.whenReady()`, immediately after `db.open`
and **before** the window, the tray or the scheduler exist. It inserts a key only
when `db.setting(conn, KEY)` returns `null`, so it never overwrites a value the
user has chosen. `reminder_last_fired` gets no seed — it is simply absent until the
first fire, and the scheduler reads a missing value as an empty string, which can
never equal a real date and therefore reads as "never fired".

## `reminder_enabled` is read two different ways

The Settings screen only ever writes `"1"` or `"0"`, but the two readers disagree
on anything else:

- the scheduler fires only when the value is exactly `"1"` — anything else is off;
- the Settings screen shows the switch **on** for anything that is not `"0"`.

For a value such as `""` or `"true"` (never written by the app itself) the switch
reads on while the reminder never fires.

## The ungated write path

There is **no** reminder-specific setter channel. The renderer changes the reminder
(and records `last_category_id`) by calling the generic `setSetting` with the
literal key strings. Two consequences a rebuild must keep in mind:

- The exact key strings are duplicated between `electron/reminder.js` (as exported
  consts) and `Settings.tsx` (as string literals). Nothing checks they agree.
- Nothing validates on write. A malformed `reminder_time` is accepted into the
  table and only handled defensively at read time, where `parseHhmm` returning
  `null` means the reminder silently never fires. See
  [reminder-scheduler](../behavior/reminder-scheduler.md).

When the user changes the reminder time, the Settings screen also clears
`reminder_last_fired` so the new time can still fire the same day — otherwise
today's already-written stamp would suppress it.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md) — how these keys are read
- [settings-screen](../behavior/settings-screen.md) — how they are written
- [ipc-contract](../interface/ipc-contract.md)
