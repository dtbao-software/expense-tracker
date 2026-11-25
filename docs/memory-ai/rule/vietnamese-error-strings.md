---
title: Errors Are Vietnamese Sentences
category: rule
order: 1
purpose: Every failure that can reach a user is a finished Vietnamese sentence, from the store through HTTP and the desktop proxy to the screen.
status: active
updated: 2026-11-24
source: crates/expense-core/src/store.rs, crates/expense-core/src/model.rs, crates/expense-server/src/error.rs, crates/expense-server/src/api.rs, crates/expense-server/src/cli.rs, src-tauri/src/client.rs, src-tauri/src/reminder.rs:208-237, src/lib/http.ts, src/lib/api.ts:233-238, src/App.tsx, src/components/ExpenseForm.tsx, src/components/Settings.tsx:84-92
confidence: confirmed
verified_at: 2026-11-24
keywords: errorText, errorFromResponse, error_text, ApiError, from_store, json_errors, Result String, sql_err, role alert, NETWORK_ERROR, Lỗi máy chủ
---

# Errors Are Vietnamese Sentences

> The store returns `Result<_, String>` with a finished Vietnamese sentence; the server carries it as `{ "error": "…" }` with a matching status; both clients unwrap it back to the bare string; anything else reaching the screen is a bug.

## The chain

1. **Store / model** (`expense-core`): every user-facing failure is a complete
   sentence, naming the value and the fix where useful (*"Không thể xóa: còn {n}
   khoản chi thuộc loại này. Hãy xóa hoặc đổi loại …"*). Driver errors become
   *"Lỗi cơ sở dữ liệu: …"* (`sql_err`).
2. **Server** (`error.rs`): `ApiError::from_store` picks the status from stable
   phrases (*Lỗi cơ sở dữ liệu* → 500, *Không tìm thấy* → 404, *đã tồn tại* → 409,
   else 400) and renders `{ "error": message }`. **5xx detail is logged, never
   shown:** the client gets *"Lỗi máy chủ. Hãy thử lại sau."* `json_errors` turns
   axum's own non-JSON rejections into Vietnamese JSON too. See
   [rest-api](../interface/rest-api.md).
3. **Browser** (`src/lib/http.ts`): `errorFromResponse` returns the `error` string,
   or a Vietnamese fallback by status (401, 502–504/530 "server down", otherwise
   *"Máy chủ trả về lỗi {status}."*); a failed `fetch` is `NETWORK_ERROR`.
4. **Desktop** (`client.rs`): `error_text` applies the same rules with the server
   address in the sentence; network failures say *"Không kết nối được máy chủ
   {base}…"*; the command rejects with the plain string.
5. **Screen**: `api.errorText(e)` — a string passes through, an `Error` gives its
   `message`, anything else a generic Vietnamese fallback.

A proxy's HTML error page (Cloudflare when the origin is down) must never reach
the screen; both clients check for JSON first.

**The phrase vocabulary is load-bearing twice**: tests assert it with `contains`,
and `from_store` maps it to HTTP statuses. Rewording *"Không tìm thấy…"* or *"…đã tồn
tại"* changes an API status. Treat a message edit as a contract change.

## Desktop-only and CLI messages

Plugin failures in `hide_window`, `is_autostart`, `set_autostart` are prefixed
Vietnamese sentences (*"…khởi động cùng hệ thống: …"* since the Linux build — no
longer "cùng Windows"). The server CLI prints *"Lỗi: {message}"* and exits 1.

## The frontend gate

`App.tsx` routes load and delete failures into its `error` state (`role="alert"`).
`Settings.tsx` routes every failure through `report()` into a banner shared with
`announce()`. `ExpenseForm.tsx` shows `api.errorText(err)` for a rejected save.
`Login.tsx` shows the server's sentence for a failed sign-in.

**Exception — checks made before any call:** a component may write its own
Vietnamese message when it refuses input without calling the server (amount and
category in the entry form, a blank category name, the login form's empty fields,
the password form's length/mismatch hints).

## Deliberately silent

- the remembered-category write after a save, and `hideWindow()` on Esc;
- `takePendingInput()` on mount; the window-focus category refresh;
- sign-out ignores a failed `logout` call (the session may already be gone);
- the reminder thread logs failures to stderr in English (`reminder tick failed:
  …`); a signed-out tick is not logged at all; a failed global-shortcut
  registration is one stderr line.

## No i18n

The app, the web app and the server CLI are Vietnamese-only. The NSIS installer
offers Vietnamese and English, the application does not.

## See also

- [rest-api](../interface/rest-api.md)
- [ipc-contract](../interface/ipc-contract.md)
- [testing-conventions](testing-conventions.md)
