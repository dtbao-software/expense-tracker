---
title: Settings Screen
category: behavior
order: 8
purpose: The Settings view - categories, account, users, downloads, reminder and autostart - and which sections appear on the web versus the desktop.
status: active
updated: 2026-12-17
source: src/components/Settings.tsx, src/components/Account.tsx, src/components/AuditLog.tsx, src/components/Downloads.tsx, src/components/Section.tsx, src/components/Footer.tsx, src-tauri/src/reminder.rs:218-237, src-tauri/src/client.rs, src/lib/api.ts:204-218
confidence: inferred
verified_at: 2026-11-24
keywords: Settings, Section, SwitchRow, AccountSection, UsersSection, Downloads, reminder_time, reminder_enabled, resetReminderToday, isAutostart, setAutostart, SYSTEM_NAME, inDesktopApp, announce, report, SideSwitch, moveSide, Chuyển sang Thu
---

# Settings Screen

> Categories on the left; on the right the account, then users (admins), then either the installers (web) or the reminder and autostart (desktop). The v0.1.0 "Dữ liệu" (data file) section is gone with the local database.

## Sections and where they appear

| Section | Web | Desktop | Doc |
|---|---|---|---|
| Loại chi tiêu (categories) | yes | yes | below |
| Tài khoản (account, sign-out, password) | yes | yes, plus the connected server URL | [sign-in-and-accounts-ui](sign-in-and-accounts-ui.md) |
| Người dùng (admins only) | yes | yes | same |
| Nhật ký thay đổi (admins only) | yes | yes | [audit-log](../data/audit-log.md) |
| Tải ứng dụng (installers) | yes | no | same |
| Nhắc nhở (reminder) | no | yes | below |
| Khởi động (autostart) | no | yes | below |

Tray, autostart and the reminder exist only in the desktop app, so the web hides
those sections (`api.inDesktopApp`) and does not call `isAutostart`.

## Categories

A `SideSwitch` (Chi / Thu) shows one side's list at a time; adding goes to the side
shown, and the undo line after a delete stays on its own side. The editor's second line
has "Chuyển sang Thu" / "Chuyển sang Chi": it saves the name and icon with the other
`kind` at once, then the list follows the category there, with the focus on its "Sửa"
button. No dialog, because the same button moves it back. See
[income-side](../data/income-side.md).

Add (name required: "Thêm" stays disabled while the name is blank; icon optional,
`maxLength=4`), inline edit of name + icon, delete. The editor is a real form:
the name field takes the focus, Enter saves (Lưu disabled while blank), Esc
cancels, and on close the focus returns to that row's "Sửa" button. The hint says a category with
expenses cannot be deleted; the server enforces it and its sentence arrives through
`api.errorText`. Changes call `onCategoriesChanged` so the shell reloads both
lists and the month (its records carry the category's name and side).
See [expense-and-category-rules](expense-and-category-rules.md).

## Reminder (desktop)

On mount `getSettings()` fills the switch (on unless `reminder_enabled === "0"`) and
the time (default `20:00`). The switch writes `reminder_enabled` `"1"`/`"0"`; the
time field (native picker overlay, 24-hour display) writes `reminder_time` and then
calls `resetReminderToday()` — the per-machine "already fired today" marker in
`client.json` is cleared so the new time can still fire today. Both are account
settings on the server, so they follow the account to other PCs. Both move at
once and **revert** when the server refuses (`setSetting` failure); a failed
`resetReminderToday` after a saved time only reports. See
[settings-store](../data/settings-store.md).

## Autostart (desktop)

The "Khởi động cùng {SYSTEM_NAME}" switch (`Windows` when the user agent says so,
otherwise "máy tính" — the app also ships for Linux) calls `setAutostart`, then
re-reads `isAutostart` and shows that. The success notice is chosen from the
*requested* value, so after a write the OS ignored the switch can show off while the
notice says on — trust the switch. In a `tauri dev` run it registers the dev exe.

## Banner, layout

`announce` / `report` feed one banner (kit `Alert`, success or destructive; a
success clears itself after `NOTICE_MS` = 4 s, an error stays) rendered
**above** the cards; it scrolls itself into view (smoothly unless reduced motion),
because an action near the bottom of the right column (creating an account) would
otherwise report out of sight. Sections are `Section` cards. From 900 px two
columns, `minmax(0,1fr) | minmax(320px,380px)`; below that (a phone browser) one
column. The copyright `Footer` sits at the bottom.

## Theme

No theme control; light/dark follows `prefers-color-scheme` — see
[theme-tokens](../rule/theme-tokens.md).

## See also

- [sign-in-and-accounts-ui](sign-in-and-accounts-ui.md)
- [frontend-app-shell](frontend-app-shell.md)
- [ipc-contract](../interface/ipc-contract.md)
