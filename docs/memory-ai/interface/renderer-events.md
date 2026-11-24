---
title: Backend Events and the Pending-Input Handshake
category: interface
order: 2
purpose: The one event the Rust side emits, and why the same intent is also delivered as a polled flag.
status: active
updated: 2026-11-24
source: src-tauri/src/reminder.rs:29-35, src-tauri/src/reminder.rs:135-141, src-tauri/src/reminder.rs:191-196, src-tauri/src/lib.rs:23-26, src/lib/api.ts:74-83, src/App.tsx:75-86, src/main.tsx:7
confidence: confirmed
verified_at: 2026-11-24
keywords: open-input, open_input, PendingInput, AtomicBool, take_pending_input, emit, listen, onOpenInput, StrictMode
---

# Backend Events and the Pending-Input Handshake

> One event, `open-input`, plus a polled flag that covers the case where the event fires before the webview is listening.

## The event

| Name | Payload | Emitted by |
|---|---|---|
| `open-input` | `()` — none | `reminder::open_input()` |

`open_input` does three things in order: sets the `PendingInput` flag (an
`AtomicBool`, managed state) to `true`, shows and focuses the window
(`show_window`: unminimize, show, set focus), then `app.emit("open-input", ())`.
It has three callers, all going through the same path:

- the scheduler, when it decides to fire;
- the tray menu's "Nhập khoản chi" item;
- the global shortcut `Ctrl+Alt+N`, on its Pressed state (see
  [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md)).

A second launch of the exe (single-instance plugin) and a left click on the tray
call `show_window` only — they raise the window without asking for the form.

The frontend subscribes with `api.onOpenInput(handler)`, which wraps
`listen("open-input", …)` and returns a synchronous unsubscribe function that
awaits the `listen` promise before unlistening. The handler in `App.tsx` switches
to the calendar view, resets the selected day to today, and bumps `focusTick` so the
amount field takes focus with a visual pulse.

## Why the flag exists as well

An event is lost if nothing is listening yet. That is not hypothetical here: on a
cold `--autostart` launch the reminder can fire while the webview is still booting,
before React has mounted and attached the listener.

So the same intent is delivered two ways:

```mermaid
sequenceDiagram
    participant R as reminder.rs
    participant W as webview
    R->>R: PendingInput = true
    R-->>W: emit "open-input"
    Note over W: listener may not exist yet — event lost
    W->>R: take_pending_input()  (on mount)
    R-->>W: true (flag swapped to false)
```

The two paths are not symmetric:

- **Only `take_pending_input` clears the flag.** It is an atomic
  `swap(false)` returning the previous value. The `open-input` listener opens the
  form directly and never touches the flag.
- **So a live delivery leaves the flag latched.** When the window is already up,
  the event opens the form and `PendingInput` stays `true`. Nothing polls again
  until `App` mounts again — a page reload, for instance — and that mount reads
  `true` and opens the form a second time for a request already handled.
- **The poll runs once per mount, not once per process.** `src/main.tsx` wraps
  `App` in `<React.StrictMode>`, so in a dev run the effect runs twice on the first
  mount: the first poll clears the flag and the second sees `false`. A release
  build polls once.

A repeated open is harmless — the handler only switches to the calendar, selects
today and pulses the amount field — but "the flag and the event can never both
fire" is not a guarantee the code makes. This is intentional dual delivery, not a
redundancy to clean up.

Thread safety: the scheduler runs on its own thread and the shortcut handler and
commands on others, so the flag must be atomic — it is (`AtomicBool`,
`Ordering::SeqCst`).

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md)
- [frontend-app-shell](../behavior/frontend-app-shell.md)
- [ipc-contract](ipc-contract.md)
