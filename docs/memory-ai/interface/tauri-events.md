---
title: Backend Events and the Pending-Input Handshake
category: interface
order: 2
purpose: The one event the backend emits, and why it is delivered twice.
status: active
updated: 2026-08-15
source: src-tauri/src/reminder.rs:137-141, src/App.tsx:76-90
confidence: confirmed
keywords: open-input, take_pending_input, PendingInput, emit, listen
---

# Backend Events and the Pending-Input Handshake

> One event, `open-input`, plus a polled flag that covers the case where the event fires before the webview is listening.

## The event

| Name | Payload | Emitted by |
|---|---|---|
| `open-input` | `()` — none | `reminder::open_input()` |

`open_input` does three things in order: sets the `PendingInput` flag to `true`,
shows and focuses the window, then emits `open-input`. It has two callers — the
scheduler when it decides to fire, and the tray menu's "Nhập khoản chi" item. Both
go through the same path.

The frontend listens with `listen("open-input", …)`; the handler switches to the
calendar view, resets the selected day to today, and bumps `focusTick` so the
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
    W->>R: take_pending_input()  (once, on mount)
    R-->>W: true (and flag swapped to false)
```

`take_pending_input` is called exactly once when `App` mounts. Because it swaps
atomically, an event that *was* received plus the mount-time poll cannot open the
form twice — whichever arrives second sees `false`.

This is intentional dual delivery, not a redundancy to clean up.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md)
- [frontend-app-shell](../behavior/frontend-app-shell.md)
- [tauri-commands](tauri-commands.md)
