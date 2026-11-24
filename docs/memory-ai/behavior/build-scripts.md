---
title: Build and Dev Helper Scripts
category: behavior
order: 9
purpose: What the Python helpers for dev runs and Windows release builds do, including the local dev server, and which confusing failure each guard prevents.
status: active
updated: 2026-11-24
source: docs/scripts/build-release.py, docs/scripts/build-run-dev.py, src-tauri/tauri.conf.json, vite.config.ts
confidence: confirmed
verified_at: 2026-11-24
keywords: build-release.py, build-run-dev.py, is_running, port_in_use, start_dev_server, make_reminder_due, client_config_path, dev_port, DEV_DB, DEV_SERVER_DIR, target/dev-server, dev-password, --no-server, --skip-server, package_server, workspace_version, NSIS_DIR, LNK1104, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
---

# Build and Dev Helper Scripts

> `build-run-dev.py` runs the desktop app against a local dev server it starts itself; `build-release.py` builds the Windows installer and the Windows server zip. Both exist largely for their guards.

Both derive the repo root from their own path (`parents[2]`), resolve `pnpm` /
`cargo` with `shutil.which` (no shell), and reconfigure stdout/stderr to UTF-8 for
Vietnamese output. Neither puts Rust on PATH (`~/.cargo/bin` on the owner's machine
must be added by the caller).

## build-run-dev.py

1. Refuse `--reset-db` with `--remind-now` (the reminder settings live in the data
   `--reset-db` deletes) and either of them with `--no-server`.
2. **Guard:** probe the Vite port (read from `vite.config.ts`, fallback 1430) on every
   address `localhost` resolves to — Vite binds `[::1]`, an IPv4-only probe would
   miss it. *Prevents:* a second run dying on `strictPort` with the cause buried.
3. `pnpm install` if `node_modules` is missing; `--reset-db` removes
   `target/dev-server/data`; `--remind-now` runs `make_reminder_due()`.
4. Unless `--no-server`: `start_dev_server()` — if something already listens on
   `127.0.0.1:8787` it is reused; otherwise `cargo build -p expense-server`, create
   `target/dev-server/downloads`, on a fresh database run
   `create-user dev --admin --password-stdin` with the dev password `dev-password`,
   start `serve --data target/dev-server/data --downloads target/dev-server/downloads`
   and wait up to 5 s for the port (an early exit fails the run).
5. `pnpm tauri dev` (with `-- -- --autostart` for `--autostart`, and
   `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<PORT>` for
   `--cdp[=PORT]`, default 9222).
6. On exit or Ctrl+C the dev server it started is terminated.

In the app, connect to `http://127.0.0.1:8787` as `dev`. The connection is stored in
the real per-user `client.json`, shared with an installed copy of the app.

| Flag | Effect |
|---|---|
| `--reset-db` | delete the dev server's data first |
| `--autostart` | start hidden in the tray |
| `--remind-now` | make the reminder due (below) |
| `--cdp[=PORT]` | expose WebView2 DevTools |
| `--no-server` | do not start the dev server (use your own) |

**`make_reminder_due()`** (needs an existing dev database, else a warning): with
`sqlite3` on `target/dev-server/data/server.db`, upsert `reminder_time = "00:01"` and
`reminder_enabled = "1"` for **every** user, delete every expense dated today (all
users), commit; then set `reminderLastFired` to `""` in `client.json`
(`client_config_path()` mirrors Tauri's config dir: `%APPDATA%`, macOS Application
Support, or `$XDG_CONFIG_HOME`/`~/.config`, plus the `identifier`). The reminder fires
within 30 s of signing in.

## build-release.py (Windows)

1. **Guards:** `quan-ly-chi-tieu.exe` must not run, and unless `--skip-server`
   neither may `expense-server.exe` (`tasklist`). *Prevents:* a bare `LNK1104` — a
   running exe locks its own file.
2. Snapshot mtimes of `target/release/bundle/nsis/*-setup.exe`.
3. `pnpm install` if needed; **`pnpm build` first** (the server tests serve the
   embedded web app); then `cargo test --workspace` and `pnpm test` unless
   `--skip-tests`.
4. `pnpm tauri build` → NSIS setup; fail if none; compare with the snapshot to say
   whether it is fresh.
5. Unless `--skip-server`, `package_server(setup)`: `cargo build --release -p
   expense-server`, stage `target/release/package/expense-server-<v>-windows-x86_64/`
   with the exe, `downloads/<setup>`, `deploy/` and `README-server.md`, zip it. The
   version comes from `[workspace.package]` (`workspace_version()`).
6. Print paths and sizes; `--open` reveals the result in Explorer.

The Linux app and server are only built by the release workflow.

## Couplings to watch

- 🟢 `make_reminder_due` writes raw SQL against the server schema (`settings(user_id,
  key, value)` with its `ON CONFLICT(user_id, key)`, `expenses.spent_on`, the two
  reminder key strings) and the `reminderLastFired` JSON key. Renaming a key keeps it
  exiting zero while the reminder silently does not fire; renaming a table or column
  fails loudly.
- 🟢 The port probe reads `vite.config.ts`, but `tauri.conf.json` hard-codes
  `devUrl` 1430, and the dev server address `127.0.0.1:8787` is duplicated in the
  script, the Vite proxy and the server's `--bind` default.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md)
- [server-deployment](../architecture/server-deployment.md)
- [settings-store](../data/settings-store.md)
