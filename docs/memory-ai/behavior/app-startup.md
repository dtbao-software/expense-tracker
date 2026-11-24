---
title: Application Startup
category: behavior
order: 1
purpose: The exact order run() wires the app together, and which step depends on which.
status: active
updated: 2026-11-24
source: src-tauri/src/main.rs, src-tauri/src/lib.rs:8-33, src-tauri/src/lib.rs:35-69, src-tauri/src/lib.rs:71-136
confidence: inferred
verified_at: 2026-11-24
keywords: run, main.rs, windows_subsystem, db_path, ensure_defaults, started_by_autostart, single_instance, register_quick_entry, manage, setup, on_window_event, generate_handler
---

# Application Startup

> Open the database and seed settings *before* Tauri exists, then register plugins and managed state, and only in `setup` build the tray, register the global shortcut and start the scheduler.

## What it does

1. `main.rs` calls `quan_ly_chi_tieu_lib::run()`. In release builds it also sets
   `windows_subsystem = "windows"`, so there is no console window; that is all it
   does.
2. `open_database()` resolves `db::db_path()` and `db::open()`s it. Any failure
   goes to `fatal`: the Vietnamese message is shown in a `MessageBoxW` titled
   "Quản lý chi tiêu" and the process exits with code 1 — a release build has no
   console and there is no window yet, so a message box is the only place the user
   can read why.
3. Still inside `open_database()`, `reminder::ensure_defaults(&conn)` seeds
   `reminder_time` and `reminder_enabled` if absent (a failure also goes to
   `fatal`). This runs before anything else can read them.
4. Compute `started_by_autostart` by scanning argv for `--autostart`.
5. Build `tauri::Builder::default()` and register plugins in order:
   - `tauri_plugin_single_instance` (desktop only) — its callback calls
     `reminder::show_window`, so a second launch raises the existing window instead
     of opening a second process against the same database file;
   - `tauri_plugin_opener`;
   - `tauri_plugin_notification`;
   - `tauri_plugin_autostart` with `MacosLauncher::LaunchAgent` and args
     `["--autostart"]`.
6. `.manage()` three pieces of state: `Db(Mutex<Connection>)`,
   `PendingInput(AtomicBool)`, `FireLock(Mutex<()>)`.
7. `.setup(...)`:
   - build the tray (`reminder::build_tray`, `?` — a tray failure fails setup);
   - `register_quick_entry` (desktop only): add the global-shortcut plugin and
     register `ctrl+alt+n` → `reminder::open_input` on Pressed; any failure is
     printed with `eprintln!` and startup continues without the shortcut;
   - show the window **unless** `started_by_autostart`;
   - spawn the reminder thread.
8. `.on_window_event` intercepts `CloseRequested` to hide instead of close.
9. `.invoke_handler` registers all fourteen commands.
10. `.run(tauri::generate_context!())`.

## Why the order matters

- Settings are seeded at step 3, before the scheduler spawned at step 7 can read
  them, so the first tick never sees a half-configured reminder.
- Managed state is registered before `setup`, because `setup` spawns a thread that
  immediately reaches for `Db` and `FireLock`, and the shortcut handler reaches for
  `PendingInput`.
- Single-instance is registered first among the plugins; it is the guard that keeps
  two processes from sharing one SQLite file. Verified 2026-11-24: launching the
  dev exe a second time exited with code 0 and made the first instance's hidden
  window visible.
- The global-shortcut plugin is added inside `setup` (through `app.plugin(...)`)
  rather than on the builder, so a registration failure can be logged and
  tolerated instead of failing the whole build chain.

## Edge cases

- **Started at login (`--autostart`).** The window stays hidden. The user sees only
  the tray icon until the reminder fires, they click the tray, or they press
  `Ctrl+Alt+N`.
- **Second launch.** The single-instance callback raises the first window; the
  second process exits without opening the database.
- **`Ctrl+Alt+N` owned by another app.** Registration fails, one line goes to
  stderr, the app runs without the shortcut. The entry form's hint still advertises
  it — see [tray-and-window-lifecycle](tray-and-window-lifecycle.md).
- **Unopenable database.** A message box titled "Quản lý chi tiêu" shows the
  Vietnamese message from `db::open` (it names the folder and suggests reinstalling
  elsewhere); closing it exits with code 1. Verified on 2026-11-24 by running the
  debug exe from a folder where `data.db` is a directory: before `da9c484` the
  process died with exit 101 and no dialog, after it the dialog appeared. See
  [sqlite-schema](../data/sqlite-schema.md) for the install-location cause.

## See also

- [reminder-scheduler](reminder-scheduler.md)
- [tray-and-window-lifecycle](tray-and-window-lifecycle.md)
- [cli-flags-and-env](../interface/cli-flags-and-env.md)
