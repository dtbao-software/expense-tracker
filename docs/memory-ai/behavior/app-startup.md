---
title: Desktop Application Startup
category: behavior
order: 1
purpose: The exact order run() wires the desktop app together, and which step depends on which.
status: active
updated: 2026-11-24
source: src-tauri/src/main.rs, src-tauri/src/lib.rs:1-96, src-tauri/src/client.rs, src/App.tsx:58-79
confidence: inferred
verified_at: 2026-11-24
keywords: run, main.rs, windows_subsystem, generate_context, Client::load, config_path, started_by_autostart, single_instance, register_quick_entry, manage, setup, on_window_event, generate_handler
---

# Desktop Application Startup

> Load the server connection (`client.json`) *before* the Tauri builder exists, register plugins and managed state, and only in `setup` build the tray, register the global shortcut, maybe show the window and start the reminder thread.

## What it does

1. `main.rs` calls `quan_ly_chi_tieu_lib::run()`; release builds set
   `windows_subsystem = "windows"` (no console).
2. `tauri::generate_context!()` is taken first, and
   `client::Client::load(client::config_path(&context.config().identifier))` reads
   `client.json` (missing or broken → empty defaults; never fails). See
   [client-config](../data/client-config.md).
3. `started_by_autostart` = argv contains `--autostart`.
4. Builder plugins, in order: `tauri_plugin_single_instance` (desktop only; its
   callback calls `reminder::show_window`), `opener` (now unused by the frontend —
   see [packaging-and-install](../architecture/packaging-and-install.md)),
   `notification`, `autostart` (`MacosLauncher::LaunchAgent`, args `["--autostart"]`).
5. `.manage()`: `Client`, `PendingInput(AtomicBool)`, `FireLock(Mutex<()>)`.
6. `.setup(...)`: build the tray (`?` — a tray failure fails setup);
   `register_quick_entry` (global shortcut plugin + `ctrl+alt+n` →
   `reminder::open_input`; a failure is logged and tolerated); show the window
   unless `started_by_autostart`; spawn the reminder thread.
7. `.on_window_event`: `CloseRequested` → `prevent_close` + hide.
8. `.invoke_handler`: the nine commands (see [ipc-contract](../interface/ipc-contract.md)).
9. `.run(context)`.

Then the webview loads and `App` asks `currentUser()` → `connection_info`: with a
stored token it goes straight to the calendar, otherwise to the sign-in screen
(see [frontend-app-shell](frontend-app-shell.md)). Whether the stored token is still
valid is only learned at the first API call (a 401 sends the UI back to sign-in).

## Why the order matters

- **`Client` is managed before the builder runs** (`lib.rs` comment): the main
  window is created, and its page can call commands, before the `setup` hook. The
  path is therefore resolved with `dirs::config_dir()` rather than Tauri's
  `app_config_dir()`, which needs a built app.
- Managed state precedes `setup`, because `setup` spawns the reminder thread that
  reads `Client` and `FireLock`, and the shortcut handler uses `PendingInput`.
- Single-instance is the first plugin: a second launch raises the existing window
  instead of running two schedulers against the same `client.json` (the code
  comment says so since `ee28799`).
- The global-shortcut plugin is added inside `setup` so a registration failure can
  be logged rather than abort the builder chain.

## What startup no longer does

v0.1.0 opened `data.db` beside the exe, seeded reminder defaults
(`ensure_defaults`) and, on failure, showed a `MessageBoxW` via `fatal()` and exited
with code 1. All of that went with the local database in 0.2.0 (`windows-sys`
removed from `Cargo.toml`). Startup has no fatal path of its own now; server
problems surface later as Vietnamese messages in the UI.

## Edge cases

- **`--autostart`**: window stays hidden; the reminder thread still runs (and does
  nothing while signed out).
- **Second launch**: raises the first window, the second process exits.
- **`Ctrl+Alt+N` taken by another app**: one stderr line, app runs without it.
- **No server configured yet**: the sign-in screen asks for the address.

🟡 The 0.2.0 desktop startup has not been re-verified at runtime against a server in
this sync; the order is read from code.

## See also

- [desktop-server-connection](desktop-server-connection.md)
- [reminder-scheduler](reminder-scheduler.md)
- [tray-and-window-lifecycle](tray-and-window-lifecycle.md)
