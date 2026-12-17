---
title: Settings Key/Value Store
category: data
order: 3
purpose: The per-account keys the server's settings table holds, their formats and read-time defaults, and the reminder marker that moved to the device.
status: active
updated: 2026-12-17
source: crates/expense-core/src/store.rs:23-25, crates/expense-core/src/store.rs:711-754, crates/expense-core/src/legacy.rs:13-15, src-tauri/src/reminder.rs:22-51, src-tauri/src/client.rs:20-30, src-tauri/src/client.rs:347-351, src/components/Settings.tsx:71-125, src/lib/quick-entry.ts:8, src/components/ExpenseForm.tsx:63-85, src/components/ExpenseForm.tsx:220-232
confidence: confirmed
verified_at: 2026-11-24
keywords: reminder_time, reminder_enabled, statement_reminder_enabled, statement_reminder_day, statement_reconciled, reminder_last_fired, last_category_id, LAST_CATEGORY_KEY, reminder_settings, KEY_TIME, KEY_ENABLED, DEFAULT_TIME, put_setting, SETTING_KEY_MAX, SETTING_VALUE_MAX, PUT /api/settings/{key}, DEVICE_SETTINGS, last_income_category_id, LAST_INCOME_CATEGORY_KEY
---

# Settings Key/Value Store

> Each account has an untyped string key/value map on the server; seven keys are in use, defaults are applied at read time, and the reminder's "already fired today" marker now lives on each machine instead.

## The account keys (server, `settings` table)

| Key | Format | Read-time default | Written by |
|---|---|---|---|
| `reminder_time` | `"HH:MM"` | `"20:00"` (`DEFAULT_TIME`) | Settings screen (desktop only) |
| `reminder_enabled` | `"1"` / `"0"` | on (anything but `"0"`) | Settings screen (desktop only) |
| `last_category_id` | decimal category id, e.g. `"4"` | absent → first category | entry form after each successful save |
| `last_income_category_id` | same | absent → first income category | entry form after saving an income |
| `statement_reminder_enabled` | `"1"` / `"0"` | on | Settings "Đối chiếu sao kê" (web and desktop) |
| `statement_reminder_day` | `"1"`..`"28"` | 1 (clamped, junk → 1) | same |
| `statement_reconciled` | `YYYY-MM` | absent | the strip's "Đã đối chiếu" — [statement-reminder](../behavior/statement-reminder.md) |

Written through `PUT /api/settings/{key}` with body `{ "value": "…" }`, read in bulk
through `GET /api/settings` (a JSON object). See [rest-api](../interface/rest-api.md).

## Limits on write

`put_setting` is an upsert (`ON CONFLICT(user_id, key) DO UPDATE`) and validates
only size: the key must be 1..=64 bytes (`SETTING_KEY_MAX`) → else *"Tên cài đặt
không hợp lệ."*; the value at most 1024 bytes (`SETTING_VALUE_MAX`) → else *"Giá
trị cài đặt quá dài."* There is no key allow-list and no format check, so a
malformed `reminder_time` is stored and only handled defensively when read
(`parse_hhmm` → `None` → never fires).

## Defaults are read-time, not seeded

v0.1.0 seeded `reminder_time` and `reminder_enabled` at startup
(`ensure_defaults`, removed). A new account now has **no settings rows**, and both
readers apply the same defaults:

- `reminder::reminder_settings(&Value)` (desktop scheduler): enabled unless the
  value is exactly `"0"`, time `"20:00"` when absent;
- `Settings.tsx`: the switch is on unless `reminder_enabled === "0"`, the time
  field starts at `"20:00"` and takes the stored value if present.

The v0.1.0 discrepancy (scheduler fired only on exactly `"1"`, the switch showed
on for anything but `"0"`) is **gone**: both now read "anything but `"0"` is on".

## `reminder_last_fired` moved to the device

It is no longer an account setting. The marker lives in the desktop app's
`client.json` as `reminderLastFired` (see [client-config](client-config.md)), so
each PC reminds once a day on its own. Consequences:

- The importer skips it: `legacy.rs` `DEVICE_SETTINGS = ["reminder_last_fired"]`
  stays behind when a v0.1.0 file is imported (see
  [legacy-import](../behavior/legacy-import.md)).
- Changing the reminder time clears it through the desktop command
  `reset_reminder_today` instead of writing `""` to the server.

## `last_category_id`

`last_income_category_id` (`LAST_INCOME_CATEGORY_KEY`) works the same for the Thu side,
kept apart so a salary never changes what the next expense defaults to.

Frontend-only: the constant is `LAST_CATEGORY_KEY` in `src/lib/quick-entry.ts`.
The entry form writes the saved expense's category id after every successful save
and swallows a failed write; on mount it reads `getSettings()` and uses the id only
if it parses as a positive integer and still names one of the account's categories.
Being on the server, the remembered category now follows the account across
devices. See [expense-entry-form](../behavior/expense-entry-form.md).

## Couplings

- The key strings are duplicated between `reminder.rs` (`KEY_TIME`,
  `KEY_ENABLED`), `Settings.tsx` (literals) and `build-run-dev.py --remind-now`
  (raw SQL). Nothing checks they agree.
- Settings are per account: two people on one server have separate reminder times.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md)
- [settings-screen](../behavior/settings-screen.md)
- [sqlite-schema](sqlite-schema.md)
