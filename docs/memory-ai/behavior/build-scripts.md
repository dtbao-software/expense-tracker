---
title: Build and Dev Helper Scripts
category: behavior
order: 9
purpose: What the two Python helpers do, and which confusing failure each guard prevents.
status: active
updated: 2026-11-24
source: docs/scripts/build-release.py, docs/scripts/build-run-dev.py, electron/main.js:41, vite.config.ts
confidence: confirmed
verified_at: 2026-11-24
keywords: build-release.py, build-run-dev.py, app_is_running, port_in_use, wait_for_vite, make_reminder_due, dev_port, dev-data.db
---

# Build and Dev Helper Scripts

> Two scripts that exist almost entirely for their guards: each one turns a cryptic downstream failure into a sentence you can act on.

Both derive the repo root from their own path (`parents[2]`), so they work from any
working directory, and both resolve `pnpm` with `shutil.which` rather than running
through a shell.

## build-release.py

Stages, aborting immediately on any non-zero exit:

1. **Guard:** check `expense-tracker.exe` is not already running (`tasklist /FI
   IMAGENAME eq …`). *Prevents:* electron-builder failing mid-package on a locked
   file, because the previous build's `release/win-unpacked/expense-tracker.exe`
   is still executing.
2. Snapshot the mtimes of existing `release/*-setup.exe` files.
3. Resolve `pnpm`; run `pnpm install` if `node_modules` is missing.
4. `pnpm test` (`node --test`) — skipped with `--skip-tests`.
5. `pnpm build` (frontend bundle).
6. `pnpm exec electron-builder --win` (NSIS installer).
7. Find the newest `release/*-setup.exe`; fail if none exists.
8. Print its path, size in MB, and — by comparing against the step-2 snapshot —
   whether it is actually fresh or a stale artifact from an earlier run.
9. `--open` reveals it with `explorer.exe /select,<setup>`.

| Flag | Effect |
|---|---|
| `--skip-tests` | skip stage 4 |
| `--open` | reveal the installer in Explorer afterwards |

## build-run-dev.py

This script now runs **both halves of the dev loop**, which the Tauri CLI used to do
via `beforeDevCommand`. It starts `pnpm dev` as a child, waits for the port, runs
Electron against it in the foreground, and terminates Vite in a `finally` block
(escalating to `kill()` after a 5 s grace). Before that it runs `pnpm install` when
`node_modules` is missing, and stops with an error when
`node_modules/.bin/electron.cmd` does not exist.

The dev port is **read live** from `vite.config.ts` by regex (`port:\s*(\d+)`,
fallback 1430), so the script's own probe and wait cannot drift from the real
config. The dev database is
`dev-data.db` at the repo root — the same path `electron/main.js` uses whenever
`app.isPackaged` is false.

**Guard 1:** before starting, probe the port across *every* address
`socket.getaddrinfo("localhost", port)` returns. An IPv4-only probe would report the
port free because Vite binds `[::1]`. *Prevents:* starting a second dev server that
dies on `strictPort`, with the real cause buried.

**Guard 2:** `wait_for_vite` polls the same probe for up to 60 s and, on each pass,
checks whether the Vite child has already exited. *Prevents:* Electron opening a
window on a dead URL and showing a blank page — the symptom that looks like a
frontend bug and is not.

**What the probe does not cover — the hard-coded 1430.** Electron does not learn
the port from the script: `electron/main.js` loads `ELECTRON_RENDERER_URL` and
falls back to a literal `http://localhost:1430`, and the script sets no
`ELECTRON_RENDERER_URL` (it passes its own environment through unchanged). Change
the port in `vite.config.ts` and both guards follow the new port and pass, while
Electron still loads 1430 and opens a blank window. The only link between the two
numbers is a comment in `vite.config.ts`.

| Flag | Effect |
|---|---|
| `--reset-db` | delete `dev-data.db` first |
| `--autostart` | append `--autostart` to the Electron command line |
| `--remind-now` | force the reminder due (below); needs an existing dev database |
| `--cdp[=PORT]` | append `--remote-debugging-port=<PORT>`, default 9222 |

`--reset-db` and `--remind-now` together is a hard error, checked before anything
runs: the reminder settings live in the database that `--reset-db` deletes.

Without a dev database, `--remind-now` prints a warning (*"no dev database yet"*)
and skips the reminder setup; the dev run itself still continues.

**`make_reminder_due()`** opens the dev database with `sqlite3` and, in one
transaction: upserts `reminder_time = "00:01"`, upserts `reminder_enabled = "1"`,
deletes the `reminder_last_fired` row, and deletes every `expenses` row whose
`spent_on` is today (printing the count). The app should then fire within 30
seconds — see [reminder-scheduler](reminder-scheduler.md).

## The coupling to watch

🟢 `make_reminder_due` writes **raw SQL against the real schema** — the `settings`
key/value convention, the three reminder key names, and `expenses.spent_on`. There
is no shared constant and no schema-version check between this script and
`electron/db.js`. Rename a reminder **key** and the script keeps exiting zero while
silently failing to make the reminder fire. Rename the `settings` or `expenses`
**table**, or a column it names, and `sqlite3` raises instead, so the script stops
with a traceback and a non-zero exit before the dev run starts. A schema rename
should grep `docs/scripts/build-run-dev.py` as a caller.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md)
- [sqlite-schema](../data/sqlite-schema.md)
- [settings-store](../data/settings-store.md)
