---
title: Settings Key/Value Store
category: data
order: 3
purpose: The keys the settings table actually holds, their formats and defaults.
status: active
updated: 2026-11-24
source: src-tauri/src/reminder.rs:18-22, src-tauri/src/reminder.rs:42-50, src-tauri/src/reminder.rs:109-113, src-tauri/src/db.rs:352-385, src/components/Settings.tsx:72-114, src/lib/quick-entry.ts:8, src/components/ExpenseForm.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: reminder_time, reminder_enabled, reminder_last_fired, last_category_id, LAST_CATEGORY_KEY, ensure_defaults, KEY_TIME, KEY_ENABLED, KEY_LAST_FIRED, set_setting
---

# Settings Key/Value Store

> Three string keys drive the reminder and one remembers the last-used category; the store itself is untyped and ungated, so the key strings are the contract.

## The keys

| Key | Format | Default | Written by |
|---|---|---|---|
| `reminder_time` | `"HH:MM"` | `"20:00"` (`DEFAULT_TIME`) | `ensure_defaults` at startup; the Settings screen via `setSetting` |
| `reminder_enabled` | `"1"` / `"0"` as written; see the two readings below | `"1"` | same |
| `reminder_last_fired` | `"YYYY-MM-DD"` | *absent* | the scheduler when it fires; cleared to `""` by the Settings screen |
| `last_category_id` | a category id as a decimal string, e.g. `"4"` | *absent* | the entry form via `setSetting`, after each successful save |

The first three are `KEY_TIME`, `KEY_ENABLED`, `KEY_LAST_FIRED` in
`src-tauri/src/reminder.rs`.

## `last_category_id`

Written only by the frontend — Rust never reads or seeds it. The constant is
`LAST_CATEGORY_KEY` in `src/lib/quick-entry.ts`; the entry form writes the saved
expense's category id after every successful save and ignores a failed write. The
key is absent until the first save. On load the form reads it through
`getSettings()` and ignores it unless it parses as a positive integer **and** names
a category that still exists — a deleted category falls back to the first one in
the list (`defaultCategoryId`). See
[expense-entry-form](../behavior/expense-entry-form.md). Deleting a category does
not clear the key; the stale id is simply never matched.

## How the defaults are seeded

`reminder::ensure_defaults` runs once in `lib.rs` `run()`, immediately after
`db::open` and **before** the Tauri builder, the tray or the scheduler exist. It
inserts a key only when `db::setting` returns `None`, so it never overwrites a value
the user has chosen. `reminder_last_fired` gets no seed — it is absent until the
first fire, and the scheduler reads a missing value as an empty string, which can
never equal a real date and therefore reads as "never fired".

## `reminder_enabled` is read two different ways

The Settings screen only ever writes `"1"` or `"0"`, but the two readers disagree
on anything else:

- the scheduler fires only when the value is exactly `"1"` (`as_deref() != Some("1")`
  returns early) — anything else is off;
- the Settings screen shows the switch **on** for anything that is not `"0"`.

For a value such as `""` or `"true"` (never written by the app itself) the switch
reads on while the reminder never fires.

## The ungated write path

There is **no** reminder-specific setter command. The frontend changes the reminder
(and records `last_category_id`) by calling the generic `set_setting` with the
literal key strings. Two consequences a rebuild must keep in mind:

- The key strings are duplicated between `reminder.rs` (as consts) and
  `Settings.tsx` (as string literals). Nothing checks they agree.
- Nothing validates on write. A malformed `reminder_time` is accepted into the
  table and only handled defensively at read time, where `parse_hhmm` returning
  `None` means the reminder silently never fires. See
  [reminder-scheduler](../behavior/reminder-scheduler.md).

When the user changes the reminder time, the Settings screen also clears
`reminder_last_fired` so the new time can still fire the same day — otherwise
today's already-written stamp would suppress it.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md) — how these keys are read
- [settings-screen](../behavior/settings-screen.md) — how they are written
- [ipc-contract](../interface/ipc-contract.md)
