---
title: Build and Dev Helper Scripts
category: behavior
order: 9
purpose: What the two Python helpers do, and which confusing failure each guard prevents.
status: active
updated: 2026-08-15
source: docs/scripts/build-release.py, docs/scripts/build-run-dev.py
confidence: confirmed
keywords: build-release.py, build-run-dev.py, app_is_running, port_in_use, make_reminder_due, LNK1104, dev_port
---

# Build and Dev Helper Scripts

> Two scripts that exist almost entirely for their guards: each one turns a cryptic downstream failure into a sentence you can act on.

Both derive the repo root from their own path (`parents[2]`), so they work from any
working directory, and both resolve `pnpm` / `cargo` with `shutil.which` rather than
running through a shell.

## build-release.py

Stages, aborting immediately on any non-zero exit:

1. **Guard:** check `quan-ly-chi-tieu.exe` is not already running (`tasklist /FI
   IMAGENAME eq …`). *Prevents:* a bare `LNK1104` linker error — the running exe
   holds a lock on its own file, and the linker's message never says so.
2. Snapshot the mtimes of existing `*-setup.exe` files under the NSIS output dir.
3. Resolve `pnpm`; run `pnpm install` if `node_modules` is missing.
4. `cargo test --manifest-path src-tauri/Cargo.toml` — skipped with `--skip-tests`.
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

## build-run-dev.py

The dev port is **read live** from `vite.config.ts` by regex (`port:\s*(\d+)`,
fallback 1430), so the script cannot drift from the real config. The dev database is
`src-tauri/target/debug/data.db`.

**Guard:** before starting, probe the port across *every* address
`socket.getaddrinfo("localhost", port)` returns. An IPv4-only probe would report the
port free because Vite binds `[::1]`. *Prevents:* starting a second dev server that
dies on `strictPort`, with the real cause buried.

| Flag | Effect |
|---|---|
| `--reset-db` | delete the dev database first |
| `--autostart` | pass `--autostart` through as `tauri dev -- -- --autostart` (the first `--` is eaten by `tauri dev`) |
| `--remind-now` | force the reminder due (below); requires an existing dev database |
| `--cdp[=PORT]` | set `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<PORT>`, default 9222 |

`--reset-db` and `--remind-now` together is a hard error, checked before anything
runs: the reminder settings live in the database that `--reset-db` deletes.

**`make_reminder_due()`** opens the dev database with `sqlite3` and, in one
transaction: upserts `reminder_time = "00:01"`, upserts `reminder_enabled = "1"`,
deletes the `reminder_last_fired` row, and deletes every `expenses` row whose
`spent_on` is today (printing the count). The app should then fire within 30
seconds — see [reminder-scheduler](reminder-scheduler.md).

## The coupling to watch

🟡 `make_reminder_due` writes **raw SQL against the real schema** — the `settings`
key/value convention, the three reminder key names, and `expenses.spent_on`. There
is no shared constant and no schema-version check between this script and
`src-tauri/src/db.rs`. Rename any of them and the script keeps exiting zero while
silently failing to make the reminder fire. A schema rename should grep
`docs/scripts/build-run-dev.py` as a caller.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [settings-store](../data/settings-store.md)
