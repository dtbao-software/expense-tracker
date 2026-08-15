---
title: Application Startup
category: behavior
order: 1
purpose: The exact order run() wires the app together, and which step depends on which.
status: active
updated: 2026-08-15
source: src-tauri/src/lib.rs:9-72, src-tauri/src/main.rs
confidence: confirmed
keywords: run, setup, manage, invoke_handler, single_instance, ensure_defaults, started_by_autostart
---

# Application Startup

> Open the database and seed settings *before* Tauri exists, then register plugins, managed state, and only in `setup` build the tray and start the scheduler.

## What it does

1. `main.rs` calls `quan_ly_chi_tieu_lib::run()`. On Windows release builds it also
   suppresses the console window; that is all it does.
2. Resolve `db::db_path()` and `db::open()` it. Both are `.expect(...)` — a
   database that cannot be opened aborts startup with a Vietnamese panic message
   rather than starting a broken app.
3. `reminder::ensure_defaults(&conn)` seeds `reminder_time` and `reminder_enabled`
   if absent. This runs before anything else can read them.
4. Compute `started_by_autostart` by scanning argv for `--autostart`.
5. Build `tauri::Builder::default()` and register plugins in order:
   - `tauri_plugin_single_instance` (desktop only) — its callback calls
     `reminder::show_window`, so a second launch raises the existing window
     instead of opening a second process against the same database file.
   - `tauri_plugin_opener`
   - `tauri_plugin_notification`
   - `tauri_plugin_autostart` with `MacosLauncher::LaunchAgent` and args
     `["--autostart"]`.
6. `.manage()` three pieces of state: `Db(Mutex<Connection>)`,
   `PendingInput(AtomicBool)`, `FireLock(Mutex<()>)`.
7. `.setup(...)`:
   - build the tray;
   - show the window **unless** `started_by_autostart`;
   - spawn the reminder thread.
8. `.on_window_event` intercepts `CloseRequested` to hide instead of close.
9. `.invoke_handler` registers all thirteen commands.
10. `.run(tauri::generate_context!())`.

## Why the order matters

- Settings are seeded at step 3, before the scheduler spawned at step 7 can read
  them, so the first tick never sees a half-configured reminder.
- Managed state is registered before `setup`, because `setup` spawns a thread that
  immediately reaches for `Db` and `FireLock`.
- Single-instance is registered first among the plugins; it is the guard that keeps
  two processes from sharing one SQLite file.

## Edge cases

- **Started at login (`--autostart`).** The window stays hidden. The user sees only
  the tray icon until the reminder fires or they click the tray.
- **Second launch.** The single-instance callback raises the first window. The
  second process exits; it never opens the database.
- **Unopenable database.** Startup panics with a Vietnamese message. There is no
  degraded read-only mode. See [sqlite-schema](../data/sqlite-schema.md) for the
  install-location cause.

## See also

- [reminder-scheduler](reminder-scheduler.md)
- [tray-and-window-lifecycle](tray-and-window-lifecycle.md)
- [cli-flags-and-env](../interface/cli-flags-and-env.md)
