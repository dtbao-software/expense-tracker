---
title: Reminder Scheduler
category: behavior
order: 2
purpose: The polling thread that decides whether to nag the user, and the two locks that keep it from double-firing.
status: active
updated: 2026-11-24
source: src-tauri/src/reminder.rs:18-133, src-tauri/src/reminder.rs:228-286, src/components/Settings.tsx:94-104
confidence: confirmed
verified_at: 2026-11-24
keywords: spawn, tick, should_remind, parse_hhmm, POLL, FireLock, Db mutex, reminder_last_fired, notification, open_input
---

# Reminder Scheduler

> A detached thread ticks every 30 seconds; it fires at most once per calendar day, only if the day has no expense yet and the configured time has passed.

## What it does

`spawn(app)` starts a detached OS thread running forever: call `tick`, print any
error to stderr (`reminder tick failed: …`), sleep `POLL` (30 s). The first tick
runs **immediately, with no leading sleep** — deliberate: it is what makes the app
open the input form right away when you log into Windows after the reminder time
has already passed.

Each `tick`:

1. Take today's date from `Local::now().naive_local()`, formatted `%Y-%m-%d`.
2. Lock `FireLock` for the whole read-decide-write section.
3. In a **nested scope**, lock `Db` and:
   - read `reminder_enabled`; if it is not exactly `"1"`, return early;
   - read `reminder_time` (default `"20:00"`) and `reminder_last_fired` (default
     `""`);
   - compute `has_entry = day_total(conn, today)? > 0`;
   - call `should_remind(...)`; if true, write today into `reminder_last_fired`
     *before* releasing the database lock.
4. Drop the database guard.
5. If it decided to fire: show an OS notification (title "Quản lý chi tiêu", body
   "Hôm nay bạn chưa ghi khoản chi nào. Nhập ngay nhé!") and call
   `open_input(app)`. The notification result is ignored.

## The decision function

```
should_remind(now: NaiveDateTime, reminder_hhmm: &str,
              has_entry_today: bool, last_fired_date: &str) -> bool
```

It is pure, which is why it is the part with real test coverage (six tests).

| Condition | Result |
|---|---|
| `reminder_hhmm` fails to parse | `false` — a malformed time never fires |
| `has_entry_today` | `false` — something was logged, nothing to nag about |
| `last_fired_date` equals today | `false` — at most once per calendar day |
| otherwise | `now.time() >= at` |

`parse_hhmm` trims, splits once on `:`, parses both halves and builds a `NaiveTime`
with seconds 0; an empty string, a missing colon, an empty half, non-numeric parts,
or an out-of-range hour/minute (`25:00`, `20:61`) all yield `None`. Single-digit
parts are accepted (`"7:5"` parses), and surrounding spaces are trimmed. A
*previous* day's stamp does not block today — only an exact match on today's date
does.

Once the time has passed, the time condition stays true for the rest of the day;
`reminder_last_fired` alone stops a second notification.

## Locking discipline

Two locks, deliberately nested in this order and no other:

- **`FireLock` (a `Mutex<()>`, no data)** is held across the entire decide phase, so
  two overlapping ticks can never both conclude "fire".
- **The `Db` mutex** is held only inside the nested block, and is released before
  any I/O. The source comment states the rule outright: notifications and window
  calls must not run while the database mutex is held.

The commands lock the same `Db` mutex from other threads, which is why the order
matters. Breaking it is how this app would deadlock.

## Edge cases

- **Missing `reminder_last_fired`.** Read as an empty string, which never equals a
  date, so it reads as "never fired". The Settings screen also writes `""` when the
  reminder time changes, so the key can exist and be empty without ever having
  fired — same reading, same effect.
- **Malformed `reminder_time`.** The reminder silently never fires. Nothing
  validates on write — see [settings-store](../data/settings-store.md).
- **Clock across midnight.** The date string is recomputed every tick, so the
  yesterday-stamp stops matching and the new day is eligible again.

## See also

- [renderer-events](../interface/renderer-events.md) — how the fire reaches the UI
- [settings-store](../data/settings-store.md)
- [testing-conventions](../rule/testing-conventions.md)
