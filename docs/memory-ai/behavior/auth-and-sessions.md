---
title: Accounts, Passwords and Sessions
category: behavior
order: 10
purpose: How the server hashes passwords, issues and checks session tokens for web and desktop, throttles wrong passwords, and which actions end which sessions.
status: active
updated: 2026-11-24
source: crates/expense-server/src/auth.rs, crates/expense-server/src/api.rs, crates/expense-server/src/state.rs, crates/expense-server/src/lib.rs, crates/expense-server/tests/hardening.rs, crates/expense-server/src/cli.rs:124-178, crates/expense-core/src/store.rs, crates/expense-core/src/model.rs, crates/expense-server/tests/api.rs
confidence: confirmed
verified_at: 2026-11-24
keywords: argon2id, begin, succeed, LIMITER_CAPACITY, MAX_CONCURRENT_HASHES, Semaphore, verify_password, hash_password, renew_session_cookie, cookie_token, PasswordHashing, fast_for_tests, verify_blocking, dummy_hash, new_token, token_hash, SHA-256, qlct_session, HttpOnly, SameSite=Strict, Secure, Bearer, AuthUser, AdminUser, SESSION_TTL_SECS, sliding expiry, LoginLimiter, MAX_FAILURES, LOCKOUT, 429, session sweeper, change password, reset password
---

# Accounts, Passwords and Sessions

> Accounts are created only by an administrator; passwords are argon2id; a session is a random 32-byte secret the server stores only as SHA-256, carried by an `HttpOnly` cookie on the web and a bearer header on the desktop, sliding 30 days; five wrong passwords lock a username for a minute.

Describes the tree after the hardening commits `442a659` and `d913759`.

## Accounts

- No sign-up. The first admin is created on the server machine
  (`expense-server create-user <name> --admin`); after that an admin creates
  accounts from Settings → Người dùng (`POST /api/admin/users`). See
  [server-cli](../interface/server-cli.md).
- Usernames: trimmed, 1..=64 characters, no whitespace/control characters, unique
  ignoring case (`COLLATE NOCASE`). Passwords: at least 8 characters, nothing else.
- Every new account gets its own eight seeded categories and no settings.
- There is no account deletion, rename, or admin-flag change after creation.

## Passwords

`PasswordHashing` builds `Argon2id` v0x13 with the crate's default costs in
production (`fast_for_tests()` uses m=8, t=1, p=1 in tests). The stored value is the
PHC string, so verification reads its own parameters. Hashing and verifying run on
`spawn_blocking`. With **no stored hash** (unknown username) `verify_blocking` still
verifies once against a fixed dummy hash, so response time does not reveal whether
an account exists; both cases answer the same 401 *"Sai tên tài khoản hoặc mật
khẩu."*

## Tokens and how a request is authenticated

- `new_token()`: 32 bytes from `OsRng`, hex (64 chars). The `sessions` row stores
  `token_hash = hex(SHA-256(token))`; a leaked database holds no usable token.
- `request_token`: the `Authorization: Bearer <token>` header first, else the
  `qlct_session` cookie. Both clients may hit the same routes.
- `AuthUser` extractor: hash the token, `store::session_user(hash, now, now + TTL)`
  — an expired row is deleted and rejected, a live one has its `expires_at` pushed
  to now + 30 days (`SESSION_TTL_SECS`), i.e. **sliding expiry on every
  authenticated request**. No token / no live row → 401.
- `AdminUser` = `AuthUser` + `is_admin`, else 403.

## Web vs desktop sign-in

`POST /api/auth/login` with `client: "desktop"` returns the token in the body and
sets no cookie; otherwise it sets `qlct_session` (`Path=/; HttpOnly;
SameSite=Strict; Max-Age=2592000`, `Secure` when `--public-url` is https) and never
puts the token in the body, so page script cannot read it. The desktop keeps its
token in [client-config](../data/client-config.md).

**The cookie slides with the session.** `lib.rs` `renew_session_cookie` (a layer on
the `/api` router) re-sends `Set-Cookie` with a fresh `Max-Age` on every
**successful** `/api` response to a request that carried the cookie and no
`Authorization` header, unless the handler set the cookie itself (sign-in,
sign-out). A failed call (e.g. 401) renews nothing. Before `d913759` the browser
dropped the cookie 30 days after sign-in even for an active user. Tested by
`an_active_web_session_keeps_its_cookie_alive`.

## Throttling password guesses

`LoginLimiter` (`auth.rs`): an in-memory map keyed by the lower-cased, trimmed
username, shared by sign-in and password change.

1. `login` first runs `normalize_username`; a name no account can have (> 64
   characters, whitespace, empty) gets the same 401 without a hash and without a
   limiter entry (`oversized_usernames_are_refused_without_being_tracked`).
2. `begin(username)` — one locked step — refuses with 429 *"Đăng nhập sai quá nhiều
   lần. Hãy thử lại sau {n} giây."* while the name is locked, otherwise **counts the
   attempt before the password is checked**; the attempt that reaches
   `MAX_FAILURES` (5) sets `locked_until = now + LOCKOUT` (60 s) for the ones after
   it. Counting first means concurrent guesses cannot exceed five
   (`concurrent_guesses_cannot_exceed_the_lockout`).
3. A correct password calls `succeed`, which removes the entry.
4. `POST /auth/password` calls `begin(own username)` before checking the current
   password and `succeed` after, so guessing from a borrowed session is throttled by
   the same counter (`guessing_the_current_password_is_throttled_too`).

Capacity: at most `LIMITER_CAPACITY` = 10 000 names; when full and a new name
arrives, unlocked entries are dropped; if every remembered name is locked the new
attempt gets 429 *"Máy chủ đang bận. Hãy thử lại sau."* A restart forgets
everything — accepted: it buys an attacker one more minute per restart.

**Hashing concurrency:** `AppState::verify_password` / `hash_password` take a
permit from a `tokio::sync::Semaphore` of `min(available CPUs, 8)`
(`MAX_CONCURRENT_HASHES`) before running argon2 on the blocking pool, so a burst of
unauthenticated logins cannot exhaust memory (~19 MiB per run) or starve the
database's blocking threads.

## What ends a session

| Action | Sessions ended |
|---|---|
| `POST /auth/logout` | this one (row deleted, cookie cleared with `Max-Age=0`) |
| `POST /auth/password` (own change) | **all** of the user's sessions, then the current one is re-inserted — every other device is signed out |
| admin reset (`POST /admin/users/{id}/password`) or CLI `reset-password` | **all** of that user's sessions |
| 30 days without a request | expired; deleted on next use or by the hourly sweeper in `serve` |

A client that then gets 401 returns to the sign-in screen (web: listeners in
`api.ts`; desktop: the token is dropped and `auth-required` is emitted — see
[desktop-server-connection](desktop-server-connection.md)).

## Tests

`tests/hardening.rs` (the four tests named above);
`tests/api.rs`: `web_login_uses_an_httponly_cookie_and_logout_ends_it`,
`wrong_passwords_lock_the_username_for_a_minute`,
`only_admins_manage_accounts_and_a_reset_ends_sessions`,
`changing_your_own_password_keeps_only_this_session`; unit tests in `auth.rs`
(hash/verify with per-salt difference, token digests,
`five_attempts_are_admitted_then_the_name_locks_and_a_success_resets`, cookie flags) and
`store.rs` (`sessions_expire_slide_and_die_with_a_password_change`,
`usernames_are_unique_ignoring_case`).

## See also

- [rest-api](../interface/rest-api.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [sign-in-and-accounts-ui](sign-in-and-accounts-ui.md)
