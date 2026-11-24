//! SQLite data layer.
//!
//! The database file lives next to the executable, i.e. inside the folder the user
//! picked in the installer, so a backup is just a copy of that folder.
//!
//! Every function that touches SQL takes a `&Connection` so it can be unit-tested
//! against an in-memory database; the `#[tauri::command]` wrappers only lock the
//! shared connection and forward.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

/// Shared connection, registered as Tauri managed state.
pub struct Db(pub Mutex<Connection>);

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub sort_order: i64,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: i64,
    pub amount: i64,
    pub category_id: i64,
    pub category_name: String,
    pub category_icon: String,
    pub spent_on: String,
    pub note: String,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonthData {
    pub expenses: Vec<Expense>,
    /// `"YYYY-MM-DD"` -> total spent that day, so the calendar can render directly.
    pub day_totals: BTreeMap<String, i64>,
    pub month_total: i64,
}

/// Default categories, seeded once on a fresh database.
const SEED_CATEGORIES: [(&str, &str); 8] = [
    ("Ăn uống", "🍜"),
    ("Đi lại", "🛵"),
    ("Nhà ở", "🏠"),
    ("Hóa đơn", "🧾"),
    ("Sức khỏe", "💊"),
    ("Mua sắm", "🛍️"),
    ("Giải trí", "🎬"),
    ("Khác", "📦"),
];

/// `<folder holding the executable>/data.db`.
///
/// In `tauri dev` this resolves to `src-tauri/target/debug/data.db`, which is the
/// same rule applied to the dev binary.
pub fn db_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Không xác định được đường dẫn ứng dụng: {e}"))?;
    let dir = exe
        .parent()
        .ok_or_else(|| "Không xác định được thư mục cài đặt ứng dụng.".to_string())?;
    Ok(dir.join("data.db"))
}

/// Open (creating if needed) the database at `path` and make sure the schema is there.
///
/// A read-only install folder (e.g. the user pointed the installer at
/// `C:\Program Files`) surfaces here as a plain Vietnamese message naming the
/// folder, instead of a silent crash on the first write.
pub fn open(path: &PathBuf) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| {
        format!(
            "Không mở được tệp dữ liệu tại \"{}\". Thư mục này có thể không cho phép ghi \
             (ví dụ C:\\Program Files cần quyền quản trị). Hãy cài lại ứng dụng vào một \
             thư mục khác. Chi tiết: {e}",
            path.display()
        )
    })?;
    init_schema(&conn).map_err(|e| format!("Không khởi tạo được cơ sở dữ liệu: {e}"))?;
    Ok(conn)
}

pub fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS categories (
             id         INTEGER PRIMARY KEY AUTOINCREMENT,
             name       TEXT    NOT NULL UNIQUE,
             icon       TEXT    NOT NULL DEFAULT '',
             sort_order INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS expenses (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             amount_vnd  INTEGER NOT NULL CHECK (amount_vnd > 0),
             category_id INTEGER NOT NULL REFERENCES categories(id),
             spent_on    TEXT    NOT NULL,
             note        TEXT    NOT NULL DEFAULT '',
             created_at  TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
         );
         CREATE INDEX IF NOT EXISTS idx_expenses_spent_on ON expenses(spent_on);
         CREATE TABLE IF NOT EXISTS settings (
             key   TEXT PRIMARY KEY,
             value TEXT NOT NULL
         );",
    )?;

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))?;
    if count == 0 {
        for (order, (name, icon)) in SEED_CATEGORIES.iter().enumerate() {
            conn.execute(
                "INSERT INTO categories (name, icon, sort_order) VALUES (?1, ?2, ?3)",
                params![name, icon, order as i64],
            )?;
        }
    }
    Ok(())
}

/// `YYYY-MM-DD`, rejecting anything the UI has no business sending.
fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    if !b
        .iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    // A real calendar day: 2026-02-31 and 2026-04-31 have the right shape but no date.
    let year: i32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    chrono::NaiveDate::from_ymd_opt(year, month, day).is_some()
}

fn sql_err(e: rusqlite::Error) -> String {
    format!("Lỗi cơ sở dữ liệu: {e}")
}

// --- expenses ---------------------------------------------------------------

pub fn insert_expense(
    conn: &Connection,
    amount: i64,
    category_id: i64,
    spent_on: &str,
    note: &str,
) -> Result<i64, String> {
    if amount <= 0 {
        return Err("Số tiền phải lớn hơn 0.".to_string());
    }
    if !valid_date(spent_on) {
        return Err(format!(
            "Ngày \"{spent_on}\" không hợp lệ (định dạng YYYY-MM-DD)."
        ));
    }
    let exists: Option<i64> = conn
        .query_row(
            "SELECT id FROM categories WHERE id = ?1",
            params![category_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql_err)?;
    if exists.is_none() {
        return Err("Loại chi tiêu không tồn tại.".to_string());
    }
    conn.execute(
        "INSERT INTO expenses (amount_vnd, category_id, spent_on, note)
         VALUES (?1, ?2, ?3, ?4)",
        params![amount, category_id, spent_on, note.trim()],
    )
    .map_err(sql_err)?;
    Ok(conn.last_insert_rowid())
}

pub fn remove_expense(conn: &Connection, id: i64) -> Result<(), String> {
    let n = conn
        .execute("DELETE FROM expenses WHERE id = ?1", params![id])
        .map_err(sql_err)?;
    if n == 0 {
        return Err("Không tìm thấy khoản chi cần xóa.".to_string());
    }
    Ok(())
}

/// Every expense of `year`-`month` plus the per-day and month totals.
pub fn month_data(conn: &Connection, year: i32, month: u32) -> Result<MonthData, String> {
    if !(1..=12).contains(&month) {
        return Err(format!("Tháng \"{month}\" không hợp lệ."));
    }
    let prefix = format!("{year:04}-{month:02}");

    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.amount_vnd, e.category_id, c.name, c.icon, e.spent_on, e.note
             FROM expenses e JOIN categories c ON c.id = e.category_id
             WHERE substr(e.spent_on, 1, 7) = ?1
             ORDER BY e.spent_on DESC, e.id DESC",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![prefix], |r| {
            Ok(Expense {
                id: r.get(0)?,
                amount: r.get(1)?,
                category_id: r.get(2)?,
                category_name: r.get(3)?,
                category_icon: r.get(4)?,
                spent_on: r.get(5)?,
                note: r.get(6)?,
            })
        })
        .map_err(sql_err)?;

    let mut expenses = Vec::new();
    let mut day_totals: BTreeMap<String, i64> = BTreeMap::new();
    let mut month_total = 0i64;
    for row in rows {
        let e = row.map_err(sql_err)?;
        month_total += e.amount;
        *day_totals.entry(e.spent_on.clone()).or_insert(0) += e.amount;
        expenses.push(e);
    }

    Ok(MonthData {
        expenses,
        day_totals,
        month_total,
    })
}

/// Total spent on one day — used by the reminder to decide "did I log anything today?".
pub fn day_total(conn: &Connection, spent_on: &str) -> Result<i64, String> {
    conn.query_row(
        "SELECT COALESCE(SUM(amount_vnd), 0) FROM expenses WHERE spent_on = ?1",
        params![spent_on],
        |r| r.get(0),
    )
    .map_err(sql_err)
}

// --- categories -------------------------------------------------------------

pub fn all_categories(conn: &Connection) -> Result<Vec<Category>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, icon, sort_order FROM categories ORDER BY sort_order, id")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Category {
                id: r.get(0)?,
                name: r.get(1)?,
                icon: r.get(2)?,
                sort_order: r.get(3)?,
            })
        })
        .map_err(sql_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

pub fn insert_category(conn: &Connection, name: &str, icon: &str) -> Result<i64, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Tên loại chi tiêu không được để trống.".to_string());
    }
    let next: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM categories",
            [],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    conn.execute(
        "INSERT INTO categories (name, icon, sort_order) VALUES (?1, ?2, ?3)",
        params![name, icon.trim(), next],
    )
    .map_err(|e| duplicate_or_sql_err(e, name))?;
    Ok(conn.last_insert_rowid())
}

pub fn rename_category(conn: &Connection, id: i64, name: &str, icon: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Tên loại chi tiêu không được để trống.".to_string());
    }
    let n = conn
        .execute(
            "UPDATE categories SET name = ?1, icon = ?2 WHERE id = ?3",
            params![name, icon.trim(), id],
        )
        .map_err(|e| duplicate_or_sql_err(e, name))?;
    if n == 0 {
        return Err("Không tìm thấy loại chi tiêu cần sửa.".to_string());
    }
    Ok(())
}

/// Refuses while expenses still reference the category — deleting it would take
/// the user's records with it.
pub fn remove_category(conn: &Connection, id: i64) -> Result<(), String> {
    let used: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM expenses WHERE category_id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    if used > 0 {
        return Err(format!(
            "Không thể xóa: còn {used} khoản chi thuộc loại này. \
             Hãy xóa hoặc đổi loại cho các khoản đó trước."
        ));
    }
    let n = conn
        .execute("DELETE FROM categories WHERE id = ?1", params![id])
        .map_err(sql_err)?;
    if n == 0 {
        return Err("Không tìm thấy loại chi tiêu cần xóa.".to_string());
    }
    Ok(())
}

/// The name column is the only UNIQUE constraint on `categories`, so a UNIQUE
/// violation there means the name is taken. Matched on SQLite's extended result
/// code, not on the driver's English message text.
fn duplicate_or_sql_err(e: rusqlite::Error, name: &str) -> String {
    match &e {
        rusqlite::Error::SqliteFailure(err, _)
            if err.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            format!("Loại chi tiêu \"{name}\" đã tồn tại.")
        }
        _ => sql_err(e),
    }
}

// --- settings ---------------------------------------------------------------

pub fn all_settings(conn: &Connection) -> Result<BTreeMap<String, String>, String> {
    let mut stmt = conn
        .prepare("SELECT key, value FROM settings")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(sql_err)?;
    let mut map = BTreeMap::new();
    for row in rows {
        let (k, v) = row.map_err(sql_err)?;
        map.insert(k, v);
    }
    Ok(map)
}

pub fn setting(conn: &Connection, key: &str) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |r| r.get(0),
    )
    .optional()
    .map_err(sql_err)
}

pub fn put_setting(conn: &Connection, key: &str, value: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(sql_err)?;
    Ok(())
}

// --- Tauri commands ---------------------------------------------------------

macro_rules! with_conn {
    ($db:expr, |$conn:ident| $body:expr) => {{
        let guard = $db
            .0
            .lock()
            .map_err(|_| "Cơ sở dữ liệu đang bị khóa.".to_string())?;
        let $conn = &*guard;
        $body
    }};
}

#[tauri::command]
pub fn list_month(db: tauri::State<'_, Db>, year: i32, month: u32) -> Result<MonthData, String> {
    with_conn!(db, |conn| month_data(conn, year, month))
}

#[tauri::command]
pub fn add_expense(
    db: tauri::State<'_, Db>,
    amount: i64,
    category_id: i64,
    spent_on: String,
    note: Option<String>,
) -> Result<i64, String> {
    with_conn!(db, |conn| insert_expense(
        conn,
        amount,
        category_id,
        &spent_on,
        note.as_deref().unwrap_or("")
    ))
}

#[tauri::command]
pub fn delete_expense(db: tauri::State<'_, Db>, id: i64) -> Result<(), String> {
    with_conn!(db, |conn| remove_expense(conn, id))
}

#[tauri::command]
pub fn list_categories(db: tauri::State<'_, Db>) -> Result<Vec<Category>, String> {
    with_conn!(db, |conn| all_categories(conn))
}

#[tauri::command]
pub fn add_category(
    db: tauri::State<'_, Db>,
    name: String,
    icon: Option<String>,
) -> Result<i64, String> {
    with_conn!(db, |conn| insert_category(
        conn,
        &name,
        icon.as_deref().unwrap_or("")
    ))
}

#[tauri::command]
pub fn update_category(
    db: tauri::State<'_, Db>,
    id: i64,
    name: String,
    icon: Option<String>,
) -> Result<(), String> {
    with_conn!(db, |conn| rename_category(
        conn,
        id,
        &name,
        icon.as_deref().unwrap_or("")
    ))
}

#[tauri::command]
pub fn delete_category(db: tauri::State<'_, Db>, id: i64) -> Result<(), String> {
    with_conn!(db, |conn| remove_category(conn, id))
}

#[tauri::command]
pub fn get_settings(db: tauri::State<'_, Db>) -> Result<BTreeMap<String, String>, String> {
    with_conn!(db, |conn| all_settings(conn))
}

#[tauri::command]
pub fn set_setting(db: tauri::State<'_, Db>, key: String, value: String) -> Result<(), String> {
    with_conn!(db, |conn| put_setting(conn, &key, &value))
}

/// Where the data file actually is, so Settings can show it and open the folder.
#[tauri::command]
pub fn data_file_path() -> Result<String, String> {
    Ok(db_path()?.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn
    }

    fn category_id(conn: &Connection, name: &str) -> i64 {
        all_categories(conn)
            .unwrap()
            .into_iter()
            .find(|c| c.name == name)
            .unwrap()
            .id
    }

    #[test]
    fn seeds_default_categories_once() {
        let conn = mem();
        assert_eq!(all_categories(&conn).unwrap().len(), SEED_CATEGORIES.len());
        // Re-running the schema init must not duplicate the seed.
        init_schema(&conn).unwrap();
        assert_eq!(all_categories(&conn).unwrap().len(), SEED_CATEGORIES.len());
    }

    #[test]
    fn month_data_totals_per_day_and_per_month() {
        let conn = mem();
        let food = category_id(&conn, "Ăn uống");
        let ride = category_id(&conn, "Đi lại");

        insert_expense(&conn, 50_000, food, "2026-08-14", "trưa").unwrap();
        insert_expense(&conn, 30_000, ride, "2026-08-14", "").unwrap();
        insert_expense(&conn, 120_000, food, "2026-08-20", "").unwrap();
        // Another month must not leak into August.
        insert_expense(&conn, 999_000, food, "2026-09-01", "").unwrap();

        let m = month_data(&conn, 2026, 8).unwrap();
        assert_eq!(m.month_total, 200_000);
        assert_eq!(m.expenses.len(), 3);
        assert_eq!(m.day_totals.get("2026-08-14"), Some(&80_000));
        assert_eq!(m.day_totals.get("2026-08-20"), Some(&120_000));
        assert_eq!(m.day_totals.get("2026-09-01"), None);
        assert_eq!(day_total(&conn, "2026-08-14").unwrap(), 80_000);
        assert_eq!(day_total(&conn, "2026-08-15").unwrap(), 0);
    }

    #[test]
    fn rejects_bad_amount_date_and_category() {
        let conn = mem();
        let food = category_id(&conn, "Ăn uống");
        assert!(insert_expense(&conn, 0, food, "2026-08-14", "").is_err());
        assert!(insert_expense(&conn, -1, food, "2026-08-14", "").is_err());
        assert!(insert_expense(&conn, 1000, food, "14/08/2026", "").is_err());
        assert!(insert_expense(&conn, 1000, food, "2026-13-01", "").is_err());
        assert!(insert_expense(&conn, 1000, 9999, "2026-08-14", "").is_err());
    }

    #[test]
    fn rejects_dates_that_do_not_exist() {
        let conn = mem();
        let food = category_id(&conn, "Ăn uống");
        for bad in [
            "2026-02-29",
            "2026-02-31",
            "2026-04-31",
            "2026-00-10",
            "2026-01-00",
        ] {
            assert!(
                insert_expense(&conn, 1000, food, bad, "").is_err(),
                "{bad} should be rejected"
            );
        }
        // 2028 is a leap year.
        assert!(insert_expense(&conn, 1000, food, "2028-02-29", "").is_ok());
        assert!(insert_expense(&conn, 1000, food, "2026-12-31", "").is_ok());
    }

    #[test]
    fn renaming_onto_an_existing_name_reports_the_duplicate() {
        let conn = mem();
        let id = insert_category(&conn, "Cà phê", "☕").unwrap();
        let err = rename_category(&conn, id, "Ăn uống", "").unwrap_err();
        assert!(err.contains("đã tồn tại"), "unexpected message: {err}");
    }

    #[test]
    fn delete_category_blocked_while_expenses_remain() {
        let conn = mem();
        let food = category_id(&conn, "Ăn uống");
        let id = insert_expense(&conn, 45_000, food, "2026-08-14", "").unwrap();

        let err = remove_category(&conn, food).unwrap_err();
        assert!(err.contains("Không thể xóa"), "unexpected message: {err}");
        assert_eq!(all_categories(&conn).unwrap().len(), SEED_CATEGORIES.len());

        // Once the expense is gone the category can be removed.
        remove_expense(&conn, id).unwrap();
        remove_category(&conn, food).unwrap();
        assert_eq!(
            all_categories(&conn).unwrap().len(),
            SEED_CATEGORIES.len() - 1
        );
    }

    #[test]
    fn category_names_are_unique_and_not_blank() {
        let conn = mem();
        assert!(insert_category(&conn, "  ", "").is_err());
        insert_category(&conn, "Cà phê", "☕").unwrap();
        let err = insert_category(&conn, "Cà phê", "☕").unwrap_err();
        assert!(err.contains("đã tồn tại"), "unexpected message: {err}");

        let id = category_id(&conn, "Cà phê");
        rename_category(&conn, id, "Cafe sáng", "☕").unwrap();
        assert!(all_categories(&conn)
            .unwrap()
            .iter()
            .any(|c| c.name == "Cafe sáng"));
    }

    #[test]
    fn settings_round_trip() {
        let conn = mem();
        assert_eq!(setting(&conn, "reminder_time").unwrap(), None);
        put_setting(&conn, "reminder_time", "20:00").unwrap();
        put_setting(&conn, "reminder_time", "21:30").unwrap();
        assert_eq!(
            setting(&conn, "reminder_time").unwrap(),
            Some("21:30".to_string())
        );
        assert_eq!(all_settings(&conn).unwrap().len(), 1);
    }
}
