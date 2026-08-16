---
title: Tray and Window Lifecycle
category: behavior
order: 3
purpose: How the app lives in the tray, what the X button really does, and who can raise the window.
status: active
updated: 2026-08-16
source: electron/main.js:62-130
confidence: confirmed
keywords: Tray, buildTray, showWindow, close preventDefault, quitting, before-quit, window-all-closed, tray.png
---

# Tray and Window Lifecycle

> Closing the window only hides it — the process keeps running in the tray so the scheduler survives. Only the tray's "Thoát" actually exits.

## Window states

```mermaid
stateDiagram-v2
    [*] --> Hidden : created with show false
    Hidden --> Shown : whenReady (unless --autostart)
    Hidden --> Shown : tray click / menu / reminder / 2nd launch
    Shown --> Hidden : X button (close prevented)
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
- indirectly, `openInput()` (reminder fire, or the tray's "Nhập khoản chi").

There is no matching exposed `hide` — hiding happens only in the `close` handler.

## Tray

`new Tray(electron/icons/tray.png)` with tooltip "Quản lý chi tiêu" and a context
menu built from a template. On Windows a left click does not open the context menu
by default, so the explicit `tray.on("click", showWindow)` is what makes a click
raise the window — the equivalent of Tauri's `show_menu_on_left_click(false)`.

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

🟡 The `Tray` object is held in a module-level `tray` variable for the lifetime of
the app. That is not cosmetic — a `Tray` that goes out of scope is garbage
collected and the icon vanishes from the notification area.

## See also

- [app-startup](app-startup.md)
- [renderer-events](../interface/renderer-events.md)
