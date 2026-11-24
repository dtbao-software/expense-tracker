---
title: Main-to-Renderer Events and the Pending-Input Handshake
category: interface
order: 2
purpose: The one message the main process pushes, and why the same intent is delivered twice.
status: active
updated: 2026-11-24
source: electron/main.js:118-123, electron/main.js:241-245, electron/preload.cjs:40-45, src/App.tsx:75-86, src/main.tsx:7
confidence: confirmed
verified_at: 2026-11-24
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
    R->>M: takePendingInput()  (on mount)
    M-->>R: true (and the flag is cleared)
```

The two paths are not symmetric:

- **Only `take-pending-input` clears the flag.** Its handler reads and resets
  `pendingInput` in one synchronous step. The `open-input` listener in `App.tsx`
  opens the form directly and never touches the flag.
- **So a live delivery leaves the flag latched.** When the window is already up,
  the message opens the form and `pendingInput` stays `true`. Nothing polls again
  until `App` mounts again — a renderer reload, for instance — and that mount
  reads `true` and opens the form a second time for a reminder already handled.
- **The poll runs once per mount, not once per process.** `src/main.tsx` wraps
  `App` in `<React.StrictMode>`, so in a dev run the effect runs twice on the first
  mount: the first poll clears the flag and the second sees `false`. A packaged
  build polls once.

A repeated open is harmless in practice — the handler only switches to the
calendar, selects today and pulses the amount field — but "the flag and the
message can never both fire" is not a guarantee the code makes.

This is intentional dual delivery, not a redundancy to clean up.

⚠️ One case is now looser than it was under Tauri: the flag was an
`AtomicBool::swap`, and is a plain read-then-write on a `let` binding. It stays
correct because the main process is single-threaded and the handler is
synchronous — but only for that reason.

## See also

- [reminder-scheduler](../behavior/reminder-scheduler.md)
- [frontend-app-shell](../behavior/frontend-app-shell.md)
- [ipc-contract](ipc-contract.md)
