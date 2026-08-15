---
title: Settings Screen
category: behavior
order: 8
purpose: The single admin surface — categories, reminder, autostart, and the data folder.
status: active
updated: 2026-08-15
source: src/components/Settings.tsx
confidence: confirmed
keywords: Settings, Switch, revealItemInDir, reminder_time, reminder_enabled, is_autostart, data_file_path
---

# Settings Screen

> Four unrelated concerns on one screen; the only one with non-obvious logic is autostart, which re-reads the OS after every write.

## Categories

Add (name required, icon optional and capped at `maxLength=4` for an emoji), inline
edit of name + icon, and delete. A hint states that a category with existing
expenses cannot be deleted; that guard is enforced in Rust, and the failure arrives
as a Vietnamese message through `api.errorText`. See
[expense-and-category-rules](expense-and-category-rules.md).

## Reminder

A `Switch` for "Bật nhắc nhở" and a time field using the native picker overlay.
Both persist through the generic `set_setting` command with the literal keys
`reminder_enabled` and `reminder_time`.

When the time changes, the screen also clears `reminder_last_fired` — otherwise a
stamp already written today would suppress the newly chosen time until tomorrow.
See [settings-store](../data/settings-store.md).

## Autostart

The "Khởi động cùng Windows" `Switch` calls `set_autostart`, then **re-reads**
`is_autostart` and renders that result rather than the optimistic local value. This
is defensive: the underlying registry / launch-agent write can fail silently, and
showing the toggle as on when the OS disagrees would be worse than showing it off.

## Data location

Shows the path from `data_file_path` and a button calling `revealItemInDir` (from
`@tauri-apps/plugin-opener`) to open the containing folder. This is the only place
the frontend uses a Tauri plugin directly, and therefore the only reason
`opener:default` appears in the capabilities file — see
[packaging-and-install](../architecture/packaging-and-install.md).

## Layout note

The notice/error banner renders **above** the cards on purpose: at the bottom of the
scrolling panel it was being clipped by the window edge.

## Theme

There is no theme control here or anywhere else. The two `Switch` instances are
reminder and autostart only; light/dark follows `prefers-color-scheme` with no
manual override — see [theme-tokens](../rule/theme-tokens.md).

## See also

- [tauri-commands](../interface/tauri-commands.md)
- [frontend-app-shell](frontend-app-shell.md)
