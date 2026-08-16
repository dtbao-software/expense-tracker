---
title: Main-to-Renderer Events and the Pending-Input Handshake
category: interface
order: 2
purpose: The one message the main process pushes, and why the same intent is delivered twice.
status: active
updated: 2026-08-16
source: electron/main.js:96-102, electron/preload.cjs:40-45, src/App.tsx:74-84
confidence: confirmed
keywords: open-input, take-pending-input, pendingInput, webContents.send, onOpenInput, ipcRenderer.on
---

# Main-to-Renderer Events and the Pending-Input Handshake

> One message, `open-input`, plus a polled flag that covers the case where the message is sent before the renderer is listening.

## The message

| Name | Payload | Sent by |
|---|---|---|
| `open-input` | none | `openInput()` in `electron/main.js` |

`openInput()` does three things in order: sets the module-level `pendingInput` flag
to `true`, shows and focuses the window, then
`win.webContents.send("open-input")`. It has two callers — the scheduler when it
decides to fire, and the tray menu's "Nhập khoản chi" item. Both go through the
same path.

The renderer subscribes with `api.onOpenInput(handler)`, which wraps
`ipcRenderer.on` in the preload and hands back the unsubscribe function. The
handler switches to the calendar view, resets the selected day to today, and bumps
`focusTick` so the amount field takes focus with a visual pulse.

## Why the flag exists as well

A message is lost if nothing is listening yet. That is not hypothetical here: on a
cold `--autostart` launch the reminder can fire while the renderer is still
booting, before React has mounted and attached the listener.

So the same intent is delivered two ways:

```mermaid
sequenceDiagram
    participant M as main.js
    participant R as renderer
    M->>M: pendingInput = true
    M-->>R: webContents.send("open-input")
    Note over R: listener may not exist yet — message lost
    R->>M: takePendingInput()  (once, on mount)
    M-->>R: true (and the flag is cleared)
```

`takePendingInput` is called exactly once when `App` mounts. Because the handler
reads and clears in the same synchronous step, a message that *was* received plus
the mount-time poll cannot open the form twice — whichever arrives second sees
`false`.

This is intentional dual delivery, not a redundancy to clean up.

🟡 One case is now looser than it was under Tauri: the flag was an
`AtomicBool::swap`, and is a plain read-then-write on a `let` binding. It stays
correct because the main process is single-threaded and the handler is
synchronous — but only for that reason.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md)
- [frontend-app-shell](../behavior/frontend-app-shell.md)
- [ipc-contract](ipc-contract.md)
