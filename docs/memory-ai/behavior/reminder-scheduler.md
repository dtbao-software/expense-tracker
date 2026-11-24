---
title: Reminder Scheduler
category: behavior
order: 2
purpose: The polling loop that decides whether to nag the user, and why it needs no lock.
status: active
updated: 2026-11-24
source: electron/main.js:159-203, electron/reminder.js:7-63, src/components/Settings.tsx:94-104
confidence: confirmed
verified_at: 2026-11-24
keywords: startScheduler, tick, shouldRemind, parseHhmm, POLL_MS, setInterval, reminder_last_fired, Notification
---

# Reminder Scheduler

> A `setInterval` ticks every 30 seconds; it fires at most once per calendar day, only if the day has no expense yet and the configured time has passed.

## What it does

`startScheduler()` calls `safeTick()` once **immediately, with no leading delay**,
then `setInterval(safeTick, POLL_MS)` at 30 s. The immediate first tick is
deliberate: it is what makes the app open the input form right away when you log
into Windows after the reminder time has already passed.

`safeTick` wraps `tick` in a `try/catch` that logs to `console.error` — a throwing
tick must not kill the interval.

Each `tick`, entirely synchronously:

1. Take `now = new Date()` and `today = dateKey(now)`.
2. Read `reminder_enabled`; if it is not exactly `"1"`, return.
3. Read `reminder_time` (default `"20:00"`) and `reminder_last_fired` (default `""`).
4. Compute `hasEntry = db.dayTotal(conn, today) > 0`.
5. Call `shouldRemind(...)`; if false, return.
6. Write today into `reminder_last_fired`.
7. Show an OS `Notification` (title "Quản lý chi tiêu", fixed Vietnamese body,
   `electron/icons/icon.png`), guarded by `Notification.isSupported()`.
8. Call `openInput()`.

## The decision function

```
shouldRemind(now: Date, reminderHhmm: string,
             hasEntryToday: boolean, lastFiredDate: string) -> boolean
```

It is pure, which is why it is the part with real test coverage.

| Condition | Result |
|---|---|
| `parseHhmm(reminderHhmm)` is `null` | `false` — a malformed time never fires |
| `hasEntryToday` | `false` — something was logged, nothing to nag about |
| `lastFiredDate` equals today | `false` — at most once per calendar day |
| otherwise | `now.getHours() * 60 + now.getMinutes() >= at` |

`parseHhmm` matches `/^(\d{1,2}):(\d{2})$/` against the trimmed string and rejects
an hour above 23 or a minute above 59; an empty string, a missing colon,
non-numeric parts, or an out-of-range value all yield `null`. A *previous* day's
stamp does not block today — only an exact match on today's date does.

Note the last row: once the time has passed, the condition stays true for the rest
of the day. It is `reminder_last_fired` alone that stops a second notification.

🟢 `parseHhmm` is marginally stricter than the Rust `parse_hhmm` it replaces: it
requires two digits for the minutes, so `"7:5"` is rejected where Rust accepted it
(the Rust version split on `:` and parsed each side as a number — checked in the
Tauri-era source in git history, `src-tauri/src/reminder.rs`). Nothing writes that
shape — the UI writes an `<input type="time">` value and `build-run-dev.py` writes
`"00:01"` — so this is a tightening, not a regression.

## No lock, and why that is correct now

The Rust version held two nested mutexes: a `FireLock` across the whole
read-decide-write section so two overlapping ticks could not both fire, and the
`Db` mutex released before any I/O so a notification could not deadlock against it.

Both are gone. `tick` runs to completion on the single main-process thread with no
`await` anywhere in it — `node:sqlite` is synchronous — so no second tick can
interleave between the decision at step 5 and the write at step 6. The interval
callback cannot re-enter itself.

**This is the invariant to protect.** Making `tick` async, or awaiting anything
between the read and the `putSetting`, re-opens the double-fire window that the
`FireLock` used to close, and there is no lock left to catch it.

## Edge cases

- **Missing or empty `reminder_last_fired`.** A missing row is read as an empty
  string, which never equals a date, so it reads as "never fired". The row is
  absent until the first fire — but it can also exist holding `""`, because the
  Settings screen writes an empty string to it every time the reminder time
  changes. Both read the same way.
- **Malformed `reminder_time`.** The reminder silently never fires. Nothing
  validates on write — see [settings-store](../data/settings-store.md).
- **Clock across midnight.** The date string is recomputed every tick, so the
  yesterday-stamp stops matching and the new day is eligible again.
- **Machine asleep past the reminder time.** The next tick after wake fires it, the
  same as the Rust version — the condition is "the time has passed", not "the time
  is now".

## See also

- [renderer-events](../interface/renderer-events.md) — how the fire reaches the UI
- [settings-store](../data/settings-store.md)
- [testing-conventions](../rule/testing-conventions.md)
