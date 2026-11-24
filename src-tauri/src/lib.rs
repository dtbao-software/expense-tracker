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

/// Opens the database and seeds the reminder defaults - nothing works without them.
fn open_database() -> Result<rusqlite::Connection, String> {
    let path = db::db_path()?;
    let conn = db::open(&path)?;
    reminder::ensure_defaults(&conn)?;
    Ok(conn)
}

/// Startup cannot continue. A release build has no console, and there is no window
/// yet, so a message box is the only place the user will ever read why - e.g. the
/// app was installed into a folder it cannot write, such as C:\Program Files.
fn fatal(message: &str) -> ! {
    eprintln!("{message}");
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let wide = |s: &str| {
            s.encode_utf16()
                .chain(std::iter::once(0))
                .collect::<Vec<u16>>()
        };
        let (text, title) = (wide(message), wide("Quản lý chi tiêu"));
        // SAFETY: both buffers are NUL-terminated UTF-16 and outlive the call; a null
        // owner window is allowed.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    std::process::exit(1);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let conn = open_database().unwrap_or_else(|e| fatal(&e));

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
