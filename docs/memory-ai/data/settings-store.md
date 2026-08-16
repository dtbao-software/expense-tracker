---
title: Settings Key/Value Store
category: data
order: 3
purpose: The keys the settings table actually holds, their formats and defaults.
status: active
updated: 2026-08-16
source: electron/reminder.js:7-14, electron/main.js:135-139, electron/db.js:330-370, src/components/Settings.tsx:72-103
confidence: confirmed
keywords: reminder_time, reminder_enabled, reminder_last_fired, ensureDefaults, setSetting
---

# Settings Key/Value Store

> Three string keys drive the whole reminder feature; the store itself is untyped and ungated, so the key strings are the contract.

## The keys

| Key | Format | Default | Written by |
|---|---|---|---|
| `reminder_time` | `"HH:MM"` | `"20:00"` | `ensureDefaults` at startup; the Settings screen via `setSetting` |
| `reminder_enabled` | `"1"` = on, anything else = off | `"1"` | same |
| `reminder_last_fired` | `"YYYY-MM-DD"` | *absent* | the scheduler when it fires; cleared to `""` by the Settings screen |

## How the defaults are seeded

`ensureDefaults()` runs once inside `app.whenReady()`, immediately after `db.open`
and **before** the window, the tray or the scheduler exist. It inserts a key only
when `db.setting(conn, KEY)` returns `null`, so it never overwrites a value the
user has chosen. `reminder_last_fired` gets no seed — it is simply absent until the
first fire, and the scheduler reads a missing value as an empty string, which can
never equal a real date and therefore reads as "never fired".

## The ungated write path

There is **no** reminder-specific setter channel. The renderer changes the reminder
by calling the generic `setSetting` with the literal key strings. Two consequences
a rebuild must keep in mind:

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
