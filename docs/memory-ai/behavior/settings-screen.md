---
title: Settings Screen
category: behavior
order: 8
purpose: The single admin surface — categories, reminder, autostart, and the data folder.
status: active
updated: 2026-11-24
source: src/components/Settings.tsx, src/components/Footer.tsx, src/components/ui/switch.tsx, src/components/ui/alert.tsx, src-tauri/src/reminder.rs:208-226, src/lib/api.ts:59-62
confidence: inferred
verified_at: 2026-11-24
keywords: Settings, Switch, revealDataFile, reminder_time, reminder_enabled, isAutostart, dataFilePath
---

# Settings Screen

> Four unrelated concerns on one screen; the only one with non-obvious logic is autostart, which re-reads the OS after every write.

## Categories

Add (name required, icon optional and capped at `maxLength=4` for an emoji), inline
edit of name + icon, and delete. A hint states that a category with existing
expenses cannot be deleted; that guard is enforced in `src-tauri/src/db.rs`, and the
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
🟡 *Inferred:* this is defensive — showing the toggle as on when the OS disagrees
would be worse than showing it off. Under Tauri `set_autostart` does report the
plugin's error as a Vietnamese string (*"Không đổi được cài đặt khởi động cùng
Windows: …"*), which the screen shows; the re-read additionally catches a write
that "succeeded" without taking effect.

The success notice does **not** follow the re-read: it is chosen from the value the
user *requested*, so after a write the OS ignored, the switch can show off while
the notice still says *"Ứng dụng sẽ khởi động cùng Windows."* Trust the switch,
not the notice.

🟡 *Inferred (plugin behaviour, not in the code):* in a `tauri dev` run this
registers `src-tauri/target/debug/quan-ly-chi-tieu.exe`, not the installed app.
Harmless in dev, but the toggle's state there says nothing about a real install.

## Data location

Shows the path from `dataFilePath` and a button calling `revealDataFile()` to open
the containing folder. That call takes no argument: `api.ts` asks Rust for the
path (`data_file_path`) and hands it to the opener plugin's `revealItemInDir`, so
the screen cannot point Explorer anywhere else. Verified working on 2026-11-24. See
[ipc-contract](../interface/ipc-contract.md).

## Layout note

Built from the kit: each section is a `Card` (title + description), the toggles are
the Radix-based `Switch` with a `Label` bound by id (clicking the text toggles it),
edit/delete are `Button`s (`secondary` / `destructive`, `xs`), the add form uses
`Input`. Two fixed columns, `minmax(0,1fr) | minmax(320px,380px)`. The copyright
`Footer` sits at the bottom of this view (moved off the entry screen on
2026-11-24).

The notice/error banner (kit `Alert`: `success` with `role="status"`,
`destructive` with `role="alert"`) renders **above** the cards on purpose: at the
bottom of the scrolling panel it was being clipped by the window edge.

## Theme

There is no theme control here or anywhere else. The two `Switch` instances are
reminder and autostart only; light/dark follows `prefers-color-scheme` with no
manual override — see [theme-tokens](../rule/theme-tokens.md).

## See also

- [ipc-contract](../interface/ipc-contract.md)
- [frontend-app-shell](frontend-app-shell.md)
