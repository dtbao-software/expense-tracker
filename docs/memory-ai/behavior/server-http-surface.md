---
title: Server HTTP Surface - Router, Web App, Downloads, Headers
category: behavior
order: 11
purpose: How one server origin serves the API, the embedded web app with client-side routes, and the installer downloads, and which headers every response carries.
status: active
updated: 2026-11-24
source: crates/expense-server/src/lib.rs, crates/expense-server/src/web.rs:1-54, crates/expense-server/src/downloads.rs:1-126, crates/expense-server/src/state.rs, crates/expense-server/src/cli.rs:180-242, crates/expense-server/tests/web.rs
confidence: confirmed
verified_at: 2026-11-24
keywords: app, Router, nest /api, fallback, web::serve, RustEmbed, index.html, SPA fallback, Cache-Control, immutable, no-cache, downloads::list, downloads::file, safe_name, content_disposition, RFC 5987, security_headers, CSP, X-Frame-Options, nosniff, Referrer-Policy, spawn_blocking
---

# Server HTTP Surface — Router, Web App, Downloads, Headers

> One origin, three areas: `/api/...` (REST), `/downloads/<file>` (installers, public) and everything else (the React app embedded at build time, with client-side routes falling back to `index.html`); a response layer adds a same-origin CSP and three hardening headers.

## Router

`lib.rs` `app(state)`:

1. `.nest("/api", api::router().layer(renew_session_cookie))` — see
   [rest-api](../interface/rest-api.md). Inside, `api::router()` itself carries the
   `json_errors` layer (every non-JSON 4xx/5xx becomes `{ "error" }` in
   Vietnamese); outside it, `renew_session_cookie` re-sends the web cookie with a
   fresh `Max-Age` after a successful cookie-authenticated call (see
   [auth-and-sessions](auth-and-sessions.md));
2. `.route("/downloads/{name}", get(downloads::file))`;
3. `.fallback(web::serve)`;
4. `.layer(map_response(security_headers))` over all of it.

`AppState` holds the single `Mutex<Connection>`, `Config { downloads_dir,
secure_cookie }`, the `LoginLimiter`, the hashing parameters and a semaphore of
`min(CPUs, 8)` argon2 slots. DB work runs on `spawn_blocking` (see
[core-store-api](../interface/core-store-api.md)).

## Security headers

`security_headers` sets, unless a handler already set them (`entry().or_insert`):

| Header | Value |
|---|---|
| `Content-Security-Policy` | `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'` |
| `X-Content-Type-Options` | `nosniff` |
| `X-Frame-Options` | `DENY` |
| `Referrer-Policy` | `same-origin` |

`'unsafe-inline'` for styles exists because React sets per-category tints through
inline `style` attributes (`categoryHue`). A new external font, image host or API
origin would be blocked by this CSP — change it deliberately.

No CORS layer: the browser app is same-origin and the desktop app calls from Rust.

## The embedded web app (`web::serve`)

`dist/` is embedded with `rust-embed` (see
[build-and-dev-environment](../architecture/build-and-dev-environment.md)).
For a request path (leading `/` stripped, empty → `index.html`):

1. an embedded file with that path → served with its guessed MIME type;
2. else, if the last segment has **no dot** → a client-side route → `index.html`
   (or 503 *"Giao diện web chưa được build…"* when `dist/` was empty at build time);
3. else → 404 *"Không tìm thấy."* (a missing `/x.js` is a real 404).

Caching: paths under `assets/` (Vite's hashed names) get `public,
max-age=31536000, immutable`; everything else, including `index.html`, `no-cache`,
so a new server version reaches browsers on the next load.

## Downloads

Public on purpose: an installer is not secret, and a new user downloads the app
before having an account on it.

- `GET /api/downloads` (`downloads::list`): plain files directly inside
  `downloads_dir`, as `[{ name, size }]` sorted by name; names failing `safe_name`
  and non-files are skipped; a missing folder → `[]`.
- `GET /downloads/{name}` (`downloads::file`): `safe_name` first (non-empty, no
  leading `.`, none of `/ \ : NUL`, not `..`) — refused before the filesystem is
  touched; then must be a regular file; streamed with `application/octet-stream`,
  `Content-Length`, and `Content-Disposition: attachment; filename="<ASCII
  fallback>"; filename*=UTF-8''<percent-encoded>` so "Quản lý chi tiêu_…-setup.exe"
  keeps its Vietnamese name. Any failure → 404 *"Không tìm thấy tệp."*

## Lifecycle

`serve` opens the store, builds `AppState` with production argon2 costs, spawns the
hourly expired-session sweeper, binds, serves with graceful Ctrl+C shutdown. See
[server-cli](../interface/server-cli.md).

## Tests

`tests/web.rs`: `the_web_app_is_served_with_client_side_routes` (index, a deep
route, cache headers, `nosniff`, a missing asset 404),
`installers_are_listed_and_served_byte_for_byte`,
`no_downloads_folder_means_an_empty_list`; unit tests `only_plain_names_pass` and
`vietnamese_names_survive_the_header` in `downloads.rs`. They need `dist/` built
first.

## See also

- [server-deployment](../architecture/server-deployment.md)
- [auth-and-sessions](auth-and-sessions.md)
- [sign-in-and-accounts-ui](sign-in-and-accounts-ui.md) — the Downloads list in the UI
