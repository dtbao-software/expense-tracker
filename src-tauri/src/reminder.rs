//! Reminder scheduler, tray behaviour and autostart.
//!
//! The app is meant to sit in the tray: closing the window only hides it, so the
//! 30 s scheduler loop keeps running. When the reminder time passes and nothing has
//! been logged today, it raises a notification, shows the window and asks the UI to
//! open the input form.

use crate::db::{self, Db};
use chrono::{Local, NaiveDateTime, NaiveTime};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

pub const KEY_TIME: &str = "reminder_time";
pub const KEY_ENABLED: &str = "reminder_enabled";
pub const KEY_LAST_FIRED: &str = "reminder_last_fired";

const DEFAULT_TIME: &str = "20:00";
/// How often the loop re-checks. A minute-granular reminder only needs 30 s.
const POLL: Duration = Duration::from_secs(30);
/// Command-line flag the autostart registry entry carries, so a login launch can
/// start hidden in the tray instead of popping a window in the user's face.
pub const AUTOSTART_FLAG: &str = "--autostart";

/// Set by the scheduler, consumed by the UI on mount.
///
/// The event alone is not enough: at a cold autostart the reminder can fire before
/// the webview has attached its listener, and that reminder is exactly the one that
/// must not be lost.
#[derive(Default)]
pub struct PendingInput(pub AtomicBool);

/// Serialises the fire decision so two ticks can never both fire.
#[derive(Default)]
pub struct FireLock(pub Mutex<()>);

/// First run has no settings rows yet; give the reminder sane defaults.
pub fn ensure_defaults(conn: &rusqlite::Connection) -> Result<(), String> {
    if db::setting(conn, KEY_TIME)?.is_none() {
        db::put_setting(conn, KEY_TIME, DEFAULT_TIME)?;
    }
    if db::setting(conn, KEY_ENABLED)?.is_none() {
        db::put_setting(conn, KEY_ENABLED, "1")?;
    }
    Ok(())
}

fn parse_hhmm(s: &str) -> Option<NaiveTime> {
    let (h, m) = s.trim().split_once(':')?;
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

/// The whole reminder decision, kept free of I/O so it can be tested directly.
///
/// Fires when the clock has reached `reminder_hhmm`, nothing was logged today, and
/// today's reminder has not fired yet. A malformed time never fires.
pub fn should_remind(
    now: NaiveDateTime,
    reminder_hhmm: &str,
    has_entry_today: bool,
    last_fired_date: &str,
) -> bool {
    let Some(at) = parse_hhmm(reminder_hhmm) else {
        return false;
    };
    if has_entry_today {
        return false;
    }
    if last_fired_date == now.date().format("%Y-%m-%d").to_string() {
        return false;
    }
    now.time() >= at
}

/// Start the polling loop. The first check runs immediately, which is what covers
/// "the app started and the reminder time already went by".
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || loop {
        if let Err(e) = tick(&app) {
            eprintln!("reminder tick failed: {e}");
        }
        std::thread::sleep(POLL);
    });
}

fn tick(app: &AppHandle) -> Result<(), String> {
    let db = app.state::<Db>();
    let now = Local::now().naive_local();
    let today = now.date().format("%Y-%m-%d").to_string();

    // Hold the fire lock across read-decide-write so a slow tick cannot double fire.
    let fire_lock = app.state::<FireLock>();
    let _fired = fire_lock
        .0
        .lock()
        .map_err(|_| "khóa nhắc nhở bị hỏng".to_string())?;

    // Scope the connection guard: notifications and window calls must not run while
    // the database mutex is held.
    let fire = {
        let guard =
            db.0.lock()
                .map_err(|_| "cơ sở dữ liệu đang bị khóa".to_string())?;
        let conn = &*guard;
        if db::setting(conn, KEY_ENABLED)?.as_deref() != Some("1") {
            return Ok(());
        }
        let at = db::setting(conn, KEY_TIME)?.unwrap_or_else(|| DEFAULT_TIME.to_string());
        let last = db::setting(conn, KEY_LAST_FIRED)?.unwrap_or_default();
        let has_entry = db::day_total(conn, &today)? > 0;

        let fire = should_remind(now, &at, has_entry, &last);
        if fire {
            db::put_setting(conn, KEY_LAST_FIRED, &today)?;
        }
        fire
    };

    if fire {
        let _ = app
            .notification()
            .builder()
            .title("Quản lý chi tiêu")
            .body("Hôm nay bạn chưa ghi khoản chi nào. Nhập ngay nhé!")
            .show();
        open_input(app);
    }
    Ok(())
}

/// Bring the window up on the input form. Also used by the tray and by a second
/// launch of the app.
pub fn open_input(app: &AppHandle) {
    app.state::<PendingInput>().0.store(true, Ordering::SeqCst);
    show_window(app);
    let _ = app.emit("open-input", ());
}

pub fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Tray icon: left click shows the window, the menu offers show / quit.
pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItemBuilder::with_id("open", "Mở ứng dụng").build(app)?;
    let input = MenuItemBuilder::with_id("input", "Nhập khoản chi").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Thoát").build(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&open, &input])
        .separator()
        .items(&[&quit])
        .build()?;

    let mut tray = TrayIconBuilder::with_id("main-tray")
        .tooltip("Quản lý chi tiêu")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "input" => open_input(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon().cloned() {
        tray = tray.icon(icon);
    }
    tray.build(app)?;
    Ok(())
}

// --- Tauri commands ---------------------------------------------------------

/// True exactly once after the scheduler asked for the input form, so the UI can
/// react even if it mounted after the event was emitted.
#[tauri::command]
pub fn take_pending_input(pending: tauri::State<'_, PendingInput>) -> bool {
    pending.0.swap(false, Ordering::SeqCst)
}

/// Put the window away to the tray, the same as its X button. Esc on an empty
/// entry form uses this; the scheduler and the tray keep running.
#[tauri::command]
pub fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.hide().map_err(|e| format!("Không ẩn được cửa sổ: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn is_autostart(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch()
        .is_enabled()
        .map_err(|e| format!("Không đọc được trạng thái khởi động cùng Windows: {e}"))
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|e| format!("Không đổi được cài đặt khởi động cùng Windows: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn silent_before_the_reminder_time() {
        assert!(!should_remind(at("2026-08-14 19:59"), "20:00", false, ""));
    }

    #[test]
    fn fires_at_the_time_when_nothing_logged_today() {
        assert!(should_remind(at("2026-08-14 20:00"), "20:00", false, ""));
        assert!(should_remind(at("2026-08-14 23:30"), "20:00", false, ""));
        // Yesterday's fire must not block today's.
        assert!(should_remind(
            at("2026-08-14 20:01"),
            "20:00",
            false,
            "2026-08-13"
        ));
    }

    #[test]
    fn silent_when_something_was_logged_today() {
        assert!(!should_remind(at("2026-08-14 20:00"), "20:00", true, ""));
        assert!(!should_remind(at("2026-08-14 23:59"), "20:00", true, ""));
    }

    #[test]
    fn fires_only_once_per_day() {
        assert!(!should_remind(
            at("2026-08-14 20:05"),
            "20:00",
            false,
            "2026-08-14"
        ));
    }

    #[test]
    fn malformed_time_never_fires() {
        for bad in ["", "20", "20:", ":00", "aa:bb", "25:00", "20:61"] {
            assert!(
                !should_remind(at("2026-08-14 23:59"), bad, false, ""),
                "should not fire for {bad:?}"
            );
        }
    }

    #[test]
    fn parses_boundary_times() {
        assert_eq!(parse_hhmm("00:00"), NaiveTime::from_hms_opt(0, 0, 0));
        assert_eq!(parse_hhmm("23:59"), NaiveTime::from_hms_opt(23, 59, 0));
        assert_eq!(parse_hhmm(" 07:05 "), NaiveTime::from_hms_opt(7, 5, 0));
    }
}
