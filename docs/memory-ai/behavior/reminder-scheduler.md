---
title: Reminder Scheduler
category: behavior
order: 2
purpose: The desktop polling thread that asks the server whether anything was logged today and decides whether to nag the user, at most once per day per machine.
status: active
updated: 2026-11-24
source: src-tauri/src/reminder.rs:1-143, src-tauri/src/reminder.rs:238-311, src-tauri/src/client.rs, src/components/Settings.tsx:96-125
confidence: confirmed
verified_at: 2026-11-24
keywords: spawn, tick, should_remind, parse_hhmm, reminder_settings, POLL, FireLock, server_error, call_blocking, reminderLastFired, reset_reminder_today, /api/settings, /api/days/{date}/total, notification, open_input
---

# Reminder Scheduler

> A detached desktop thread ticks every 30 seconds; while signed in it reads the account's reminder settings from the server and, once the time has passed, asks the server for today's total; it fires at most once per calendar day per machine.

The reminder exists only in the desktop app; the web app has none.

## What it does

`spawn(app)` starts a detached OS thread: `tick`, print a non-empty error to stderr
(`reminder tick failed: …`), sleep `POLL` (30 s). The first tick runs immediately —
what makes a login after the reminder time open the form right away.

Each `tick`:

1. No token in `client.json` → return (signed out is not an error).
2. Today = `Local::now().naive_local()` formatted `%Y-%m-%d` (the PC's clock).
3. Lock `FireLock` for the whole read-decide-write section.
4. `GET /api/settings` via `client::call_blocking`; `reminder_settings(&json)` →
   `(enabled, time)`: enabled unless `reminder_enabled == "0"`, time default
   `"20:00"`. See [settings-store](../data/settings-store.md).
5. `last` = `client.json` `reminderLastFired`.
6. If disabled, or `should_remind(now, time, false, last)` is already false (time
   not reached, already fired today, malformed time) → return **without** a second
   request.
7. `GET /api/days/{today}/total` → `total`; `fire = should_remind(now, time,
   total > 0, last)`.
8. If firing: write `reminderLastFired = today` (through `Client::update`) **before**
   showing anything; then an OS notification ("Quản lý chi tiêu" / "Hôm nay bạn chưa
   ghi khoản chi nào. Nhập ngay nhé!", result ignored) and `open_input(app)`.

Errors: `server_error` turns `CallError::Unauthorized` into an empty string (silent;
`call_blocking` has already emitted `auth-required`) and keeps other messages
(unreachable server, 5xx) for the stderr line. A failed tick simply retries 30 s
later.

## The decision function

```
should_remind(now: NaiveDateTime, reminder_hhmm: &str,
              has_entry_today: bool, last_fired_date: &str) -> bool
```

| Condition | Result |
|---|---|
| `reminder_hhmm` fails to parse | `false` |
| `has_entry_today` | `false` |
| `last_fired_date` equals today | `false` |
| otherwise | `now.time() >= at` |

`parse_hhmm` trims, splits once on `:`, accepts single digits (`"7:5"`), rejects
out-of-range values. A previous day's stamp never blocks today.

## Per machine, per account

- The marker is per machine (`client.json`), not per account: two PCs signed in to
  the same account each remind once. The importer deliberately does not bring the
  v0.1.0 marker over.
- Settings and today's total are per account (server), so an expense logged on the
  phone or web suppresses the desktop reminder.
- Signing in as a different account on the same PC keeps the marker: if account A's
  reminder fired today, account B on that PC is not reminded until tomorrow. 🟡
  Inferred from the code; not tested.

## Locking

`FireLock` (a `Mutex<()>`) serialises the decide phase so two overlapping ticks
cannot both fire. There is no database mutex any more; `client.json` updates take
`Client`'s own config mutex briefly. Notification and window calls run after the
marker is written.

## Changing the reminder

The Settings screen writes `reminder_time` / `reminder_enabled` to the server, and on
a time change also calls `reset_reminder_today` so the new time can fire today even
if the old one already did. See [settings-screen](settings-screen.md).

## Tests

`reminder.rs` (7): the `should_remind` truth table, malformed times, `parse_hhmm`
bounds, and `a_new_account_reminds_at_eight_and_only_0_turns_it_off`. The tick
itself (HTTP, notification) is not unit-tested; `build-run-dev.py --remind-now`
makes it fire by hand.

## See also

- [renderer-events](../interface/renderer-events.md) — how the fire reaches the UI
- [desktop-server-connection](desktop-server-connection.md)
- [testing-conventions](../rule/testing-conventions.md)
