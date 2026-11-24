---
title: Tray and Window Lifecycle
category: behavior
order: 3
purpose: How the app lives in the tray, what the X button really does, and who can raise the window.
status: active
updated: 2026-11-24
source: electron/main.js:38-40, electron/main.js:75-144, electron/main.js:246, electron/main.js:283-301, src/components/ExpenseForm.tsx
confidence: inferred
verified_at: 2026-11-24
keywords: Tray, buildTray, showWindow, openInput, close preventDefault, hide-window, hideWindow, globalShortcut, QUICK_ENTRY_SHORTCUT, Control+Alt+N, will-quit, quitting, before-quit, window-all-closed, tray.png
---

# Tray and Window Lifecycle

> Closing the window only hides it — the process keeps running in the tray so the scheduler survives. Only the tray's "Thoát" actually exits. A system-wide Ctrl+Alt+N brings the entry form up from anywhere; Esc on an empty form puts it away.

## Window states

```mermaid
stateDiagram-v2
    [*] --> Hidden : created with show false
    Hidden --> Shown : whenReady (unless --autostart)
    Hidden --> Shown : tray click / menu / reminder / 2nd launch / Ctrl+Alt+N
    Shown --> Hidden : X button (close prevented)
    Shown --> Hidden : Esc on an empty form (hide-window)
    Shown --> [*] : tray menu "Thoát" -> quitting = true, app.quit()
    Hidden --> [*] : tray menu "Thoát"
```

The X button is intercepted in the window's `close` handler: unless the
module-level `quitting` flag is set, it calls `e.preventDefault()` and
`win.hide()`. Closing the window must not kill the background scheduler.

**`quitting` is the only way out.** It is set in two places — the tray's "Thoát"
item just before `app.quit()`, and the `before-quit` handler, which covers a quit
initiated by anything else (a Windows shutdown, `app.quit()` from elsewhere).
Without the `before-quit` branch the interceptor would veto the OS's own shutdown
request and leave a hung process.

## showWindow

`showWindow()` is a no-op when `win` is null, then calls `restore()` if minimized,
`show()`, `focus()`. Four callers:

- the `second-instance` handler (a second launch),
- the tray menu item "Mở ứng dụng",
- a left-click on the tray icon itself,
- indirectly, `openInput()` (reminder fire, the tray's "Nhập khoản chi", or the
  global shortcut below).

## Hiding

Two paths hide the window, and both end in `win.hide()`:

- the X button, through the `close` interceptor above;
- the `hide-window` IPC channel, which the entry form calls on Esc over an empty
  form (see [expense-entry-form](expense-entry-form.md)).

The renderer must **not** call `window.close()` to get the same effect. Verified on
2026-11-24: a renderer-initiated `window.close()` destroyed the page instead of
reaching the hide-on-close handler — the CDP page target vanished and the window,
shown again by the shortcut, had no live page. That is why `hide-window` exists
(see [ipc-contract](../interface/ipc-contract.md)).

## Global shortcut

`QUICK_ENTRY_SHORTCUT` is `"Control+Alt+N"`. Inside `whenReady`, right after
`buildTray()`, `globalShortcut.register(QUICK_ENTRY_SHORTCUT, openInput)` makes the
chord work system-wide, including while the window is hidden in the tray. If
another application already owns the chord, `register` returns false and the app
only logs a `console.warn`; the tray, Ctrl+N inside the window and the reminder
still work. A `will-quit` handler calls `globalShortcut.unregisterAll()`.

The chord runs `openInput()`, so it behaves exactly like the tray's "Nhập khoản
chi": pending flag set, window shown and focused, `open-input` sent, and the form
focuses the amount with the attention ring. Verified on 2026-11-24 with a real
OS-level `keybd_event` Ctrl+Alt+N while the window was hidden: the window came
back, the amount field had focus, `.call-attention` was applied, and the page was
still alive three seconds later.

⚠️ The in-app hint advertises Ctrl+Alt+N unconditionally; if registration failed,
the hint is wrong and nothing tells the user.

## Tray

`new Tray(electron/icons/tray.png)` with tooltip "Quản lý chi tiêu" and a context
menu built from a template. The explicit `tray.on("click", showWindow)` is what
makes a left click raise the window — the equivalent of Tauri's
`show_menu_on_left_click(false)`. 🟡 *Inferred (Electron platform behaviour, not in
the code):* on Windows a left click does not open the context menu by default.

| Label | Action |
|---|---|
| Mở ứng dụng | `showWindow` |
| Nhập khoản chi | `openInput` — show + send `open-input` |
| *(separator)* | |
| Thoát | `quitting = true; app.quit()` |

**The tray icon is now its own asset**, `electron/icons/tray.png` (32×32). Under
Tauri it was `app.default_window_icon()`, so the tray followed the bundle icon for
free. It no longer does: changing the app icon means regenerating that PNG too. See
[app-icon-regeneration](../rule/app-icon-regeneration.md).

The `Tray` object is held in a module-level `tray` variable for the lifetime of
the app. 🟡 *Inferred (Electron behaviour, not in the code):* that is not
cosmetic — a `Tray` that goes out of scope is garbage collected and the icon
vanishes from the notification area.

## See also

- [app-startup](app-startup.md)
- [renderer-events](../interface/renderer-events.md)
