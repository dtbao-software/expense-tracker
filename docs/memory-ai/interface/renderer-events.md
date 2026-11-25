---
title: Backend Events and the Pending-Input Handshake
category: interface
order: 2
purpose: The two events the Rust side emits (open-input, auth-required), and why the input request is also delivered as a polled flag.
status: active
updated: 2026-11-24
source: src-tauri/src/reminder.rs:32-38, src-tauri/src/reminder.rs:145-151, src-tauri/src/reminder.rs:201-206, src-tauri/src/lib.rs:20-25, src-tauri/src/client.rs, src/lib/api.ts:51-63, src/lib/api.ts:209-231, src/App.tsx:63-79, src/App.tsx:147-158, src/main.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: auth-required, AUTH_REQUIRED_EVENT, onAuthRequired, open-input, open_input, PendingInput, AtomicBool, take_pending_input, emit, listen, onOpenInput, StrictMode
---

# Backend Events and the Pending-Input Handshake

> Two events: `open-input` (plus a polled flag that covers the case where it fires before the webview is listening) and, since 0.2.0, `auth-required` when the server session is gone.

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

## `auth-required`

| Name | Payload | Emitted by |
|---|---|---|
| `auth-required` | `()` | `client.rs` (`AUTH_REQUIRED_EVENT`): `api_request` or the reminder's `call_blocking` got a 401 (or there was no token) |

`api.onAuthRequired(handler)` registers the handler in a local set (fed by the
browser transport's 401s) and, on the desktop, also `listen("auth-required")`, so
a lost session noticed by the reminder thread — not by any call the page made —
still sends the UI back to sign-in. `App` subscribes once and sets the user to
`null` (see [frontend-app-shell](../behavior/frontend-app-shell.md)). The token has
already been dropped from `client.json` when the event fires.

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
