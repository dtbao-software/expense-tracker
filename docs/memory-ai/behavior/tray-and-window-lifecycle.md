---
title: Tray and Window Lifecycle
category: behavior
order: 3
purpose: How the app lives in the tray, what X and Esc really do, who can raise the window, and the system-wide Ctrl+Alt+N.
status: active
updated: 2026-11-24
source: src-tauri/src/reminder.rs:135-187, src-tauri/src/reminder.rs:198-206, src-tauri/src/lib.rs:8-33, src-tauri/src/lib.rs:47-54, src-tauri/src/lib.rs:110-117, src/components/ExpenseForm.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: build_tray, show_window, hide_window, CloseRequested, prevent_close, main-tray, show_menu_on_left_click, default_window_icon, global shortcut, ctrl+alt+n, register_quick_entry, app.exit
---

# Tray and Window Lifecycle

> Closing the window only hides it — the process keeps running in the tray so the scheduler thread survives. Only the tray's "Thoát" actually exits. A system-wide Ctrl+Alt+N brings the entry form up from anywhere; Esc on an empty form puts it away.

## Window states

```mermaid
stateDiagram-v2
    [*] --> Hidden : created with visible false
    Hidden --> Shown : setup (unless --autostart)
    Hidden --> Shown : tray click / menu / reminder / 2nd launch / Ctrl+Alt+N
    Shown --> Hidden : X button (CloseRequested, prevented)
    Shown --> Hidden : Esc on an empty form (hide_window)
    Shown --> [*] : tray menu "Thoát" -> app.exit(0)
    Hidden --> [*] : tray menu "Thoát"
```

The X button is intercepted in `on_window_event`: on `CloseRequested` the handler
calls `api.prevent_close()` and `window.hide()`. Closing the window must not kill
the background scheduler thread.

## show_window

`show_window(app)` looks up the webview window by the hard-coded label `"main"`,
then calls `unminimize()`, `show()`, `set_focus()` in that order, ignoring each
individual error. Callers:

- the single-instance plugin callback (a second launch),
- the tray menu item `open`,
- a left-click on the tray icon,
- `setup`, unless started with `--autostart`,
- indirectly, `open_input` (reminder fire, the tray's `input` item, or the global
  shortcut).

## Hiding

Two paths hide the window, and both end in the window's `hide()`:

- the X button, through `CloseRequested` above;
- the `hide_window` command, which the entry form calls on Esc over an empty form
  (see [expense-entry-form](expense-entry-form.md)). It errors only if `hide()`
  itself fails (*"Không ẩn được cửa sổ: …"*); the form swallows that.

Verified on 2026-11-24 against a dev run: Esc on an empty form left the "Quản lý
chi tiêu" window not visible while the CDP page target stayed alive.

⚠️ Measuring visibility on Windows: `Process.MainWindowHandle` for
`quan-ly-chi-tieu` picks the single-instance plugin's hidden helper window
(titled `com.dtbao.quanlychitieu-siw`, visible), not the app window. Check the main
window by its title "Quản lý chi tiêu" with `IsWindowVisible` instead.

## Global shortcut

`QUICK_ENTRY_SHORTCUT` in `lib.rs` is `"ctrl+alt+n"`. `register_quick_entry`, called
in `setup` right after the tray, adds `tauri-plugin-global-shortcut` and registers
the chord with a handler that runs `reminder::open_input` on
`ShortcutState::Pressed` (the Released event is ignored). It works system-wide,
including while the window is hidden. If the plugin or the registration fails —
another app owns the chord — the error is printed with `eprintln!` and the app runs
without it; the tray, Ctrl+N inside the window and the reminder still work. No
explicit unregister is done at exit; the hotkey dies with the process.

The chord behaves exactly like the tray's "Nhập khoản chi": pending flag set,
window shown and focused, `open-input` emitted, and the form focuses the amount
with the attention ring. Verified on 2026-11-24 with a real OS-level
`keybd_event` Ctrl+Alt+N while the window was hidden: the window came back, the
amount field had focus, `.call-attention` was applied, no Alt badge flashed, and
the page was still alive afterwards.

⚠️ The in-app hint advertises Ctrl+Alt+N unconditionally; if registration failed,
the hint is wrong and nothing tells the user.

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

`on_tray_icon_event` handles `TrayIconEvent::Click` with `MouseButton::Left` +
`MouseButtonState::Up` by calling `show_window`.

The tray icon is `app.default_window_icon()` when present — **not** a separate
asset. Replacing the bundle icon therefore changes the tray icon too, with no code
change. See [app-icon-regeneration](../rule/app-icon-regeneration.md).

## See also

- [app-startup](app-startup.md)
- [renderer-events](../interface/renderer-events.md)
