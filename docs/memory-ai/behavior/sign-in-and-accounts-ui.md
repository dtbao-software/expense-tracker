---
title: Sign-in, Account and Downloads Screens
category: behavior
order: 14
purpose: What the Login screen, the Account and Users sections and the Downloads list do on web and desktop, and how they validate before calling the server.
status: active
updated: 2026-11-24
source: src/components/Login.tsx, src/components/Account.tsx, src/components/Downloads.tsx, src/components/Section.tsx, src/lib/downloads.ts, src/lib/downloads.test.js, src/lib/api.ts:132-202, src/App.tsx:58-79
confidence: confirmed
verified_at: 2026-11-24
keywords: Login, AccountSection, UsersSection, Downloads, Section, SwitchRow, Field, PASSWORD_MIN, platformOf, PLATFORM_LABEL, fileSize, sortForPlatform, autoComplete, current-password, inDesktopApp, signOut, changePassword, resetUserPassword, createUser
---

# Sign-in, Account and Downloads Screens

> A sign-in card gates the whole app; Settings gains "Tài khoản" for everyone, "Người dùng" for admins, and on the web "Tải ứng dụng" with the installers the server offers, the visitor's platform first.

## Login (`Login.tsx`)

Shown by `App` whenever there is no signed-in user (see
[frontend-app-shell](frontend-app-shell.md)).

- **Fields:** on the desktop, "Địa chỉ máy chủ" (`type="url"`, hint "Ví dụ:
  https://chitieu.example.com", prefilled from `connection().serverUrl`), then
  "Tên tài khoản" (`autoComplete="username"`, autofocused) and "Mật khẩu"
  (`autoComplete="current-password"`). Visible labels and standard autocomplete
  tokens so password managers fill them; paste is never blocked.
- **Checks before calling:** desktop with an empty server → *"Hãy nhập địa chỉ máy
  chủ."*; empty username or password → *"Hãy nhập tên tài khoản và mật khẩu."*
- **Submit:** `api.login(username, password, serverUrl)` (desktop →
  `server_login`; web → `POST /api/auth/login` with 401 not broadcast). Busy label
  *"Đang đăng nhập…"*; on failure the server's sentence is shown and the password
  field is cleared.
- Footer note: no account or forgotten password → ask the server's admin (there is
  no self-service reset).
- **Web only:** a second card "Ứng dụng cho máy tính" with the `Downloads` list,
  because a first-time visitor often came to get the desktop app.
- The page scrolls inside `<main>` so a short window still reaches the button
  (from 900 px up the body never scrolls).

## Account section (`AccountSection`)

Everyone sees it in Settings: the username (plus "Quản trị" badge for admins), on
the desktop the connected server URL, a sign-out button and a change-password form
(current, new, repeat). `PASSWORD_MIN = 8` mirrors the server's minimum so the hint
is honest; the form flags a too-short new password and a mismatch inline and does
not submit while either holds. Success clears the fields and announces that other
devices were signed out (the server ends every other session — see
[auth-and-sessions](auth-and-sessions.md)). Sign-out calls `api.logout()`, ignores
its failure (the session may already be gone) and returns to Login.

## Users section (`UsersSection`, admins only)

Lists accounts (`listUsers`, "(bạn)" marks oneself, "Quản trị" badge), creates one
(name, password, admin switch → `createUser`, then reloads the list) and sets a new
password for one (`resetUserPassword`, announced as signing that account out
everywhere). Hint: every account has its own ledger; there is no free sign-up.
Errors and notices go to the Settings banner through `report` / `announce`.
Esc in the reset-password row cancels it and returns the focus to that account's
"Đặt lại mật khẩu" button. Below it, admins also get the read-only "Nhật ký thay
đổi" card — [audit-log](../data/audit-log.md).

## Downloads list (`Downloads.tsx`, web only)

Fetches `GET /api/downloads` through `api.listDownloads()` (always `fetch`; the list
is public), sorts with `sortForPlatform(list, navigator.userAgent)` and renders one
row per file: a platform label, the file name and size, and a plain
`<a href="/downloads/<encoded name>" download>` "Tải về" button so the browser
handles the download. Empty list → *"Máy chủ chưa có bộ cài nào…"*; loading and
error states are inline text.

`src/lib/downloads.ts` (import-free, tested in `downloads.test.js`):

| Helper | Rule |
|---|---|
| `platformOf(name)` | `.exe`/`.msi` → windows; `.deb`/`.appimage`/`.rpm` → linux; else other |
| `PLATFORM_LABEL` | Windows / Linux / "Tệp khác" |
| `fileSize(bytes)` | B, KB, MB with at most one decimal and the `vi-VN` comma (`2,8 MB`) |
| `sortForPlatform(files, ua)` | the visitor's platform first (Android's "Linux" UA is treated as other), stable within groups |

## Shared layout pieces (`Section.tsx`)

`Section` (titled card with a hint), `SwitchRow` (label + `Switch` bound by id) and
`Field` (label, control, optional hint with an id for `aria-describedby`) — used by
Settings, Account and Login so the sections look alike.

## See also

- [settings-screen](settings-screen.md)
- [desktop-server-connection](desktop-server-connection.md)
- [rest-api](../interface/rest-api.md)
