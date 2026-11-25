---
title: Testing Conventions
category: rule
order: 7
purpose: Where tests live, what they run against, and what they deliberately assert on.
status: active
updated: 2026-11-24
source: crates/expense-core/src/store.rs, crates/expense-core/src/model.rs, crates/expense-core/src/legacy.rs, crates/expense-server/src/auth.rs, crates/expense-server/src/error.rs, crates/expense-server/src/downloads.rs:128-159, crates/expense-server/tests/api.rs, crates/expense-server/tests/web.rs, crates/expense-server/tests/hardening.rs, src-tauri/src/client.rs, src-tauri/src/reminder.rs:238-311, src/lib/quick-entry.test.js, src/lib/format.test.js, src/lib/http.test.js, src/lib/downloads.test.js, package.json, tsconfig.json
confidence: confirmed
verified_at: 2026-11-24
keywords: cargo test --workspace, cfg(test), open_in_memory, mem(), legacy_fixture, fast_for_tests, tower oneshot, http-body-util, tests/api.rs, tests/web.rs, tests/hardening.rs, node:test, node --test, type stripping, assert contains
---

# Testing Conventions

> Rust unit tests beside the code against in-memory SQLite and pure functions, plus HTTP-level integration tests that drive the axum router in-process; plain `node:test` for the frontend's pure helpers. No framework, no mocks.

## What exists (run 2026-11-24 on `e63a586`)

**Rust — `cargo test --workspace`: 54, all passing.**

| Where | Count | Covers |
|---|---|---|
| `expense-core` (`model.rs`, `store.rs`, `legacy.rs`) | 19 | date validity, username rules, camelCase JSON; seeding, month totals, validation incl. `MAX_AMOUNT`, duplicates, delete guard, settings, **cross-user isolation**, sessions (expire, slide, die on password change), case-insensitive usernames, refusing a v0.1.0 file; the import (row mapping, non-empty account, wrong file) |
| `expense-server` unit (`auth.rs`, `error.rs`, `downloads.rs`) | 7 | argon2 hash/verify, token digests, limiter, cookie flags, store-message → status mapping, safe file names, RFC 5987 header |
| `tests/api.rs` | 9 | health public / data needs a session, web cookie login + logout, lockout, expense round trip, categories + settings CRUD, other users' rows 404, admin-only account management + reset ends sessions, own password change keeps only this session, unknown routes JSON 404 |
| `tests/web.rs` | 3 | embedded app + client-side routes + cache and security headers; installers listed and served byte for byte; no downloads folder → `[]` |
| `tests/hardening.rs` | 6 | concurrent guesses cannot exceed the lockout, oversized usernames not tracked, the web cookie renews, current-password guessing throttled, framework errors are Vietnamese JSON, amounts past the limit refused |
| desktop (`client.rs`, `reminder.rs`) | 10 | URL normalisation, proxy path allow-list, `client.json` round trip; `should_remind` truth table, `parse_hhmm`, read-time reminder defaults |

**Frontend — `pnpm test`: 25, all passing.** `quick-entry.test.js` 12,
`format.test.js` 4 (`dayLabel`), `http.test.js` 6 (`apiPath`, `errorFromResponse`
incl. Cloudflare 530 and HTML bodies, `NETWORK_ERROR`), `downloads.test.js` 3
(platform labels, `fileSize`, platform-first order).

## The conventions

1. **Test the plain functions, not the wrappers.** Store functions take
   `&Connection` + user id; reminder decisions take values. Tauri commands and the
   tick need an `AppHandle` and are not unit-tested.
2. **Store fixture:** `store::tests::mem()` = `open_in_memory()` + `init_schema`,
   with `user(conn, name)` and `category_id(conn, user, name)` helpers; the legacy
   tests write a real v0.1.0 file (`legacy_fixture`, temp dir, unique name).
3. **HTTP tests run the real router in-process**: build `AppState` over an
   in-memory DB with `PasswordHashing::fast_for_tests()` (same scheme, tiny cost),
   call `expense_server::app(state)` with `tower::ServiceExt::oneshot`, read bodies
   with `http-body-util`. No socket, no running server.
4. **`dist/` must exist** before `cargo test --workspace` (`tests/web.rs` reads the
   embedded `index.html`; its failure message says to run `pnpm build`). CI, the
   release workflow and `build-release.py` build the frontend first.
5. **Where wording matters, assert the Vietnamese text** with `contains` — the
   delete guard ("Không thể xóa"), duplicates ("đã tồn tại"), not-found ("Không tìm
   thấy"), the `import-db` hint. Those phrases also drive HTTP statuses
   (`ApiError::from_store`), so a reword can fail tests twice.
6. **Frontend tests are plain `.js` importing the `.ts` module** through Node's type
   stripping (Node ≥ 22.18). The modules under test (`quick-entry.ts`, `format.ts`,
   `http.ts`, `downloads.ts`) must stay import-free and type-strippable; `tsc` never
   sees the tests (`allowJs` off). The `test` script's glob is quoted.

## Gaps

- 🔴 `compactVnd` (≥ 10M defect) still has no test — see
  [date-and-money-formats](../data/date-and-money-formats.md).
- 🔴 No React component tests; no end-to-end run of the web app or the desktop
  app against a server in CI.
- 🔴 The desktop network path (`Client::call`, `server_login`, 401 handling,
  `auth-required`) and the reminder tick have no automated test.
- 🟡 Route strings in `src/lib/api.ts` are hand-written; a typo fails only at
  runtime (the server answers JSON 404 *"Không có API này."*).

## See also

- [ci-pipeline](ci-pipeline.md)
- [vietnamese-error-strings](vietnamese-error-strings.md)
- [core-store-api](../interface/core-store-api.md)
