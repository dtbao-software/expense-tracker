---
title: Settings Key/Value Store
category: data
order: 3
purpose: The keys the settings table actually holds, their formats and defaults.
status: active
updated: 2026-08-15
source: src-tauri/src/reminder.rs:18-50, src-tauri/src/db.rs:345-378, src/components/Settings.tsx:76-105
confidence: confirmed
keywords: reminder_time, reminder_enabled, reminder_last_fired, ensure_defaults, set_setting
---

# Settings Key/Value Store

> Three string keys drive the whole reminder feature; the store itself is untyped and ungated, so the key strings are the contract.

## The keys

| Key | Format | Default | Written by |
|---|---|---|---|
| `reminder_time` | `"HH:MM"` | `"20:00"` | `ensure_defaults` at startup; the Settings screen via `set_setting` |
| `reminder_enabled` | `"1"` = on, anything else = off | `"1"` | same |
| `reminder_last_fired` | `"YYYY-MM-DD"` | *absent* | the scheduler when it fires; cleared to `""` by the Settings screen |

## How the defaults are seeded

`ensure_defaults(conn)` runs once at startup, **before** any plugin is registered.
It inserts a key only when `setting(conn, KEY)` returns `None`, so it never
overwrites a value the user has chosen. `reminder_last_fired` gets no seed — it is
simply absent until the first fire, and the scheduler reads a missing value as an
empty string, which can never equal a real date and therefore reads as "never
fired".

## The ungated write path

There is **no** reminder-specific setter command. The frontend changes the reminder
by calling the generic `set_setting` with the literal key strings. Two consequences
a rebuild must keep in mind:

- The exact key strings are duplicated between `reminder.rs` (as consts) and
  `Settings.tsx` (as string literals). Nothing checks they agree.
- Nothing validates on write. A malformed `reminder_time` is accepted into the
  table and only handled defensively at read time, where `parse_hhmm` failing means
  the reminder silently never fires. See
  [reminder-scheduler](../behavior/reminder-scheduler.md).

When the user changes the reminder time, the Settings screen also clears
`reminder_last_fired` so the new time can still fire the same day — otherwise
today's already-written stamp would suppress it.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md) — how these keys are read
- [settings-screen](../behavior/settings-screen.md) — how they are written
- [tauri-commands](../interface/tauri-commands.md)
