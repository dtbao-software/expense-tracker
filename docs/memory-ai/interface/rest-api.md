---
title: REST API Contract
category: interface
order: 5
purpose: Every route under /api with method, auth requirement, body, success status and failure statuses, plus the error shape shared by web and desktop.
status: active
updated: 2026-12-17
source: crates/expense-server/src/api.rs, crates/expense-server/src/error.rs, crates/expense-server/src/auth.rs, crates/expense-server/src/downloads.rs:19-69, crates/expense-core/src/model.rs:7-74, src/lib/api.ts:100-202, crates/expense-server/tests/api.rs, crates/expense-server/tests/hardening.rs
confidence: confirmed
verified_at: 2026-11-24
keywords: json_errors, /api/health, /api/auth/login, /api/auth/logout, /api/auth/me, /api/auth/password, /api/months, /api/days, /api/expenses, /api/categories, /api/settings, /api/admin/users, /api/admin/audit, /api/suggestions, /api/stats, /api/account/tokens, /api/downloads, ApiError, from_store, error JSON, client desktop, 401, 403, 404, 409, 429, /api/categories/income, /api/stats/income, kind
---

# REST API Contract

> JSON in and out, camelCase, under `/api`, served by `expense-server`; every failure is an HTTP status plus `{ "error": "<Vietnamese sentence>" }`. The browser authenticates with the `qlct_session` cookie, the desktop app with `Authorization: Bearer`.

Shapes (`Category`, `Expense`, `MonthData`, `User`) are in
[domain-types](../data/domain-types.md); auth rules in
[auth-and-sessions](../behavior/auth-and-sessions.md). The router is
`api::router()`, nested at `/api` by `lib.rs` `app()`.

## Routes

Auth column: **public** = no session; **user** = any live session (`AuthUser`,
else 401); **admin** = live session of an `is_admin` user (`AdminUser`, 401 without
a session, 403 otherwise).

| Method + path | Auth | Body | Success |
|---|---|---|---|
| `GET /health` | public | — | 200 `{ ok: true, version }` (crate version) |
| `GET /downloads` | public | — | 200 `[{ name, size }]` sorted by name |
| `POST /auth/login` | public | `{ username, password, client? }` | 200 `{ user, token? }` — see below |
| `POST /auth/logout` | user | — | 204, clears the cookie, deletes this session |
| `GET /auth/me` | user | — | 200 `User` |
| `POST /auth/password` | user | `{ current, new }` | 204; ends the user's other sessions |
| `GET /months/{year}/{month}` | user | — | 200 `MonthData`: spending in the old fields, income in `incomes`, `incomeDayTotals`, `incomeTotal` |
| `GET /days/{date}/total` | user | — | 200 `{ total }` (0 for a day with nothing) |
| `POST /expenses` | user | `{ amount, categoryId, spentOn, note? }` | 201 `{ id }` |
| `PUT /expenses/{id}` | user | `{ amount, categoryId, spentOn, note? }` | 204; same checks as `POST`; another user's id → 404 "Không tìm thấy khoản chi cần sửa." |
| `DELETE /expenses/{id}` | user | — | 204 |
| `GET /suggestions` | user | — | 200 `[{ amount, categoryId, count }]` — [frequent-amount-suggestions](../behavior/frequent-amount-suggestions.md) |
| `GET /stats/days/{from}/{to}` | user | — | 200 `[{ period: "YYYY-MM-DD", total }]`, ≤ 366 days, empty days absent — [stats-view](../behavior/stats-view.md) |
| `GET /stats/months/{from}/{to}` | user | — | 200 `[{ period: "YYYY-MM", total }]` |
| `GET /stats/categories/{from}/{to}` | user | — | 200 `[{ categoryId, categoryName, categoryIcon, total }]`, largest first; bad/reversed dates → 400 |
| `GET /stats/income/{days,months,categories}/{from}/{to}` | user | — | the three routes above for income; those three are spending only |
| `GET /categories` | user | — | 200 expense `Category[]` ordered `sort_order, id` |
| `GET /categories/income` | user | — | 200 income `Category[]`, same order |
| `POST /categories` | user | `{ name, icon?, kind? }` | 201 `{ id }`; no `kind` = `expense` |
| `PUT /categories/{id}` | user | `{ name, icon?, kind? }` | 204; another `kind` moves the category and all its records, none keeps it |
| `DELETE /categories/{id}` | user | — | 204 |
| `GET /account/tokens` | user | — | 200 `[{ id, label, createdAt, lastUsedAt }]` newest first — [mcp-server](../behavior/mcp-server.md) |
| `POST /account/tokens` | user | `{ label }` | 200 `{ id, label, token }` (secret shown once) |
| `DELETE /account/tokens/{id}` | user | — | 204; another user's id → 404 |
| `GET /settings` | user | — | 200 `{ [key]: value }` |
| `PUT /settings/{key}` | user | `{ value }` | 204 (upsert) |
| `GET /admin/users` | admin | — | 200 `User[]` ordered by id |
| `POST /admin/users` | admin | `{ username, password, isAdmin? }` | 201 `{ id }` |
| `POST /admin/users/{id}/password` | admin | `{ password }` | 204; ends all of that user's sessions |
| `GET /admin/audit` | admin | — | 200 `AuditEntry[]`, newest 100 — [audit-log](../data/audit-log.md) |
| `GET /admin/audit/before/{id}` | admin | — | 200 the next 100 rows older than `id` |
| anything else under `/api` | — | — | 404 `{ error: "Không có API này." }` |

Outside `/api`: `GET /downloads/{name}` streams an installer (public), and every
other path is the embedded web app — see
[server-http-surface](../behavior/server-http-surface.md).

## Login reply

`client: "desktop"` → the reply carries `token` (64 hex chars) and **no cookie**.
Any other value or none → the reply has no `token` and sets
`qlct_session=<token>; Path=/; HttpOnly; SameSite=Strict; Max-Age=2592000` (+
`Secure` when the server runs with an https `--public-url`). Wrong credentials →
401 *"Sai tên tài khoản hoặc mật khẩu."* for both an unknown user and a wrong
password; a locked username → 429 *"Đăng nhập sai quá nhiều lần. Hãy thử lại sau
{n} giây."*

## Error shape and status mapping

`ApiError { status, message }` renders as `{ "error": message }`. For a 5xx the
detail is logged to stderr (`[error] <code> <message>`) and the client gets only the
fixed *"Lỗi máy chủ. Hãy thử lại sau."* — database and file-system details never
reach users (`error.rs`, since `d913759`). Store errors (plain Vietnamese
strings from `expense-core`) are mapped by `ApiError::from_store` on their stable
phrases:

| Message | Status |
|---|---|
| starts with *"Lỗi cơ sở dữ liệu"* | 500 |
| contains *"Không tìm thấy"* | 404 |
| contains *"đã tồn tại"* | 409 |
| anything else (validation) | 400 |

Fixed messages: 401 *"Phiên đăng nhập đã hết hạn hoặc chưa đăng nhập. Hãy đăng nhập
lại."*; 403 *"Chỉ tài khoản quản trị mới làm được việc này."*; password checks
(`check_password_strength`, `normalize_username`) and a wrong current password
(*"Mật khẩu hiện tại không đúng."*) are 400.

**Rewording a store message can change its HTTP status.** The phrase vocabulary is a
contract between `expense-core` and `error.rs` (tested by
`store_messages_map_to_statuses`).

**Every error under `/api` is JSON.** `api.rs` `json_errors` (a `map_response`
layer on the API router) rewrites any 4xx/5xx whose body is not JSON — axum's own
rejections before a handler runs — into `{ "error" }` with a Vietnamese sentence:
400 *"Yêu cầu không hợp lệ."*, 404 *"Không có API này."*, 405 *"Phương thức này
không được hỗ trợ."*, 413 *"Dữ liệu gửi lên quá lớn."*, 415 *"Dữ liệu gửi lên phải ở
dạng JSON."*, 422 *"Dữ liệu gửi lên thiếu hoặc sai trường."*, any 5xx *"Lỗi máy
chủ. Hãy thử lại sau."*, other 4xx *"Yêu cầu không được chấp nhận."* Tested by
`framework_errors_are_json_in_vietnamese` (`tests/hardening.rs`).

Login specifics: a username failing `normalize_username` gets the plain 401; while
the limiter refuses (locked name, or a full limiter) the answer is 429. See
[auth-and-sessions](../behavior/auth-and-sessions.md). `POST /auth/password` can
answer 429 too. Successful cookie-authenticated calls carry a renewed `Set-Cookie`.

## Change log

Every mutating route above (expenses, categories, settings, password change,
admin create/reset) writes its [audit-log](../data/audit-log.md) row in the same
atomic unit as the change; a 4xx leaves no row. No route edits or deletes the log
(other methods on `/admin/audit` are 405). Tested by
`every_change_through_the_api_is_logged_with_who_and_whose`,
`a_refused_change_leaves_no_log_row`, `only_admins_read_the_log_and_it_pages_backwards`.

## Ownership

The `/expenses` routes write both sides: the category decides, see
[income-side](../data/income-side.md).

Every user route acts on `auth.user.id` only. An id belonging to another account
behaves exactly like a missing id (404 *"Không tìm thấy…"*, or 400 *"Loại
không tồn tại."* for an expense on someone else's category) — tested by
`another_users_rows_are_not_found`.

## Clients

`src/lib/api.ts` builds every path with `apiPath(...segments)` (each segment
URL-encoded) and calls it through one `request()` that picks the transport. The
v0.1.0 command names map onto routes one to one (`listMonth` → `GET /months/…`,
`addExpense` → `POST /expenses`, …). See [ipc-contract](ipc-contract.md).

## See also

- [auth-and-sessions](../behavior/auth-and-sessions.md)
- [core-store-api](core-store-api.md)
- [vietnamese-error-strings](../rule/vietnamese-error-strings.md)
