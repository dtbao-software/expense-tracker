---
title: Settings Screen
category: behavior
order: 8
purpose: The single admin surface — categories, reminder, autostart, and the data folder.
status: active
updated: 2026-11-24
source: src/components/Settings.tsx, electron/main.js:148-155
confidence: inferred
verified_at: 2026-11-24
keywords: Settings, Switch, revealDataFile, reminder_time, reminder_enabled, isAutostart, dataFilePath
---

# Settings Screen

> Four unrelated concerns on one screen; the only one with non-obvious logic is autostart, which re-reads the OS after every write.

## Categories

Add (name required, icon optional and capped at `maxLength=4` for an emoji), inline
edit of name + icon, and delete. A hint states that a category with existing
expenses cannot be deleted; that guard is enforced in `electron/db.js`, and the
failure arrives as a Vietnamese message through `api.errorText`. See
[expense-and-category-rules](expense-and-category-rules.md).

## Reminder

A `Switch` for "Bật nhắc nhở" and a time field using the native picker overlay.
Both persist through the generic `setSetting` call with the literal keys
`reminder_enabled` and `reminder_time`.

When the time changes, the screen also clears `reminder_last_fired` — otherwise a
stamp already written today would suppress the newly chosen time until tomorrow.
See [settings-store](../data/settings-store.md).

## Autostart

The "Khởi động cùng Windows" `Switch` calls `setAutostart`, then **re-reads**
`isAutostart` and renders that result rather than the optimistic local value.
🟡 *Inferred:* this is defensive — the underlying registry write can fail
silently, and showing the toggle as on when the OS disagrees would be worse than
showing it off. It matters more now than it did under Tauri, because
`app.setLoginItemSettings` returns nothing and reports no error — the re-read is the
*only* feedback.

The success notice does **not** follow the re-read: it is chosen from the value the
user *requested*, so after a write the OS ignored, the switch can show off while
the notice still says *"Ứng dụng sẽ khởi động cùng Windows."* Trust the switch,
not the notice.

🟡 *Inferred (Electron behaviour, not in the code):* in an unpackaged run this registers `electron.exe` from `node_modules`, not the
app. Harmless in dev, but the toggle's state there says nothing about a real
install.

## Data location

Shows the path from `dataFilePath` and a button calling `revealDataFile()` to open
the containing folder. That call takes no argument — the main process supplies the
path itself, so the renderer cannot point Explorer anywhere else. See
[ipc-contract](../interface/ipc-contract.md).

## Layout note

The notice/error banner renders **above** the cards on purpose: at the bottom of the
scrolling panel it was being clipped by the window edge.

## Theme

There is no theme control here or anywhere else. The two `Switch` instances are
reminder and autostart only; light/dark follows `prefers-color-scheme` with no
manual override — see [theme-tokens](../rule/theme-tokens.md).

## See also

- [ipc-contract](../interface/ipc-contract.md)
- [frontend-app-shell](frontend-app-shell.md)
