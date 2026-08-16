---
title: Application Startup
category: behavior
order: 1
purpose: The exact order main.js wires the app together, and which step depends on which.
status: active
updated: 2026-08-16
source: electron/main.js:226-275
confidence: confirmed
keywords: requestSingleInstanceLock, second-instance, setAppUserModelId, whenReady, ensureDefaults, startedByAutostart, window-all-closed, before-quit
---

# Application Startup

> Take the single-instance lock *before* anything else, then inside `whenReady` open the database and seed settings before the window, the tray or the scheduler exist.

## What it does

At module load, before `whenReady`:

1. `app.requestSingleInstanceLock()`. If it fails, `app.quit()` and nothing else
   runs — the second process never opens the database file. If it succeeds,
   register `second-instance` → `showWindow`, so a second launch raises the
   existing window.
2. `app.setAppUserModelId("com.dtbao.quanlychitieu")`. Without it Windows
   attributes the toast to `electron.app.Electron` and can suppress it outright.
3. Compute `startedByAutostart` from `process.argv.includes("--autostart")`.

Then inside `app.whenReady()`:

4. `db.open(dbPath())` and `ensureDefaults()`, in a `try`. A database that cannot
   be opened shows `dialog.showErrorBox` with the Vietnamese message and calls
   `app.exit(1)` — no window, no tray, no degraded mode.
5. `Menu.setApplicationMenu(null)`.
6. `registerHandlers()` — all fifteen `ipcMain.handle` channels.
7. `createWindow()` — hidden (`show: false`), with the `close` → hide interceptor
   attached, then `loadFile` or `loadURL` depending on `app.isPackaged`.
8. `buildTray()`.
9. `showWindow()` **unless** `startedByAutostart`.
10. `startScheduler()` — one immediate tick, then `setInterval` every 30 s.

Two lifecycle handlers close it out: `window-all-closed` is bound to a **no-op** so
a tray app is not killed when its window goes away, and `before-quit` sets the
`quitting` flag so the close interceptor lets the real exit through.

## Why the order matters

- The single-instance lock is taken first, before the database is opened at all. It
  is the guard that keeps two processes from sharing one SQLite file.
- Settings are seeded at step 4, before the scheduler started at step 10 can read
  them, so the first tick never sees a half-configured reminder.
- `registerHandlers()` runs before `createWindow()`: the renderer calls
  `takePendingInput` and `listCategories` as soon as React mounts, and a channel
  registered late would reject with "No handler registered".
- `createWindow()` runs before `startScheduler()`: the first tick can call
  `openInput()`, which needs `win` to exist.

## Edge cases

- **Started at login (`--autostart`).** The window stays hidden. The user sees only
  the tray icon until the reminder fires or they click the tray.
- **Second launch.** The `second-instance` handler raises the first window. The
  second process quits; it never opens the database.
- **Unopenable database.** An error dialog, then exit code 1. See
  [sqlite-schema](../data/sqlite-schema.md) for the install-location cause.
- 🟡 **`window-all-closed` as a no-op** rather than omitted. Electron's default
  would quit the app on Windows, which is exactly wrong for a tray-resident app.
  Since the close interceptor hides instead of closing, this handler should never
  actually fire — it is a guard, not a path.

## See also

- [reminder-scheduler](reminder-scheduler.md)
- [tray-and-window-lifecycle](tray-and-window-lifecycle.md)
- [cli-flags-and-env](../interface/cli-flags-and-env.md)
