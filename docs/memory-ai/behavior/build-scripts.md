---
title: Build and Dev Helper Scripts
category: behavior
order: 9
purpose: What the two Python helpers do, and which confusing failure each guard prevents.
status: active
updated: 2026-11-24
source: docs/scripts/build-release.py, docs/scripts/build-run-dev.py, src-tauri/tauri.conf.json
confidence: confirmed
verified_at: 2026-11-24
keywords: build-release.py, build-run-dev.py, app_is_running, port_in_use, make_reminder_due, dev_port, DEV_DB, NSIS_DIR, LNK1104, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
---

# Build and Dev Helper Scripts

> Two scripts that exist almost entirely for their guards: each one turns a cryptic downstream failure into a sentence you can act on.

Both derive the repo root from their own path (`parents[2]`), so they work from any
working directory; both resolve `pnpm` / `cargo` with `shutil.which` rather than
running through a shell, and reconfigure stdout/stderr to UTF-8 so Vietnamese text
survives the Windows console. Neither puts Rust on PATH: on a machine where
`cargo` lives only in `~/.cargo/bin`, the caller must add it first (the
2026-11-24 runs exported it).

## build-release.py

Stages, aborting immediately on any non-zero exit:

1. **Guard:** `quan-ly-chi-tieu.exe` must not be running (`tasklist /FI "IMAGENAME
   eq …"`). *Prevents:* a bare `LNK1104` linker error — the running exe holds a
   lock on its own file, and the linker's message never says so.
2. Snapshot the mtimes of existing `*-setup.exe` files under
   `src-tauri/target/release/bundle/nsis`.
3. Resolve `pnpm`; run `pnpm install` if `node_modules` is missing.
4. `cargo test --manifest-path src-tauri/Cargo.toml`, then `pnpm test` — both
   skipped with `--skip-tests`.
5. `pnpm build` (frontend bundle).
6. `pnpm tauri build` (NSIS installer).
7. Find the newest `*-setup.exe`; fail if none exists.
8. Print its path, size in MB, and — by comparing against the step-2 snapshot —
   whether it is actually fresh or a stale artifact from an earlier run.
9. `--open` reveals it with `explorer.exe /select,<setup>`.

| Flag | Effect |
|---|---|
| `--skip-tests` | skip stage 4 |
| `--open` | reveal the installer in Explorer afterwards |

Run on 2026-11-24: 14 cargo tests and 12 node tests passed and
`Quản lý chi tiêu_0.1.0_x64-setup.exe` (≈2.9 MB) was produced. A first attempt
failed at stage 6 because `tauri build` refuses mismatched Tauri npm/crate minors —
see [dependency-pinning](../rule/dependency-pinning.md).

## build-run-dev.py

Runs `pnpm tauri dev`, which itself starts Vite through `beforeDevCommand` and
rebuilds/restarts the app on a `src-tauri` edit. The dev database is
`src-tauri/target/debug/data.db` (`DEV_DB`).

**Guard:** before starting, probe the Vite port across *every* address
`socket.getaddrinfo("localhost", port)` returns. An IPv4-only probe would report the
port free because Vite binds `[::1]`. *Prevents:* a second dev server that dies on
`strictPort`, with the real cause buried. The port is read from `vite.config.ts`
by regex (`port:\s*(\d+)`, fallback 1430).

| Flag | Effect |
|---|---|
| `--reset-db` | delete the dev database first |
| `--autostart` | pass `--autostart` through as `tauri dev -- -- --autostart` (the first `--` is eaten by `tauri dev`) |
| `--remind-now` | force the reminder due (below) |
| `--cdp[=PORT]` | set `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<PORT>`, default 9222 |

Also: runs `pnpm install` when `node_modules` is missing. `--reset-db` together with
`--remind-now` is a hard error, checked before anything runs — the reminder
settings live in the database `--reset-db` deletes. Verified 2026-11-24:
`--cdp` brought the app up with its page on `http://127.0.0.1:9222/json`.

**`make_reminder_due()`** opens the dev database with `sqlite3` and: upserts
`reminder_time = "00:01"`, upserts `reminder_enabled = "1"`, deletes the
`reminder_last_fired` row, deletes every `expenses` row whose `spent_on` is today
(printing the count), then commits. The app should fire within 30 seconds — see
[reminder-scheduler](reminder-scheduler.md). Without a dev database it only prints
a warning and the dev run continues without the reminder setup.

## The couplings to watch

- 🟢 `make_reminder_due` writes **raw SQL against the real schema** — the
  `settings` key/value convention, the three reminder key names, and
  `expenses.spent_on`. There is no shared constant. Renaming a **key** makes the
  script keep exiting zero while silently failing to make the reminder fire;
  renaming the `settings` / `expenses` table or the `spent_on` column fails
  loudly instead (`sqlite3.OperationalError`). A schema rename should grep this
  script as a caller.
- 🟢 The port probe reads `vite.config.ts`, but `tauri.conf.json` hard-codes
  `devUrl: http://localhost:1430`. Changing the Vite port alone gives a probe that
  agrees with Vite and a webview pointed at the old, dead URL.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [settings-store](../data/settings-store.md)
