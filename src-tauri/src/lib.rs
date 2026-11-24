mod db;
mod reminder;

use db::Db;
use reminder::{FireLock, PendingInput, AUTOSTART_FLAG};
use std::sync::Mutex;

/// System-wide: brings the entry form up from any app, even with the window hidden.
#[cfg(desktop)]
const QUICK_ENTRY_SHORTCUT: &str = "ctrl+alt+n";

/// Registers the quick-entry shortcut. Another app may already own the chord; the
/// app then runs without it and the tray menu and Ctrl+N still open the form.
#[cfg(desktop)]
fn register_quick_entry(app: &tauri::AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

    let registered = app
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .map_err(|e| e.to_string())
        .and_then(|()| {
            app.global_shortcut()
                .on_shortcut(QUICK_ENTRY_SHORTCUT, |app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        reminder::open_input(app);
                    }
                })
                .map_err(|e| e.to_string())
        });
    if let Err(e) = registered {
        eprintln!("global shortcut {QUICK_ENTRY_SHORTCUT} unavailable: {e}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let path = db::db_path().expect("không xác định được đường dẫn tệp dữ liệu");
    let conn = db::open(&path).expect("không mở được tệp dữ liệu");
    reminder::ensure_defaults(&conn).expect("không khởi tạo được cài đặt nhắc nhở");

    // A login launch carries --autostart and stays in the tray; only the reminder or
    // the user may pull the window up.
    let started_by_autostart = std::env::args().any(|a| a == AUTOSTART_FLAG);

    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        // Clicking the shortcut while the app sits in the tray must raise that
        // instance, not start a second one holding the same database file.
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            reminder::show_window(app);
        }));
    }

    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_FLAG]),
        ))
        .manage(Db(Mutex::new(conn)))
        .manage(PendingInput::default())
        .manage(FireLock::default())
        .setup(move |app| {
            reminder::build_tray(app.handle())?;
            #[cfg(desktop)]
            register_quick_entry(app.handle());
            if !started_by_autostart {
                reminder::show_window(app.handle());
            }
            reminder::spawn(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window would kill the scheduler, so X only hides it.
            // Quitting for real is the tray menu's "Thoát".
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            db::list_month,
            db::add_expense,
            db::delete_expense,
            db::list_categories,
            db::add_category,
            db::update_category,
            db::delete_category,
            db::get_settings,
            db::set_setting,
            db::data_file_path,
            reminder::take_pending_input,
            reminder::hide_window,
            reminder::is_autostart,
            reminder::set_autostart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
