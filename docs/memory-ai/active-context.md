---
title: Active Context
updated: 2026-12-10
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

On `developing` (owner's choice: no branch), after v0.5.0: four owner requests of
2026-12-10 delivered in `0765d43`..`e55555b`, committed, not pushed — a Stats tab
with charts, a month comparison, Claude reconciliation over MCP, and a monthly
bank statement reminder. Unreleased, under `## [Unreleased]` in `CHANGELOG.md`.
Session record: [sessions/7f012268cd738a29bc876ae6.md](sessions/7f012268cd738a29bc876ae6.md).

## Recent changes (`0765d43`..`e55555b`)

- `/mcp` (rmcp 3.13, stateless) opened by personal access tokens; schema v3
  `access_tokens`; read, write and `reconcile_statement` tools —
  [behavior/mcp-server.md](behavior/mcp-server.md).
- `GET /api/stats/days|months|categories/{from}/{to}` —
  [interface/rest-api.md](interface/rest-api.md).
- "Thống kê" tab: chart over five ranges + month comparison —
  [behavior/stats-view.md](behavior/stats-view.md).
- Statement reminder (web strip, desktop notification, Settings) —
  [behavior/statement-reminder.md](behavior/statement-reminder.md).
- Fixed `compactVnd` dropping zeros of whole tens of millions.
- Review fixes: maximum matching in reconcile, stale-response guards in the
  Stats tab, reminder-day parsing aligned between TS and Rust.

## Earlier: v0.2.0–v0.5.0 (see CHANGELOG)

- Change log, frequent-amount chips, undo, apple-design pass (`977cfab`..`d1fb0e1`);
  then 0.3–0.5 releases (install commands, `chitieu.local`) — 🟡 not reviewed into
  memory; the sync baseline is still `d1fb0e1`.

## Earlier: the server split (`ecff40d`..`e63a586`)

- Root Cargo workspace; version in `[workspace.package]` —
  [rule/release-process.md](rule/release-process.md).
- `crates/expense-core` (model, multi-user store, legacy import) —
  [interface/core-store-api.md](interface/core-store-api.md),
  [data/sqlite-schema.md](data/sqlite-schema.md),
  [behavior/legacy-import.md](behavior/legacy-import.md).
- `crates/expense-server` (REST, auth, embedded web, downloads, CLI) —
  [interface/rest-api.md](interface/rest-api.md),
  [behavior/auth-and-sessions.md](behavior/auth-and-sessions.md),
  [behavior/server-http-surface.md](behavior/server-http-surface.md),
  [interface/server-cli.md](interface/server-cli.md),
  [architecture/server-deployment.md](architecture/server-deployment.md).
- Hardening: attempts counted before the password check (also for password
  change), argon2 concurrency cap, cookie renewal, JSON errors for framework
  rejections, generic 5xx text, poisoned-mutex recovery, `MAX_AMOUNT` on the server,
  atomic import check, proxy path allow-list, no redirects, 401 clears only the
  sending token, `client.json` 0600.
- Desktop: `db.rs` deleted; `client.rs` proxy + `client.json` —
  [behavior/desktop-server-connection.md](behavior/desktop-server-connection.md),
  [data/client-config.md](data/client-config.md); reminder reads the server.
- Frontend: one REST path table with two transports, Login/Account/Users/Downloads,
  phone layout, reload on focus —
  [interface/ipc-contract.md](interface/ipc-contract.md),
  [behavior/sign-in-and-accounts-ui.md](behavior/sign-in-and-accounts-ui.md).
- Linux bundles, Linux CI job, three-product release workflow —
  [rule/ci-pipeline.md](rule/ci-pipeline.md).

## Open, recorded as state (not done)

- `release.yml` has not run — needs the `v0.2.0` tag.
- Linux CI is green on `a59939a` and on the hardening commits (`e63a586`).
- The quick-tunnel check passed over real HTTPS; a named-tunnel deployment per the
  guide has not been done.
- `tauri-plugin-opener` crate, `@tauri-apps/plugin-opener` and `opener:default`
  are unused by the frontend but left in place.
- The web app and the desktop app were walked against a real local server; see
  [progress.md](progress.md).

## Open from this round

- Not pushed; `developing` is protected from auto-push.
- The desktop statement notification was not seen live (`tauri dev` not run);
  only its pure rule is tested.
- `/mcp` was exercised with curl and the integration tests, not yet from a real
  Claude Code session.
- Schema v3: a 0.5.0 server refuses the upgraded database; deploy server and apps
  together, no rollback of the server.
- `/mcp` disables rmcp's Host allow-list on purpose (bearer token required).

## Next steps

1. Owner: connect Claude Code with the token command from Settings and reconcile
   a real statement; run the desktop app to see the monthly notification.
2. Review the 0.3–0.5 changes into memory, then `sync-mark`.
3. Push / release when the owner decides.

## Active decisions

- **Bank reconciliation is Claude's job over MCP**, not an in-app upload; the
  server never stores a statement. Tokens open `/mcp` only, sessions `/api` only.

- **The server owns the data; clients hold only a session.** The desktop webview
  never talks to the network; Rust proxies `/api` with a bearer token.
- **Web sessions live in an `HttpOnly` cookie, never in page script.**
- **One version for all three products** in `[workspace.package]`.
- **Accounts only by an admin**; no sign-up, no self-service reset.
- **Behind a Cloudflare Tunnel**, the server binds `127.0.0.1` and stays plain HTTP.
- **The desktop identity stays v0.1.0's** (`com.dtbao.quanlychitieu`), now also
  naming the `client.json` folder.
- **Input time is the product metric** — [rule/fast-entry-goal.md](rule/fast-entry-goal.md).
- **UI work goes through the two design skills and the kit** —
  [rule/ui-design-skills.md](rule/ui-design-skills.md), [rule/ui-kit.md](rule/ui-kit.md).
- **Tauri npm packages move with the crates** — [rule/dependency-pinning.md](rule/dependency-pinning.md).
- **Store functions take `&Connection` + user id; handlers only forward.**
