---
title: Desktop App to Server Connection
category: behavior
order: 13
purpose: How the desktop app signs in, normalises the server address, forwards every API call with its bearer token, and reacts to a lost session or an unreachable server.
status: active
updated: 2026-11-24
source: src-tauri/src/client.rs, src-tauri/src/lib.rs:33-38, src-tauri/src/reminder.rs:93-143, src/lib/api.ts:49-98, src/lib/api.ts:132-165, src/lib/http.ts
confidence: confirmed
verified_at: 2026-11-24
keywords: Client, api_request, server_login, server_logout, connection_info, call_blocking, normalize_server_url, api_path_allowed, CallError, Unauthorized, auth-required, AUTH_REQUIRED_EVENT, error_text, unreachable, reqwest, rustls, bearer_auth, QuanLyChiTieu-Desktop
---

# Desktop App to Server Connection

> The webview never touches the network: every API call goes through the Rust command `api_request`, which checks the path, adds `Authorization: Bearer <token>` from `client.json` and turns failures into Vietnamese sentences; a 401 drops the token and emits `auth-required`.

## The `Client` state

Managed Tauri state built before the builder (see [app-startup](app-startup.md)):
a `reqwest::Client` (rustls, connect timeout 8 s, total timeout 20 s, user agent
`QuanLyChiTieu-Desktop/<version>`, **redirects disabled** — following one would
re-send the password or the bearer token to wherever it points), the `client.json` path, and the
`ClientConfig` behind a mutex (see [client-config](../data/client-config.md)).

## Server address normalisation

`normalize_server_url(input)` (used by `server_login`):

- trim; empty → *"Hãy nhập địa chỉ máy chủ."*; any inner whitespace → invalid;
- scheme `http://` / `https://` kept (case-insensitive); any other `x://` → invalid;
- no scheme → `http` for `localhost` or an IPv4 address, `https` for anything else
  (a local server speaks plain HTTP; a public one sits behind the tunnel's HTTPS);
- trailing slashes dropped; host must be ASCII alphanumeric, `.` or `-`; a port is
  1–5 digits;
- invalid → *"Địa chỉ máy chủ không hợp lệ. Ví dụ: https://chitieu.example.com"*.

So `chitieu.example.com/` → `https://chitieu.example.com`, `localhost:8787` →
`http://localhost:8787`. IPv6 literals are not accepted.

## Sign-in (`server_login`)

POST `{base}/api/auth/login` with `client: "desktop"`. The reply must be JSON:
a non-JSON 5xx is reported with `error_text`, any other non-JSON reply or a JSON
reply without both `token` and `user` → *"{base} không phải máy chủ Quản lý chi
tiêu."* (guards against typing the address of some other site). A non-2xx JSON
reply shows the server's own `error`. On success `serverUrl`, `token` and `user` are
saved and the `User` is returned. A network failure → *"Không kết nối được máy chủ
{base}. Kiểm tra mạng, hoặc máy chủ có đang chạy không."*

## Every other call (`api_request(method, path, body)`)

1. `api_path_allowed(path)`: an **allow-list** — must start with `/api/`, every
   character in `[A-Za-z0-9-._~%/]`, and no segment after `/api/` empty, `.`, `..`
   or containing `%2e` (any case). Else *"Đường dẫn API không hợp lệ."* An
   allow-list because the URL parser drops tabs and newlines before resolving dot
   segments, so a deny-list on the raw string could be walked around
   (`/api/.	./x` → `/api/../x`). The proxy cannot be steered at another host,
   a query or a non-API path.
2. `Client::call`: no token → `Unauthorized("Chưa đăng nhập máy chủ.")`; method
   parsed; JSON body attached when present; send with `bearer_auth`.
3. Response: **401** → clear `token` and `user` in `client.json` **only if the
   stored token is still the one this call sent** (a slow call, e.g. the reminder's,
   must not sign out a newer session), return `Unauthorized`; other non-2xx → `error_text`; empty 2xx body → `null`; else the
   parsed JSON (unparsable → *"Máy chủ trả về dữ liệu không đọc được."*).
4. `api_request` maps `Unauthorized` to an emitted `auth-required` event **and** a
   rejected promise with the message; `Other` to a rejected promise.

`error_text(base, status, body)` mirrors the web's `errorFromResponse`
(`src/lib/http.ts`): the server's `{ "error" }` string first; else 401 → *"Phiên
đăng nhập đã hết hạn. Hãy đăng nhập lại."*, 502–504 or 530 (Cloudflare's origin
down) → *"Không kết nối được máy chủ {base}. Máy chủ có thể đang tắt."*, anything
else → *"Máy chủ trả về lỗi {status}."* A proxy's HTML page never reaches the screen.

## Sign-out and other commands

- `server_logout`: best-effort `POST /api/auth/logout`, then clear `token` and
  `user` — the server URL stays so signing in again needs only the account.
- `connection_info`: `{ serverUrl, user }`, `user` only when a token exists; the
  frontend uses it at start (`currentUser`) and to prefill the server field.
- `reset_reminder_today`: clear `reminderLastFired` (see
  [reminder-scheduler](reminder-scheduler.md)).
- `call_blocking(app, method, path)`: for the reminder thread; runs `Client::call`
  on Tauri's async runtime and also emits `auth-required` on a 401.

## Offline behaviour

There is no local cache or queue. Without a connection every load and save fails
with the "Không kết nối được máy chủ" sentence; the entry form keeps what was typed.
The reminder skips the tick (logged to stderr) and tries again 30 s later.

## Tests

`server_urls_get_a_scheme_and_lose_trailing_slashes`,
`only_api_paths_pass_the_proxy`,
`config_round_trips_and_a_missing_or_broken_file_is_empty` (client.rs). The
network path itself has no automated test; 🟡 it has not been exercised against a
server behind a real Cloudflare Tunnel.

## See also

- [ipc-contract](../interface/ipc-contract.md)
- [auth-and-sessions](auth-and-sessions.md)
- [renderer-events](../interface/renderer-events.md)
