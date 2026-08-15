---
title: Tray and Window Lifecycle
category: behavior
order: 3
purpose: How the app lives in the tray, what the X button really does, and who can raise the window.
status: active
updated: 2026-08-15
source: src-tauri/src/reminder.rs:143-187, src-tauri/src/lib.rs:47-54
confidence: confirmed
keywords: build_tray, show_window, main-tray, CloseRequested, prevent_close, open, input, quit
---

# Tray and Window Lifecycle

> Closing the window only hides it — the process keeps running in the tray so the scheduler thread survives. Only the tray's "Thoát" actually exits.

## Window states

```mermaid
stateDiagram-v2
    [*] --> Hidden : created with visible false
    Hidden --> Shown : setup (unless --autostart)
    Hidden --> Shown : tray left-click / menu / reminder / 2nd launch
    Shown --> Hidden : X button (CloseRequested, prevented)
    Shown --> [*] : tray menu "Thoát" -> app.exit(0)
    Hidden --> [*] : tray menu "Thoát"
```

The X button is intercepted in `on_window_event`: the handler calls `window.hide()`
and `api.prevent_close()`. The doc comment gives the reason — closing the window
must not kill the background scheduler thread.

## show_window

`show_window(app)` looks up the webview window by the hard-coded label `"main"`,
then calls `unminimize()`, `show()`, `set_focus()` in that order, ignoring each
individual error. Four callers:

- the single-instance plugin callback (a second launch),
- the tray menu item `open`,
- a left-click on the tray icon itself,
- indirectly, `open_input` (reminder fire, or the tray's `input` item).

There is no matching exposed `hide` function — hiding happens only in the
`CloseRequested` handler.

## Tray

Built as `TrayIconBuilder::with_id("main-tray")` with tooltip "Quản lý chi tiêu"
and `show_menu_on_left_click(false)`, so a left click raises the window instead of
popping the menu.

| Menu id | Label | Action |
|---|---|---|
| `open` | Mở ứng dụng | `show_window` |
| `input` | Nhập khoản chi | `open_input` — show + emit `open-input` |
| *(separator)* | | |
| `quit` | Thoát | `app.exit(0)` |

`on_tray_icon_event` additionally handles `TrayIconEvent::Click` with
`MouseButton::Left` + `MouseButtonState::Up` by calling `show_window`.

The tray icon is `app.default_window_icon()` when present — it is **not** a separate
asset. Replacing the bundle icon therefore changes the tray icon too, with no code
change. See [app-icon-regeneration](../rule/app-icon-regeneration.md).

## See also

- [app-startup](app-startup.md)
- [tauri-events](../interface/tauri-events.md)
