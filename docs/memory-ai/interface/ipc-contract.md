---
title: Frontend Data Boundary and Tauri Commands
category: interface
order: 1
purpose: How src/lib/api.ts reaches the server on web and desktop, and every Tauri command the desktop webview may invoke, with arguments, returns and errors.
status: active
updated: 2026-11-24
source: src/lib/api.ts, src/lib/http.ts, src-tauri/src/lib.rs:83-93, src-tauri/src/client.rs, src-tauri/src/reminder.rs:199-237
confidence: confirmed
verified_at: 2026-11-24
keywords: api.ts, request, http, invoke, inDesktopApp, isTauri, apiPath, errorFromResponse, NETWORK_ERROR, onAuthRequired, generate_handler, api_request, server_login, server_logout, connection_info, reset_reminder_today, take_pending_input, hide_window, is_autostart, set_autostart, onOpenInput, errorText, currentUser
---

# Frontend Data Boundary and Tauri Commands

> `src/lib/api.ts` is the only module that talks to the outside: one table of REST calls, sent with `fetch` in a browser and through the Rust command `api_request` in the desktop app; the desktop registers nine `#[tauri::command]`s in total, down from fourteen in v0.1.0.

## Transport selection

`inDesktopApp = isTauri()` is evaluated once. `request(method, path, body)`:

- **desktop** → `invoke("api_request", { method, path, body: body ?? null })`; Rust
  adds the bearer token and returns parsed JSON or rejects with a Vietnamese string
  (see [desktop-server-connection](../behavior/desktop-server-connection.md));
- **browser** → `http()`: same-origin `fetch` with `credentials: "same-origin"` (the
  `HttpOnly` cookie rides along), JSON body with `content-type: application/json`.
  A network failure rejects with `NETWORK_ERROR` (*"Không kết nối được máy chủ.
  Kiểm tra mạng rồi thử lại."*); a non-2xx with `errorFromResponse(status, text)`;
  a 401 also notifies every `onAuthRequired` listener (unless the call asked to stay
  quiet — login and logout do). Empty 2xx body → `undefined`.

Paths come from `apiPath(...segments)` = `/api/` + URL-encoded segments joined with
`/` (`src/lib/http.ts`). `errorFromResponse`: the server's `{ error }` string if
present; else 401 → *"Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại."*, 502/503/504/
530 → *"Không kết nối được máy chủ. Máy chủ có thể đang tắt."*, otherwise *"Máy chủ
trả về lỗi {status}."* — an HTML proxy page never reaches the screen. Both helpers
are pure and tested in `src/lib/http.test.js`.

## The calls (`api.ts` → route)

| Function | Route |
|---|---|
| `listMonth(year, month)` | `GET /api/months/{year}/{month}` |
| `addExpense({ amount, categoryId, spentOn, note? })` → id | `POST /api/expenses` |
| `updateExpense(id, { amount, categoryId, spentOn, note? })` | `PUT /api/expenses/{id}` |
| `deleteExpense(id)` | `DELETE /api/expenses/{id}` |
| `listCategories()` / `addCategory(name, icon?)` → id / `updateCategory(id, name, icon?)` / `deleteCategory(id)` | `/api/categories[/{id}]` |
| `getSettings()` / `setSetting(key, value)` | `GET /api/settings`, `PUT /api/settings/{key}` |
| `login(username, password, serverUrl?)` | desktop `server_login`; web `POST /api/auth/login` (quiet 401) |
| `logout()` | desktop `server_logout`; web `POST /api/auth/logout` |
| `currentUser()` → `User \| null` | desktop `connection_info().user`; web `GET /api/auth/me` (401 → `null`) |
| `changePassword(current, next)` | `POST /api/auth/password` |
| `listUsers()` / `createUser(username, password, isAdmin)` / `resetUserPassword(id, password)` | `/api/admin/users…` |
| `listDownloads()` | `GET /api/downloads` — always `fetch` (web only) |
| `downloadUrl(name)` | `/downloads/<encoded>` string for a link |

Contracts of the routes: [rest-api](rest-api.md). Function names of the v0.1.0
data calls were kept, so components did not change for the move.

## Tauri commands (desktop)

Registered in `lib.rs` `generate_handler!`, all reached only through `api.ts`:

| Command | `api.ts` | Arguments → returns |
|---|---|---|
| `api_request` | `request` (desktop) | `method, path, body: Option<Value>` → `Value`; path allow-list, 401 → `auth-required` |
| `server_login` | `login` | `serverUrl, username, password` → `User` |
| `server_logout` | `logout` | → `()` |
| `connection_info` | `connection`, `currentUser` | → `{ serverUrl, user \| null }` |
| `reset_reminder_today` | `resetReminderToday` | → `()`; clears `reminderLastFired` |
| `take_pending_input` | `takePendingInput` | → `bool` (one-shot swap) |
| `hide_window` | `hideWindow` | → `()`; *"Không ẩn được cửa sổ: …"* |
| `is_autostart` | `isAutostart` | → `bool`; *"Không đọc được trạng thái khởi động cùng hệ thống: …"* |
| `set_autostart` | `setAutostart` | `enabled` → `()`; *"Không đổi được cài đặt khởi động cùng hệ thống: …"* |

In a browser, `takePendingInput` resolves `false`, `hideWindow` is a no-op and
`onOpenInput` subscribes to nothing; `connection`, `resetReminderToday`,
`isAutostart`, `setAutostart` are only called behind `inDesktopApp` checks.

Events (Rust → webview): `open-input` and `auth-required` — see
[renderer-events](renderer-events.md).

## Errors across the boundary

Tauri rejects `invoke` with the command's `Err(String)` itself; `fetch` failures are
turned into strings by `http()`. So every rejection is a plain Vietnamese string and
`errorText(e)` returns it unchanged (an `Error`'s `message`, or a generic fallback,
for anything else). See [vietnamese-error-strings](../rule/vietnamese-error-strings.md).

Tauri maps camelCase JS argument keys (`serverUrl`) to snake_case Rust parameters;
command names and keys are hand-written strings, so a typo fails only at runtime.

## History

v0.1.0 had fourteen commands: ten data commands over the local SQLite
(`list_month`, `add_expense`, … `data_file_path`) plus the four window/autostart
ones. The data commands became REST routes; `data_file_path` and the
`revealDataFile` opener call were removed with local data. See
[db-module-api](db-module-api.md).

## See also

- [rest-api](rest-api.md)
- [desktop-server-connection](../behavior/desktop-server-connection.md)
- [domain-types](../data/domain-types.md)
