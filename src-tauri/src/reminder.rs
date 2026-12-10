//! Reminder scheduler, tray behaviour and autostart.
//!
//! The app is meant to sit in the tray: closing the window only hides it, so the
//! 30 s scheduler loop keeps running. When the reminder time passes and nothing has
//! been logged today, it raises a notification, shows the window and asks the UI to
//! open the input form.
//!
//! The account's data and its reminder settings live on the server; the "already
//! fired today" marker lives in this machine's client.json, so each PC reminds once.

use crate::client::{self, CallError, Client};
use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

pub const KEY_TIME: &str = "reminder_time";
pub const KEY_ENABLED: &str = "reminder_enabled";
/// The monthly bank statement reminder; same keys and rule as
/// `src/lib/statement-reminder.ts`, which drives the in-app strip.
pub const KEY_STATEMENT_ENABLED: &str = "statement_reminder_enabled";
pub const KEY_STATEMENT_DAY: &str = "statement_reminder_day";
pub const KEY_STATEMENT_RECONCILED: &str = "statement_reconciled";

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

/// The account's reminder settings as the server returns them. A new account has
/// none: the reminder is on at 20:00, the same defaults v0.1.0 seeded.
pub fn reminder_settings(settings: &Value) -> (bool, String) {
    let get = |key: &str| settings.get(key).and_then(Value::as_str);
    let enabled = get(KEY_ENABLED) != Some("0");
    let at = get(KEY_TIME).unwrap_or(DEFAULT_TIME).to_string();
    (enabled, at)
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

/// The month (`YYYY-MM`) whose bank statement is due for reconciling, or None.
/// From the chosen day (1-28, default 1) last month is due until it is marked
/// reconciled; "0" in the enabled key turns it off.
pub fn statement_due(settings: &Value, today: NaiveDate) -> Option<String> {
    let get = |key: &str| settings.get(key).and_then(Value::as_str);
    if get(KEY_STATEMENT_ENABLED) == Some("0") {
        return None;
    }
    // Leading digits, saturating, like the web's parseInt + clamp.
    let digits: String = get(KEY_STATEMENT_DAY)
        .unwrap_or("")
        .trim()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let day = if digits.is_empty() {
        1
    } else {
        digits.parse::<u64>().unwrap_or(u64::MAX).clamp(1, 28) as u32
    };
    if today.day() < day {
        return None;
    }
    let (y, m) = if today.month() == 1 {
        (today.year() - 1, 12)
    } else {
        (today.year(), today.month() - 1)
    };
    let due = format!("{y:04}-{m:02}");
    let done = get(KEY_STATEMENT_RECONCILED).unwrap_or("");
    (done < due.as_str()).then_some(due)
}

/// The month to raise a system notification about now, or None: a due statement
/// this machine has not notified about yet. Once per month per PC; the in-app
/// strip keeps asking until it is marked reconciled.
pub fn statement_notification(
    settings: &Value,
    today: NaiveDate,
    last_fired: &str,
) -> Option<String> {
    statement_due(settings, today).filter(|due| due != last_fired)
}

/// `2026-11` -> `11/2026`
fn month_name(ym: &str) -> String {
    match (ym.get(0..4), ym.get(5..7)) {
        (Some(y), Some(m)) => format!("{}/{y}", m.trim_start_matches('0')),
        _ => ym.to_string(),
    }
}

/// Start the polling loop. The first check runs immediately, which is what covers
/// "the app started and the reminder time already went by".
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || loop {
        match tick(&app) {
            // An empty message is "signed out", which is not a failure.
            Err(e) if !e.is_empty() => eprintln!("reminder tick failed: {e}"),
            _ => {}
        }
        std::thread::sleep(POLL);
    });
}

fn server_error(e: CallError) -> String {
    match e {
        // Signed out: nothing to remind about until someone signs in again.
        CallError::Unauthorized(_) => String::new(),
        CallError::Other(m) => m,
    }
}

fn tick(app: &AppHandle) -> Result<(), String> {
    let client = app.state::<Client>();
    if client.config().token.is_none() {
        return Ok(());
    }
    let now = Local::now().naive_local();
    let today = now.date().format("%Y-%m-%d").to_string();

    // Hold the fire lock across read-decide-write so a slow tick cannot double fire.
    let fire_lock = app.state::<FireLock>();
    let _fired = fire_lock
        .0
        .lock()
        .map_err(|_| "khóa nhắc nhở bị hỏng".to_string())?;

    let settings = client::call_blocking(app, "GET", "/api/settings").map_err(server_error)?;

    // The monthly statement reminder: a notification only, no window; it must not
    // interrupt whatever the user is doing.
    let marker = client.config().statement_reminder_fired;
    if let Some(due) = statement_notification(&settings, now.date(), &marker) {
        client.update(|c| c.statement_reminder_fired = due.clone())?;
        let _ = app
            .notification()
            .builder()
            .title("Expense Tracker")
            .body(format!(
                "Đến lúc đối chiếu sao kê tháng {}: tải sao kê từ ngân hàng rồi nhờ Claude so với sổ chi tiêu.",
                month_name(&due)
            ))
            .show();
    }

    let (enabled, at) = reminder_settings(&settings);
    let last = client.config().reminder_last_fired;
    // Ask the server for today's total only once the reminder could fire at all.
    if !enabled || !should_remind(now, &at, false, &last) {
        return Ok(());
    }
    let total = client::call_blocking(app, "GET", &format!("/api/days/{today}/total"))
        .map_err(server_error)?
        .get("total")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let fire = should_remind(now, &at, total > 0, &last);
    if fire {
        client.update(|c| c.reminder_last_fired = today.clone())?;
    }

    if fire {
        let _ = app
            .notification()
            .builder()
            .title("Expense Tracker")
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
        .tooltip("Expense Tracker")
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
        .map_err(|e| format!("Không đọc được trạng thái khởi động cùng hệ thống: {e}"))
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
    result.map_err(|e| format!("Không đổi được cài đặt khởi động cùng hệ thống: {e}"))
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

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn the_statement_is_due_from_the_chosen_day_until_reconciled() {
        let none = serde_json::json!({});
        assert_eq!(
            statement_due(&none, day("2026-12-01")),
            Some("2026-11".into())
        );
        let fifth = serde_json::json!({ "statement_reminder_day": "5" });
        assert_eq!(statement_due(&fifth, day("2026-12-04")), None);
        assert_eq!(
            statement_due(&fifth, day("2026-12-05")),
            Some("2026-11".into())
        );
        let done = serde_json::json!({ "statement_reconciled": "2026-11" });
        assert_eq!(statement_due(&done, day("2026-12-20")), None);
        assert_eq!(
            statement_due(&done, day("2027-01-01")),
            Some("2026-12".into())
        );
        let off = serde_json::json!({ "statement_reminder_enabled": "0" });
        assert_eq!(statement_due(&off, day("2026-12-20")), None);
        // Clamped to 1-28 like the app; junk is the 1st.
        let late = serde_json::json!({ "statement_reminder_day": "31" });
        assert_eq!(
            statement_due(&late, day("2027-02-28")),
            Some("2027-01".into())
        );
        // Parsed like the web (leading digits, saturating) so both agree.
        let digits = serde_json::json!({ "statement_reminder_day": "5abc" });
        assert_eq!(statement_due(&digits, day("2026-12-04")), None);
        let huge = serde_json::json!({ "statement_reminder_day": "99999999999" });
        assert_eq!(statement_due(&huge, day("2026-12-27")), None);
        assert_eq!(
            statement_due(&huge, day("2026-12-28")),
            Some("2026-11".into())
        );
        let junk = serde_json::json!({ "statement_reminder_day": "x" });
        assert_eq!(
            statement_due(&junk, day("2026-12-01")),
            Some("2026-11".into())
        );
    }

    #[test]
    fn the_statement_notification_fires_once_per_month_per_machine() {
        let none = serde_json::json!({});
        assert_eq!(
            statement_notification(&none, day("2026-12-01"), ""),
            Some("2026-11".into())
        );
        // Already shown on this PC for that month: quiet.
        assert_eq!(
            statement_notification(&none, day("2026-12-02"), "2026-11"),
            None
        );
        // Next month asks again.
        assert_eq!(
            statement_notification(&none, day("2027-01-01"), "2026-11"),
            Some("2026-12".into())
        );
    }

    #[test]
    fn a_new_account_reminds_at_eight_and_only_0_turns_it_off() {
        assert_eq!(
            reminder_settings(&serde_json::json!({})),
            (true, "20:00".to_string())
        );
        assert_eq!(
            reminder_settings(
                &serde_json::json!({ "reminder_enabled": "1", "reminder_time": "21:15" })
            ),
            (true, "21:15".to_string())
        );
        assert!(!reminder_settings(&serde_json::json!({ "reminder_enabled": "0" })).0);
    }
}
