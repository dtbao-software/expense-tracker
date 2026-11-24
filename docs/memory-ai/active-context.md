---
title: Active Context
updated: 2026-11-24
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

The **server split (0.2.0)** on `feat/server-split`: the data moved from the desktop
app's local SQLite to a standalone server with accounts; the same React app runs in
the browser and in the desktop app (now also for Linux). Version bumped to 0.2.0
(`c3a2f14`), changelog section written, **not tagged and not released**. A security
hardening pass followed (`442a659`..`e63a586`). The UI redesign that was
uncommitted at the last checkpoint is committed (`7701dbc`..`364162c`).

## Recent changes (`ecff40d`..`e63a586`)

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
- Linux CI is green on `a59939a`; the hardening commits (`e63a586`) were pushed for
  their own CI run.
- The Cloudflare quick-tunnel check was not run; the deployment guide is unexecuted.
- `tauri-plugin-opener` crate, `@tauri-apps/plugin-opener` and `opener:default`
  are unused by the frontend but left in place.
- The web app and the desktop app were walked against a real local server; see
  [progress.md](progress.md).

## Next steps

1. Run the quick tunnel (owner's consent: it exposes the server publicly) and the
   web app on a real phone.
2. Import a copy of the real v0.1.0 `data.db` into a test account.
3. Merge `feat/server-split` into `developing`; tag `v0.2.0` (owner's call) and
   check the release assets.
4. Decide on the opener plugin.

## Active decisions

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
