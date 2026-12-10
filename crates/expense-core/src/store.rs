//! The server's multi-user SQLite store.
//!
//! Every data function takes `&Connection` and the acting user's id. Rows of other
//! users behave exactly like rows that do not exist ("not found"), so an id guessed
//! from another account reveals nothing. Errors are plain Vietnamese strings, the
//! same contract the v0.1.0 desktop commands had.

use crate::model::{
    normalize_username, valid_date, AccessToken, Category, CategoryTotal, Expense, FrequentAmount,
    MonthData, PeriodTotal, User, MAX_AMOUNT, MAX_RANGE_DAYS, SEED_CATEGORIES, TOKEN_LABEL_MAX,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::BTreeMap;
use std::path::Path;

/// `PRAGMA user_version` of the multi-user schema. A v0.1.0 desktop `data.db` has 0.
///
/// - 1 (0.2.0): users, sessions, categories, expenses, settings.
/// - 2: `audit_log`, the append-only change log. Purely additive: a version-1 file
///   is upgraded by `init_schema` creating the table.
/// - 3: `access_tokens`, personal tokens for the `/mcp` endpoint. Purely additive,
///   the same way.
pub const SCHEMA_VERSION: i64 = 3;

/// Longest settings key / value the API accepts; settings are small preferences.
pub const SETTING_KEY_MAX: usize = 64;
pub const SETTING_VALUE_MAX: usize = 1024;

pub(crate) fn sql_err(e: rusqlite::Error) -> String {
    format!("Lỗi cơ sở dữ liệu: {e}")
}

/// Open (creating if needed) the server database at `path`.
///
/// Refuses a v0.1.0 desktop `data.db`: its tables have no owner column, and
/// silently adding the new tables beside them would strand the old rows. Such a
/// file is brought over with `import-db` instead.
pub fn open(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| {
        format!(
            "Không mở được tệp dữ liệu tại \"{}\". Kiểm tra quyền ghi của thư mục. Chi tiết: {e}",
            path.display()
        )
    })?;
    if is_legacy(&conn).map_err(sql_err)? {
        return Err(format!(
            "\"{}\" là dữ liệu của bản desktop 0.1.0, không phải dữ liệu server. \
             Hãy dùng lệnh import-db để nhập nó vào một tài khoản.",
            path.display()
        ));
    }
    // A newer server may have changed tables this one would misread or write wrongly.
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(sql_err)?;
    if version > SCHEMA_VERSION {
        return Err(format!(
            "\"{}\" được tạo bởi một phiên bản mới hơn của máy chủ (lược đồ {version}, \
             bản này hiểu tới {SCHEMA_VERSION}). Hãy dùng bản máy chủ mới hơn.",
            path.display()
        ));
    }
    // WAL lets readers proceed while a write is in flight; harmless for one process.
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(sql_err)?;
    init_schema(&conn).map_err(|e| format!("Không khởi tạo được cơ sở dữ liệu: {e}"))?;
    Ok(conn)
}

/// True for a file that already holds the single-user v0.1.0 schema.
pub fn is_legacy(conn: &Connection) -> rusqlite::Result<bool> {
    let has_categories: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'categories')",
        [],
        |r| r.get(0),
    )?;
    if !has_categories {
        return Ok(false);
    }
    let has_owner: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('categories') WHERE name = 'user_id')",
        [],
        |r| r.get(0),
    )?;
    Ok(!has_owner)
}

pub fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS users (
             id            INTEGER PRIMARY KEY AUTOINCREMENT,
             username      TEXT    NOT NULL UNIQUE COLLATE NOCASE,
             password_hash TEXT    NOT NULL,
             is_admin      INTEGER NOT NULL DEFAULT 0,
             created_at    TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
         );
         CREATE TABLE IF NOT EXISTS sessions (
             token_hash TEXT    PRIMARY KEY,
             user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
             expires_at INTEGER NOT NULL,
             created_at TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
         );
         CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id);
         CREATE TABLE IF NOT EXISTS access_tokens (
             id           INTEGER PRIMARY KEY AUTOINCREMENT,
             user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
             token_hash   TEXT    NOT NULL UNIQUE,
             label        TEXT    NOT NULL,
             created_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
             last_used_at TEXT
         );
         CREATE INDEX IF NOT EXISTS idx_access_tokens_user ON access_tokens(user_id);
         CREATE TABLE IF NOT EXISTS categories (
             id         INTEGER PRIMARY KEY AUTOINCREMENT,
             user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
             name       TEXT    NOT NULL,
             icon       TEXT    NOT NULL DEFAULT '',
             sort_order INTEGER NOT NULL DEFAULT 0,
             UNIQUE (user_id, name)
         );
         CREATE TABLE IF NOT EXISTS expenses (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
             amount_vnd  INTEGER NOT NULL CHECK (amount_vnd > 0),
             category_id INTEGER NOT NULL REFERENCES categories(id),
             spent_on    TEXT    NOT NULL,
             note        TEXT    NOT NULL DEFAULT '',
             created_at  TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
         );
         CREATE INDEX IF NOT EXISTS idx_expenses_user_day ON expenses(user_id, spent_on);
         CREATE TABLE IF NOT EXISTS settings (
             user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
             key     TEXT    NOT NULL,
             value   TEXT    NOT NULL,
             PRIMARY KEY (user_id, key)
         );
         -- No foreign keys: a row must outlive the account it names, so the names
         -- are copied in rather than joined.
         CREATE TABLE IF NOT EXISTS audit_log (
             id         INTEGER PRIMARY KEY AUTOINCREMENT,
             at         TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
             actor_id   INTEGER,
             actor_name TEXT    NOT NULL,
             owner_id   INTEGER,
             owner_name TEXT,
             action     TEXT    NOT NULL,
             summary    TEXT    NOT NULL,
             via        TEXT    NOT NULL
         );
         CREATE TRIGGER IF NOT EXISTS audit_log_no_update BEFORE UPDATE ON audit_log
         BEGIN
             SELECT RAISE(ABORT, 'Nhật ký thay đổi chỉ được ghi thêm, không sửa được.');
         END;
         CREATE TRIGGER IF NOT EXISTS audit_log_no_delete BEFORE DELETE ON audit_log
         BEGIN
             SELECT RAISE(ABORT, 'Nhật ký thay đổi chỉ được ghi thêm, không xóa được.');
         END;",
    )?;
    conn.pragma_update(None, "user_version", SCHEMA_VERSION)
}

/// Run `f` as one all-or-nothing unit. Built on a SQLite savepoint, so units nest:
/// the outermost one is a transaction, an inner one rolls back only its own part.
/// A change and its change-log row go through this together.
pub fn atomic<T>(
    conn: &Connection,
    f: impl FnOnce(&Connection) -> Result<T, String>,
) -> Result<T, String> {
    /// Rolls the savepoint back unless it was released, also when `f` panics, so a
    /// failed request never leaves the shared connection inside a transaction.
    struct Unit<'c> {
        conn: &'c Connection,
        released: bool,
    }
    impl Drop for Unit<'_> {
        fn drop(&mut self) {
            if !self.released {
                let _ = self
                    .conn
                    .execute_batch("ROLLBACK TO atomic_unit; RELEASE atomic_unit;");
            }
        }
    }

    conn.execute_batch("SAVEPOINT atomic_unit")
        .map_err(sql_err)?;
    let mut unit = Unit {
        conn,
        released: false,
    };
    let value = f(conn)?;
    // Releasing the outermost savepoint commits; if that fails (SQLITE_BUSY), the
    // guard rolls the whole unit back.
    conn.execute_batch("RELEASE atomic_unit").map_err(sql_err)?;
    unit.released = true;
    Ok(value)
}

// --- users ------------------------------------------------------------------

/// A user row including the password hash; only the auth layer sees this.
#[derive(Debug, Clone, PartialEq)]
pub struct UserRecord {
    pub user: User,
    pub password_hash: String,
}

/// Create an account and seed its default categories, atomically.
/// `password_hash` is produced by the caller (the server owns the hashing scheme).
pub fn create_user(
    conn: &Connection,
    username: &str,
    password_hash: &str,
    is_admin: bool,
) -> Result<i64, String> {
    let username = normalize_username(username)?;
    atomic(conn, |tx| {
        tx.execute(
            "INSERT INTO users (username, password_hash, is_admin) VALUES (?1, ?2, ?3)",
            params![username, password_hash, is_admin],
        )
        .map_err(|e| unique_or_sql_err(e, format!("Tài khoản \"{username}\" đã tồn tại.")))?;
        let user_id = tx.last_insert_rowid();
        for (order, (name, icon)) in SEED_CATEGORIES.iter().enumerate() {
            tx.execute(
                "INSERT INTO categories (user_id, name, icon, sort_order) VALUES (?1, ?2, ?3, ?4)",
                params![user_id, name, icon, order as i64],
            )
            .map_err(sql_err)?;
        }
        Ok(user_id)
    })
}

fn user_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<UserRecord> {
    Ok(UserRecord {
        user: User {
            id: r.get(0)?,
            username: r.get(1)?,
            is_admin: r.get(2)?,
        },
        password_hash: r.get(3)?,
    })
}

/// Case-insensitive lookup, matching the `COLLATE NOCASE` uniqueness.
pub fn user_by_name(conn: &Connection, username: &str) -> Result<Option<UserRecord>, String> {
    conn.query_row(
        "SELECT id, username, is_admin, password_hash FROM users WHERE username = ?1",
        params![username.trim()],
        user_from_row,
    )
    .optional()
    .map_err(sql_err)
}

pub fn user_by_id(conn: &Connection, id: i64) -> Result<Option<UserRecord>, String> {
    conn.query_row(
        "SELECT id, username, is_admin, password_hash FROM users WHERE id = ?1",
        params![id],
        user_from_row,
    )
    .optional()
    .map_err(sql_err)
}

pub fn list_users(conn: &Connection) -> Result<Vec<User>, String> {
    let mut stmt = conn
        .prepare("SELECT id, username, is_admin, password_hash FROM users ORDER BY id")
        .map_err(sql_err)?;
    let rows = stmt.query_map([], user_from_row).map_err(sql_err)?;
    rows.map(|r| r.map(|rec| rec.user))
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(sql_err)
}

pub fn count_users(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
        .map_err(sql_err)
}

/// Replace the password hash and end every session and access token of that user,
/// so a changed or reset password locks out whoever held the old one.
pub fn set_password_hash(
    conn: &Connection,
    user_id: i64,
    password_hash: &str,
) -> Result<(), String> {
    atomic(conn, |tx| {
        let n = tx
            .execute(
                "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                params![password_hash, user_id],
            )
            .map_err(sql_err)?;
        if n == 0 {
            return Err("Không tìm thấy tài khoản.".to_string());
        }
        tx.execute("DELETE FROM sessions WHERE user_id = ?1", params![user_id])
            .map_err(sql_err)?;
        tx.execute(
            "DELETE FROM access_tokens WHERE user_id = ?1",
            params![user_id],
        )
        .map_err(sql_err)?;
        Ok(())
    })
}

// --- sessions ---------------------------------------------------------------

/// Store a session. `token_hash` is a digest of the bearer secret; the secret
/// itself is never written to disk.
pub fn insert_session(
    conn: &Connection,
    token_hash: &str,
    user_id: i64,
    expires_at: i64,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?1, ?2, ?3)",
        params![token_hash, user_id, expires_at],
    )
    .map_err(sql_err)?;
    Ok(())
}

/// The user a live session belongs to. An expired session is deleted and treated
/// as absent; a live one gets its expiry pushed to `renew_until` (sliding expiry).
pub fn session_user(
    conn: &Connection,
    token_hash: &str,
    now: i64,
    renew_until: i64,
) -> Result<Option<User>, String> {
    let found: Option<(i64, i64)> = conn
        .query_row(
            "SELECT user_id, expires_at FROM sessions WHERE token_hash = ?1",
            params![token_hash],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(sql_err)?;
    let Some((user_id, expires_at)) = found else {
        return Ok(None);
    };
    if expires_at <= now {
        delete_session(conn, token_hash)?;
        return Ok(None);
    }
    conn.execute(
        "UPDATE sessions SET expires_at = ?1 WHERE token_hash = ?2",
        params![renew_until, token_hash],
    )
    .map_err(sql_err)?;
    Ok(user_by_id(conn, user_id)?.map(|rec| rec.user))
}

pub fn delete_session(conn: &Connection, token_hash: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM sessions WHERE token_hash = ?1",
        params![token_hash],
    )
    .map_err(sql_err)?;
    Ok(())
}

pub fn delete_expired_sessions(conn: &Connection, now: i64) -> Result<usize, String> {
    conn.execute("DELETE FROM sessions WHERE expires_at <= ?1", params![now])
        .map_err(sql_err)
}

// --- access tokens -----------------------------------------------------------

/// Store a personal access token. Like a session, only the digest is written.
/// Returns the new token's id.
pub fn insert_access_token(
    conn: &Connection,
    user_id: i64,
    token_hash: &str,
    label: &str,
) -> Result<i64, String> {
    let label = label.trim();
    if label.is_empty() {
        return Err("Tên token không được để trống.".to_string());
    }
    if label.chars().count() > TOKEN_LABEL_MAX {
        return Err(format!("Tên token dài quá {TOKEN_LABEL_MAX} ký tự."));
    }
    conn.execute(
        "INSERT INTO access_tokens (user_id, token_hash, label) VALUES (?1, ?2, ?3)",
        params![user_id, token_hash, label],
    )
    .map_err(sql_err)?;
    Ok(conn.last_insert_rowid())
}

/// One token of `user_id`; another user's token is "not found".
pub fn access_token_by_id(
    conn: &Connection,
    user_id: i64,
    id: i64,
) -> Result<Option<AccessToken>, String> {
    conn.query_row(
        "SELECT id, label, created_at, last_used_at FROM access_tokens
         WHERE id = ?1 AND user_id = ?2",
        params![id, user_id],
        access_token_from_row,
    )
    .optional()
    .map_err(sql_err)
}

fn access_token_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<AccessToken> {
    Ok(AccessToken {
        id: r.get(0)?,
        label: r.get(1)?,
        created_at: r.get(2)?,
        last_used_at: r.get(3)?,
    })
}

/// The tokens of `user_id`, newest first.
pub fn list_access_tokens(conn: &Connection, user_id: i64) -> Result<Vec<AccessToken>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, label, created_at, last_used_at FROM access_tokens
             WHERE user_id = ?1 ORDER BY id DESC",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id], access_token_from_row)
        .map_err(sql_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

/// Revoke one token of `user_id`.
pub fn delete_access_token(conn: &Connection, user_id: i64, id: i64) -> Result<(), String> {
    let n = conn
        .execute(
            "DELETE FROM access_tokens WHERE id = ?1 AND user_id = ?2",
            params![id, user_id],
        )
        .map_err(sql_err)?;
    if n == 0 {
        return Err("Không tìm thấy token cần thu hồi.".to_string());
    }
    Ok(())
}

/// The user an access token belongs to, stamping its last use. Tokens do not
/// expire; they end when revoked or when the account's password changes.
pub fn access_token_user(conn: &Connection, token_hash: &str) -> Result<Option<User>, String> {
    let user_id: Option<i64> = conn
        .query_row(
            "SELECT user_id FROM access_tokens WHERE token_hash = ?1",
            params![token_hash],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql_err)?;
    let Some(user_id) = user_id else {
        return Ok(None);
    };
    conn.execute(
        "UPDATE access_tokens SET last_used_at = datetime('now','localtime')
         WHERE token_hash = ?1",
        params![token_hash],
    )
    .map_err(sql_err)?;
    Ok(user_by_id(conn, user_id)?.map(|rec| rec.user))
}

// --- expenses ---------------------------------------------------------------

fn category_belongs(conn: &Connection, user_id: i64, category_id: i64) -> Result<bool, String> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM categories WHERE id = ?1 AND user_id = ?2)",
        params![category_id, user_id],
        |r| r.get(0),
    )
    .map_err(sql_err)
}

/// The refusals an expense's fields can meet, the same for a new one and an edit.
fn check_expense(
    conn: &Connection,
    user_id: i64,
    amount: i64,
    category_id: i64,
    spent_on: &str,
) -> Result<(), String> {
    if amount <= 0 {
        return Err("Số tiền phải lớn hơn 0.".to_string());
    }
    if amount > MAX_AMOUNT {
        return Err("Số tiền vượt quá giới hạn 999.999.999.999 ₫.".to_string());
    }
    if !valid_date(spent_on) {
        return Err(format!(
            "Ngày \"{spent_on}\" không hợp lệ (định dạng YYYY-MM-DD)."
        ));
    }
    if !category_belongs(conn, user_id, category_id)? {
        return Err("Loại chi tiêu không tồn tại.".to_string());
    }
    Ok(())
}

pub fn insert_expense(
    conn: &Connection,
    user_id: i64,
    amount: i64,
    category_id: i64,
    spent_on: &str,
    note: &str,
) -> Result<i64, String> {
    check_expense(conn, user_id, amount, category_id, spent_on)?;
    conn.execute(
        "INSERT INTO expenses (user_id, amount_vnd, category_id, spent_on, note)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![user_id, amount, category_id, spent_on, note.trim()],
    )
    .map_err(sql_err)?;
    Ok(conn.last_insert_rowid())
}

/// Replaces every field of one expense of `user_id`; another user's id reads as absent.
pub fn update_expense(
    conn: &Connection,
    user_id: i64,
    id: i64,
    amount: i64,
    category_id: i64,
    spent_on: &str,
    note: &str,
) -> Result<(), String> {
    check_expense(conn, user_id, amount, category_id, spent_on)?;
    let n = conn
        .execute(
            "UPDATE expenses SET amount_vnd = ?3, category_id = ?4, spent_on = ?5, note = ?6
             WHERE id = ?1 AND user_id = ?2",
            params![id, user_id, amount, category_id, spent_on, note.trim()],
        )
        .map_err(sql_err)?;
    if n == 0 {
        return Err(MISSING_EDIT.to_string());
    }
    Ok(())
}

/// An edit of an expense that does not exist, or is not the caller's.
pub const MISSING_EDIT: &str = "Không tìm thấy khoản chi cần sửa.";

/// One expense of `user_id` with its category; another user's id reads as absent.
pub fn expense_by_id(conn: &Connection, user_id: i64, id: i64) -> Result<Option<Expense>, String> {
    conn.query_row(
        "SELECT e.id, e.amount_vnd, e.category_id, c.name, c.icon, e.spent_on, e.note
         FROM expenses e JOIN categories c ON c.id = e.category_id
         WHERE e.id = ?1 AND e.user_id = ?2",
        params![id, user_id],
        |r| {
            Ok(Expense {
                id: r.get(0)?,
                amount: r.get(1)?,
                category_id: r.get(2)?,
                category_name: r.get(3)?,
                category_icon: r.get(4)?,
                spent_on: r.get(5)?,
                note: r.get(6)?,
            })
        },
    )
    .optional()
    .map_err(sql_err)
}

pub fn remove_expense(conn: &Connection, user_id: i64, id: i64) -> Result<(), String> {
    let n = conn
        .execute(
            "DELETE FROM expenses WHERE id = ?1 AND user_id = ?2",
            params![id, user_id],
        )
        .map_err(sql_err)?;
    if n == 0 {
        return Err("Không tìm thấy khoản chi cần xóa.".to_string());
    }
    Ok(())
}

/// Every expense of `year`-`month` plus the per-day and month totals.
pub fn month_data(
    conn: &Connection,
    user_id: i64,
    year: i32,
    month: u32,
) -> Result<MonthData, String> {
    if !(1..=12).contains(&month) {
        return Err(format!("Tháng \"{month}\" không hợp lệ."));
    }
    let prefix = format!("{year:04}-{month:02}");

    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.amount_vnd, e.category_id, c.name, c.icon, e.spent_on, e.note
             FROM expenses e JOIN categories c ON c.id = e.category_id
             WHERE e.user_id = ?1 AND substr(e.spent_on, 1, 7) = ?2
             ORDER BY e.spent_on DESC, e.id DESC",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id, prefix], |r| {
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

// --- ranges -------------------------------------------------------------------

/// Check a `from..=to` date range and return its length in days (both ends counted).
fn range_days(conn: &Connection, from: &str, to: &str) -> Result<i64, String> {
    for d in [from, to] {
        if !valid_date(d) {
            return Err(format!("Ngày \"{d}\" không hợp lệ (định dạng YYYY-MM-DD)."));
        }
    }
    if from > to {
        return Err(format!(
            "Khoảng ngày không hợp lệ: \"{from}\" ở sau \"{to}\"."
        ));
    }
    conn.query_row(
        "SELECT CAST(julianday(?2) - julianday(?1) AS INTEGER) + 1",
        params![from, to],
        |r| r.get(0),
    )
    .map_err(sql_err)
}

fn period_totals(
    conn: &Connection,
    user_id: i64,
    from: &str,
    to: &str,
    period_len: usize,
) -> Result<Vec<PeriodTotal>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT substr(spent_on, 1, ?4) AS period, SUM(amount_vnd) FROM expenses
             WHERE user_id = ?1 AND spent_on BETWEEN ?2 AND ?3
             GROUP BY period ORDER BY period",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id, from, to, period_len as i64], |r| {
            Ok(PeriodTotal {
                period: r.get(0)?,
                total: r.get(1)?,
            })
        })
        .map_err(sql_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

/// The expenses from `from` to `to` (both included, at most [`MAX_RANGE_DAYS`]),
/// oldest first.
pub fn expenses_between(
    conn: &Connection,
    user_id: i64,
    from: &str,
    to: &str,
) -> Result<Vec<Expense>, String> {
    if range_days(conn, from, to)? > MAX_RANGE_DAYS {
        return Err(format!("Khoảng ngày dài quá {MAX_RANGE_DAYS} ngày."));
    }
    expenses_in_range(conn, user_id, from, to)
}

/// [`expenses_between`] without the length cap, for callers that bound the range
/// themselves (a bank statement's period).
pub fn expenses_in_range(
    conn: &Connection,
    user_id: i64,
    from: &str,
    to: &str,
) -> Result<Vec<Expense>, String> {
    range_days(conn, from, to)?;
    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.amount_vnd, e.category_id, c.name, c.icon, e.spent_on, e.note
             FROM expenses e JOIN categories c ON c.id = e.category_id
             WHERE e.user_id = ?1 AND e.spent_on BETWEEN ?2 AND ?3
             ORDER BY e.spent_on, e.id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id, from, to], |r| {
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
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

/// Total per day from `from` to `to` (both included, at most [`MAX_RANGE_DAYS`]),
/// oldest first. Days with nothing spent are absent; the chart fills them with 0.
pub fn day_totals_between(
    conn: &Connection,
    user_id: i64,
    from: &str,
    to: &str,
) -> Result<Vec<PeriodTotal>, String> {
    if range_days(conn, from, to)? > MAX_RANGE_DAYS {
        return Err(format!("Khoảng ngày dài quá {MAX_RANGE_DAYS} ngày."));
    }
    period_totals(conn, user_id, from, to, 10)
}

/// Total per month (`YYYY-MM`) of the expenses from `from` to `to` (both included),
/// oldest first. Months with nothing spent are absent.
pub fn month_totals_between(
    conn: &Connection,
    user_id: i64,
    from: &str,
    to: &str,
) -> Result<Vec<PeriodTotal>, String> {
    range_days(conn, from, to)?;
    period_totals(conn, user_id, from, to, 7)
}

/// Total per category from `from` to `to` (both included), largest first.
/// Categories with nothing spent are absent.
pub fn category_totals_between(
    conn: &Connection,
    user_id: i64,
    from: &str,
    to: &str,
) -> Result<Vec<CategoryTotal>, String> {
    range_days(conn, from, to)?;
    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.name, c.icon, SUM(e.amount_vnd) AS total
             FROM expenses e JOIN categories c ON c.id = e.category_id
             WHERE e.user_id = ?1 AND e.spent_on BETWEEN ?2 AND ?3
             GROUP BY c.id ORDER BY total DESC, c.sort_order, c.id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id, from, to], |r| {
            Ok(CategoryTotal {
                category_id: r.get(0)?,
                category_name: r.get(1)?,
                category_icon: r.get(2)?,
                total: r.get(3)?,
            })
        })
        .map_err(sql_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

/// Total spent on one day — the reminder's "did I log anything today?".
pub fn day_total(conn: &Connection, user_id: i64, spent_on: &str) -> Result<i64, String> {
    if !valid_date(spent_on) {
        return Err(format!(
            "Ngày \"{spent_on}\" không hợp lệ (định dạng YYYY-MM-DD)."
        ));
    }
    conn.query_row(
        "SELECT COALESCE(SUM(amount_vnd), 0) FROM expenses WHERE user_id = ?1 AND spent_on = ?2",
        params![user_id, spent_on],
        |r| r.get(0),
    )
    .map_err(sql_err)
}

/// An amount counts as frequent once it was logged this many times...
pub const FREQUENT_MIN_COUNT: i64 = 3;
/// ...within this many days, today included.
pub const FREQUENT_WINDOW_DAYS: i64 = 60;
/// Most suggestions the entry form shows.
pub const FREQUENT_LIMIT: i64 = 10;

/// The (amount, category) pairs `user_id` logged at least `FREQUENT_MIN_COUNT`
/// times with a day in the `FREQUENT_WINDOW_DAYS` days up to `today`: most frequent
/// first, ties broken by the most recently saved. At most `FREQUENT_LIMIT`.
pub fn frequent_amounts(
    conn: &Connection,
    user_id: i64,
    today: &str,
) -> Result<Vec<FrequentAmount>, String> {
    if !valid_date(today) {
        return Err(format!(
            "Ngày \"{today}\" không hợp lệ (định dạng YYYY-MM-DD)."
        ));
    }
    let window_start = format!("-{} days", FREQUENT_WINDOW_DAYS - 1);
    let mut stmt = conn
        .prepare(
            "SELECT amount_vnd, category_id, COUNT(*) AS n
             FROM expenses
             WHERE user_id = ?1 AND spent_on BETWEEN date(?2, ?3) AND ?2
             GROUP BY amount_vnd, category_id
             HAVING n >= ?4
             ORDER BY n DESC, MAX(id) DESC
             LIMIT ?5",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(
            params![
                user_id,
                today,
                window_start,
                FREQUENT_MIN_COUNT,
                FREQUENT_LIMIT
            ],
            |r| {
                Ok(FrequentAmount {
                    amount: r.get(0)?,
                    category_id: r.get(1)?,
                    count: r.get(2)?,
                })
            },
        )
        .map_err(sql_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

/// [`frequent_amounts`] up to the server's local today.
pub fn frequent_amounts_now(
    conn: &Connection,
    user_id: i64,
) -> Result<Vec<FrequentAmount>, String> {
    let today: String = conn
        .query_row("SELECT date('now','localtime')", [], |r| r.get(0))
        .map_err(sql_err)?;
    frequent_amounts(conn, user_id, &today)
}

pub fn count_expenses(conn: &Connection, user_id: i64) -> Result<i64, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM expenses WHERE user_id = ?1",
        params![user_id],
        |r| r.get(0),
    )
    .map_err(sql_err)
}

// --- categories -------------------------------------------------------------

pub fn all_categories(conn: &Connection, user_id: i64) -> Result<Vec<Category>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, icon, sort_order FROM categories
             WHERE user_id = ?1 ORDER BY sort_order, id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id], |r| {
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

/// One category of `user_id`; another user's id reads as absent.
pub fn category_by_id(
    conn: &Connection,
    user_id: i64,
    id: i64,
) -> Result<Option<Category>, String> {
    conn.query_row(
        "SELECT id, name, icon, sort_order FROM categories WHERE id = ?1 AND user_id = ?2",
        params![id, user_id],
        |r| {
            Ok(Category {
                id: r.get(0)?,
                name: r.get(1)?,
                icon: r.get(2)?,
                sort_order: r.get(3)?,
            })
        },
    )
    .optional()
    .map_err(sql_err)
}

pub fn insert_category(
    conn: &Connection,
    user_id: i64,
    name: &str,
    icon: &str,
) -> Result<i64, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Tên loại chi tiêu không được để trống.".to_string());
    }
    let next: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM categories WHERE user_id = ?1",
            params![user_id],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    conn.execute(
        "INSERT INTO categories (user_id, name, icon, sort_order) VALUES (?1, ?2, ?3, ?4)",
        params![user_id, name, icon.trim(), next],
    )
    .map_err(|e| unique_or_sql_err(e, duplicate_category(name)))?;
    Ok(conn.last_insert_rowid())
}

pub fn rename_category(
    conn: &Connection,
    user_id: i64,
    id: i64,
    name: &str,
    icon: &str,
) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Tên loại chi tiêu không được để trống.".to_string());
    }
    let n = conn
        .execute(
            "UPDATE categories SET name = ?1, icon = ?2 WHERE id = ?3 AND user_id = ?4",
            params![name, icon.trim(), id, user_id],
        )
        .map_err(|e| unique_or_sql_err(e, duplicate_category(name)))?;
    if n == 0 {
        return Err("Không tìm thấy loại chi tiêu cần sửa.".to_string());
    }
    Ok(())
}

/// Refuses while expenses still reference the category — deleting it would take
/// the user's records with it.
pub fn remove_category(conn: &Connection, user_id: i64, id: i64) -> Result<(), String> {
    if !category_belongs(conn, user_id, id)? {
        return Err("Không tìm thấy loại chi tiêu cần xóa.".to_string());
    }
    let used: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM expenses WHERE category_id = ?1 AND user_id = ?2",
            params![id, user_id],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    if used > 0 {
        return Err(format!(
            "Không thể xóa: còn {used} khoản chi thuộc loại này. \
             Hãy xóa hoặc đổi loại cho các khoản đó trước."
        ));
    }
    conn.execute(
        "DELETE FROM categories WHERE id = ?1 AND user_id = ?2",
        params![id, user_id],
    )
    .map_err(sql_err)?;
    Ok(())
}

fn duplicate_category(name: &str) -> String {
    format!("Loại chi tiêu \"{name}\" đã tồn tại.")
}

/// A UNIQUE violation means the name is taken. Matched on SQLite's extended result
/// code, not on the driver's English message text.
fn unique_or_sql_err(e: rusqlite::Error, duplicate_message: String) -> String {
    match &e {
        rusqlite::Error::SqliteFailure(err, _)
            if err.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            duplicate_message
        }
        _ => sql_err(e),
    }
}

// --- settings ---------------------------------------------------------------

pub fn all_settings(conn: &Connection, user_id: i64) -> Result<BTreeMap<String, String>, String> {
    let mut stmt = conn
        .prepare("SELECT key, value FROM settings WHERE user_id = ?1")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![user_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(sql_err)?;
    let mut map = BTreeMap::new();
    for row in rows {
        let (k, v) = row.map_err(sql_err)?;
        map.insert(k, v);
    }
    Ok(map)
}

pub fn setting(conn: &Connection, user_id: i64, key: &str) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT value FROM settings WHERE user_id = ?1 AND key = ?2",
        params![user_id, key],
        |r| r.get(0),
    )
    .optional()
    .map_err(sql_err)
}

pub fn put_setting(conn: &Connection, user_id: i64, key: &str, value: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > SETTING_KEY_MAX {
        return Err("Tên cài đặt không hợp lệ.".to_string());
    }
    if value.len() > SETTING_VALUE_MAX {
        return Err("Giá trị cài đặt quá dài.".to_string());
    }
    conn.execute(
        "INSERT INTO settings (user_id, key, value) VALUES (?1, ?2, ?3)
         ON CONFLICT(user_id, key) DO UPDATE SET value = excluded.value",
        params![user_id, key, value],
    )
    .map_err(sql_err)?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn mem() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn
    }

    pub(crate) fn user(conn: &Connection, name: &str) -> i64 {
        create_user(conn, name, "hash", false).unwrap()
    }

    pub(crate) fn category_id(conn: &Connection, user_id: i64, name: &str) -> i64 {
        all_categories(conn, user_id)
            .unwrap()
            .into_iter()
            .find(|c| c.name == name)
            .unwrap()
            .id
    }

    // --- ported from the v0.1.0 desktop db.rs, now per user ---

    #[test]
    fn seeds_default_categories_once_per_user() {
        let conn = mem();
        let a = user(&conn, "a");
        assert_eq!(
            all_categories(&conn, a).unwrap().len(),
            SEED_CATEGORIES.len()
        );
        // Re-running the schema init must not duplicate anything.
        init_schema(&conn).unwrap();
        assert_eq!(
            all_categories(&conn, a).unwrap().len(),
            SEED_CATEGORIES.len()
        );
    }

    #[test]
    fn month_data_totals_per_day_and_per_month() {
        let conn = mem();
        let u = user(&conn, "a");
        let food = category_id(&conn, u, "Ăn uống");
        let ride = category_id(&conn, u, "Đi lại");

        insert_expense(&conn, u, 50_000, food, "2026-08-14", "trưa").unwrap();
        insert_expense(&conn, u, 30_000, ride, "2026-08-14", "").unwrap();
        insert_expense(&conn, u, 120_000, food, "2026-08-20", "").unwrap();
        // Another month must not leak into August.
        insert_expense(&conn, u, 999_000, food, "2026-09-01", "").unwrap();

        let m = month_data(&conn, u, 2026, 8).unwrap();
        assert_eq!(m.month_total, 200_000);
        assert_eq!(m.expenses.len(), 3);
        assert_eq!(m.day_totals.get("2026-08-14"), Some(&80_000));
        assert_eq!(m.day_totals.get("2026-08-20"), Some(&120_000));
        assert_eq!(m.day_totals.get("2026-09-01"), None);
        assert_eq!(day_total(&conn, u, "2026-08-14").unwrap(), 80_000);
        assert_eq!(day_total(&conn, u, "2026-08-15").unwrap(), 0);
    }

    #[test]
    fn range_totals_per_day_month_and_category() {
        let conn = mem();
        let a = user(&conn, "a");
        let b = user(&conn, "b");
        let food = category_id(&conn, a, "Ăn uống");
        let travel = category_id(&conn, a, "Đi lại");
        insert_expense(&conn, a, 30_000, food, "2026-01-31", "").unwrap();
        insert_expense(&conn, a, 20_000, food, "2026-02-01", "").unwrap();
        insert_expense(&conn, a, 5_000, travel, "2026-02-01", "").unwrap();
        insert_expense(&conn, a, 100_000, travel, "2026-03-15", "").unwrap();
        insert_expense(&conn, a, 7_000, food, "2026-04-01", "").unwrap(); // outside
        let b_food = category_id(&conn, b, "Ăn uống");
        insert_expense(&conn, b, 999, b_food, "2026-02-01", "").unwrap();

        let days = day_totals_between(&conn, a, "2026-01-31", "2026-03-31").unwrap();
        let pairs: Vec<(&str, i64)> = days.iter().map(|p| (p.period.as_str(), p.total)).collect();
        assert_eq!(
            pairs,
            [
                ("2026-01-31", 30_000),
                ("2026-02-01", 25_000),
                ("2026-03-15", 100_000)
            ]
        );

        let months = month_totals_between(&conn, a, "2026-01-01", "2026-03-31").unwrap();
        let pairs: Vec<(&str, i64)> = months
            .iter()
            .map(|p| (p.period.as_str(), p.total))
            .collect();
        assert_eq!(
            pairs,
            [
                ("2026-01", 30_000),
                ("2026-02", 25_000),
                ("2026-03", 100_000)
            ]
        );

        let cats = category_totals_between(&conn, a, "2026-02-01", "2026-03-31").unwrap();
        let pairs: Vec<(&str, i64)> = cats
            .iter()
            .map(|c| (c.category_name.as_str(), c.total))
            .collect();
        assert_eq!(pairs, [("Đi lại", 105_000), ("Ăn uống", 20_000)]);

        // One day, both ends included.
        assert_eq!(
            day_totals_between(&conn, a, "2026-02-01", "2026-02-01").unwrap()[0].total,
            25_000
        );
        // A leap year fits, one more day does not.
        assert!(day_totals_between(&conn, a, "2028-01-01", "2028-12-31").is_ok());
        assert!(day_totals_between(&conn, a, "2026-01-01", "2027-01-02")
            .unwrap_err()
            .contains("366"));
        // The rows themselves, oldest first, only the owner's.
        let rows = expenses_between(&conn, a, "2026-02-01", "2026-02-01").unwrap();
        assert_eq!(
            rows.iter().map(|e| e.amount).collect::<Vec<_>>(),
            [20_000, 5_000]
        );
        assert!(expenses_between(&conn, a, "2026-01-01", "2027-01-02").is_err());
        // Months and categories take any length.
        assert!(month_totals_between(&conn, a, "2020-01-01", "2026-12-31").is_ok());
        // Bad or reversed ranges.
        assert!(day_totals_between(&conn, a, "2026-02-30", "2026-03-01")
            .unwrap_err()
            .contains("không hợp lệ"));
        assert!(
            category_totals_between(&conn, a, "2026-03-01", "2026-02-01")
                .unwrap_err()
                .contains("ở sau")
        );
    }

    #[test]
    fn rejects_bad_amount_date_and_category() {
        let conn = mem();
        let u = user(&conn, "a");
        let food = category_id(&conn, u, "Ăn uống");
        assert!(insert_expense(&conn, u, 0, food, "2026-08-14", "").is_err());
        assert!(insert_expense(&conn, u, -1, food, "2026-08-14", "").is_err());
        assert!(insert_expense(&conn, u, 1000, food, "14/08/2026", "").is_err());
        assert!(insert_expense(&conn, u, 1000, food, "2026-13-01", "").is_err());
        assert!(insert_expense(&conn, u, 1000, 9999, "2026-08-14", "").is_err());
        // The entry form's limit holds on the server too.
        assert!(insert_expense(&conn, u, MAX_AMOUNT, food, "2026-08-14", "").is_ok());
        assert!(insert_expense(&conn, u, MAX_AMOUNT + 1, food, "2026-08-14", "").is_err());
    }

    #[test]
    fn rejects_dates_that_do_not_exist() {
        let conn = mem();
        let u = user(&conn, "a");
        let food = category_id(&conn, u, "Ăn uống");
        for bad in [
            "2026-02-29",
            "2026-02-31",
            "2026-04-31",
            "2026-00-10",
            "2026-01-00",
        ] {
            assert!(
                insert_expense(&conn, u, 1000, food, bad, "").is_err(),
                "{bad} should be rejected"
            );
        }
        assert!(insert_expense(&conn, u, 1000, food, "2028-02-29", "").is_ok());
        assert!(insert_expense(&conn, u, 1000, food, "2026-12-31", "").is_ok());
    }

    #[test]
    fn renaming_onto_an_existing_name_reports_the_duplicate() {
        let conn = mem();
        let u = user(&conn, "a");
        let id = insert_category(&conn, u, "Cà phê", "☕").unwrap();
        let err = rename_category(&conn, u, id, "Ăn uống", "").unwrap_err();
        assert!(err.contains("đã tồn tại"), "unexpected message: {err}");
    }

    #[test]
    fn delete_category_blocked_while_expenses_remain() {
        let conn = mem();
        let u = user(&conn, "a");
        let food = category_id(&conn, u, "Ăn uống");
        let id = insert_expense(&conn, u, 45_000, food, "2026-08-14", "").unwrap();

        let err = remove_category(&conn, u, food).unwrap_err();
        assert!(err.contains("Không thể xóa"), "unexpected message: {err}");
        assert_eq!(
            all_categories(&conn, u).unwrap().len(),
            SEED_CATEGORIES.len()
        );

        remove_expense(&conn, u, id).unwrap();
        remove_category(&conn, u, food).unwrap();
        assert_eq!(
            all_categories(&conn, u).unwrap().len(),
            SEED_CATEGORIES.len() - 1
        );
    }

    #[test]
    fn category_names_are_unique_and_not_blank() {
        let conn = mem();
        let u = user(&conn, "a");
        assert!(insert_category(&conn, u, "  ", "").is_err());
        insert_category(&conn, u, "Cà phê", "☕").unwrap();
        let err = insert_category(&conn, u, "Cà phê", "☕").unwrap_err();
        assert!(err.contains("đã tồn tại"), "unexpected message: {err}");

        let id = category_id(&conn, u, "Cà phê");
        rename_category(&conn, u, id, "Cafe sáng", "☕").unwrap();
        assert!(all_categories(&conn, u)
            .unwrap()
            .iter()
            .any(|c| c.name == "Cafe sáng"));
    }

    #[test]
    fn settings_round_trip() {
        let conn = mem();
        let u = user(&conn, "a");
        assert_eq!(setting(&conn, u, "reminder_time").unwrap(), None);
        put_setting(&conn, u, "reminder_time", "20:00").unwrap();
        put_setting(&conn, u, "reminder_time", "21:30").unwrap();
        assert_eq!(
            setting(&conn, u, "reminder_time").unwrap(),
            Some("21:30".to_string())
        );
        assert_eq!(all_settings(&conn, u).unwrap().len(), 1);
        assert!(put_setting(&conn, u, "", "x").is_err());
        assert!(put_setting(&conn, u, "k", &"x".repeat(SETTING_VALUE_MAX + 1)).is_err());
    }

    // --- multi-user isolation ---

    #[test]
    fn one_user_cannot_see_or_touch_another_users_rows() {
        let conn = mem();
        let a = user(&conn, "a");
        let b = user(&conn, "b");
        let a_food = category_id(&conn, a, "Ăn uống");
        let a_expense = insert_expense(&conn, a, 50_000, a_food, "2026-08-14", "").unwrap();
        put_setting(&conn, a, "reminder_time", "20:00").unwrap();

        // Reads: B sees nothing of A's.
        assert!(month_data(&conn, b, 2026, 8).unwrap().expenses.is_empty());
        assert_eq!(day_total(&conn, b, "2026-08-14").unwrap(), 0);
        assert!(all_settings(&conn, b).unwrap().is_empty());
        assert!(all_categories(&conn, b)
            .unwrap()
            .iter()
            .all(|c| c.id != a_food));

        // Writes: every attempt on A's ids reads as "not found".
        assert!(remove_expense(&conn, b, a_expense)
            .unwrap_err()
            .contains("Không tìm thấy"));
        assert!(rename_category(&conn, b, a_food, "x", "")
            .unwrap_err()
            .contains("Không tìm thấy"));
        assert!(remove_category(&conn, b, a_food)
            .unwrap_err()
            .contains("Không tìm thấy"));
        assert!(insert_expense(&conn, b, 1000, a_food, "2026-08-14", "")
            .unwrap_err()
            .contains("không tồn tại"));

        // A's data is intact.
        assert_eq!(month_data(&conn, a, 2026, 8).unwrap().month_total, 50_000);
        assert_eq!(
            all_categories(&conn, a).unwrap().len(),
            SEED_CATEGORIES.len()
        );
    }

    #[test]
    fn the_same_category_name_is_fine_across_users() {
        let conn = mem();
        let a = user(&conn, "a");
        let b = user(&conn, "b");
        insert_category(&conn, a, "Cà phê", "☕").unwrap();
        insert_category(&conn, b, "Cà phê", "☕").unwrap();
    }

    // --- users and sessions ---

    #[test]
    fn usernames_are_unique_ignoring_case() {
        let conn = mem();
        create_user(&conn, "Bao", "h", true).unwrap();
        let err = create_user(&conn, "bao", "h", false).unwrap_err();
        assert!(err.contains("đã tồn tại"), "unexpected message: {err}");
        let rec = user_by_name(&conn, "BAO").unwrap().unwrap();
        assert_eq!(rec.user.username, "Bao");
        assert!(rec.user.is_admin);
        assert_eq!(count_users(&conn).unwrap(), 1);
    }

    #[test]
    fn sessions_expire_slide_and_die_with_a_password_change() {
        let conn = mem();
        let u = user(&conn, "a");
        insert_session(&conn, "live", u, 1_000).unwrap();
        insert_session(&conn, "old", u, 100).unwrap();

        // Expired: absent and removed.
        assert_eq!(session_user(&conn, "old", 500, 2_000).unwrap(), None);
        assert_eq!(session_user(&conn, "old", 0, 2_000).unwrap(), None);

        // Live: found, and its expiry slides to renew_until.
        assert_eq!(
            session_user(&conn, "live", 500, 2_000).unwrap().unwrap().id,
            u
        );
        assert!(session_user(&conn, "live", 1_500, 3_000).unwrap().is_some());

        // A new password ends every session of that user.
        set_password_hash(&conn, u, "new").unwrap();
        assert_eq!(session_user(&conn, "live", 1_600, 3_000).unwrap(), None);
        assert_eq!(user_by_id(&conn, u).unwrap().unwrap().password_hash, "new");
    }

    #[test]
    fn access_tokens_belong_to_one_user_and_die_with_a_password_change() {
        let conn = mem();
        let a = user(&conn, "a");
        let b = user(&conn, "b");
        let id = insert_access_token(&conn, a, "hash-a", "  Claude Code  ").unwrap();
        insert_access_token(&conn, b, "hash-b", "b").unwrap();

        // Label trimmed; never used yet.
        let list = list_access_tokens(&conn, a).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].label, "Claude Code");
        assert_eq!(list[0].last_used_at, None);

        // Lookup finds the owner and stamps the use.
        assert_eq!(access_token_user(&conn, "hash-a").unwrap().unwrap().id, a);
        assert!(list_access_tokens(&conn, a).unwrap()[0]
            .last_used_at
            .is_some());
        assert_eq!(access_token_user(&conn, "nope").unwrap(), None);

        // A token is not a session, and the other way round.
        assert_eq!(session_user(&conn, "hash-a", 0, 1).unwrap(), None);

        // Another user's token is not found.
        assert!(delete_access_token(&conn, b, id)
            .unwrap_err()
            .contains("Không tìm thấy"));
        assert!(access_token_by_id(&conn, b, id).unwrap().is_none());

        // Bad labels.
        assert!(insert_access_token(&conn, a, "h2", "   ").is_err());
        assert!(insert_access_token(&conn, a, "h3", &"x".repeat(65)).is_err());

        // A new password ends every token of that user only.
        set_password_hash(&conn, a, "new").unwrap();
        assert_eq!(access_token_user(&conn, "hash-a").unwrap(), None);
        assert!(access_token_user(&conn, "hash-b").unwrap().is_some());

        // Revoke.
        let id = insert_access_token(&conn, a, "hash-a2", "again").unwrap();
        delete_access_token(&conn, a, id).unwrap();
        assert_eq!(access_token_user(&conn, "hash-a2").unwrap(), None);
    }

    fn add(conn: &Connection, u: i64, amount: i64, category: i64, day: &str, times: usize) {
        for _ in 0..times {
            insert_expense(conn, u, amount, category, day, "").unwrap();
        }
    }

    fn pairs(list: &[FrequentAmount]) -> Vec<(i64, i64, i64)> {
        list.iter()
            .map(|f| (f.amount, f.category_id, f.count))
            .collect()
    }

    #[test]
    fn three_times_in_sixty_days_makes_a_suggestion() {
        let conn = mem();
        let u = user(&conn, "an");
        let food = category_id(&conn, u, "Ăn uống");
        let ride = category_id(&conn, u, "Đi lại");
        add(&conn, u, 23_000, food, "2026-11-24", 2);
        add(&conn, u, 15_000, ride, "2026-11-20", 2);
        assert!(frequent_amounts(&conn, u, "2026-11-24").unwrap().is_empty());

        add(&conn, u, 23_000, food, "2026-09-26", 1); // day 60 counting today: inside
        add(&conn, u, 15_000, ride, "2026-09-25", 1); // day 61: outside
        add(&conn, u, 15_000, ride, "2026-11-25", 1); // after today: outside
        assert_eq!(
            pairs(&frequent_amounts(&conn, u, "2026-11-24").unwrap()),
            [(23_000, food, 3)]
        );
    }

    #[test]
    fn suggestions_are_per_category_ranked_and_capped() {
        let conn = mem();
        let u = user(&conn, "an");
        let other = user(&conn, "binh");
        let food = category_id(&conn, u, "Ăn uống");
        let fun = category_id(&conn, u, "Giải trí");
        let theirs = category_id(&conn, other, "Ăn uống");

        // The same amount in two categories is two suggestions.
        add(&conn, u, 50_000, food, "2026-11-01", 3);
        add(&conn, u, 50_000, fun, "2026-11-02", 4);
        // Another account's habits never show up.
        add(&conn, other, 99_000, theirs, "2026-11-03", 9);
        let got = pairs(&frequent_amounts(&conn, u, "2026-11-24").unwrap());
        assert_eq!(got, [(50_000, fun, 4), (50_000, food, 3)]);

        // Ties go to the one saved most recently; the list stops at the limit.
        for i in 0..12 {
            add(&conn, u, 1_000 * (i + 1), food, "2026-11-10", 3);
        }
        let got = pairs(&frequent_amounts(&conn, u, "2026-11-24").unwrap());
        assert_eq!(got.len() as i64, FREQUENT_LIMIT);
        assert_eq!(got[0], (50_000, fun, 4));
        assert_eq!(
            got[1],
            (12_000, food, 3),
            "newest of the 3-count ties first"
        );
    }

    #[test]
    fn suggestions_up_to_now_use_the_local_day() {
        let conn = mem();
        let u = user(&conn, "an");
        let food = category_id(&conn, u, "Ăn uống");
        let today: String = conn
            .query_row("SELECT date('now','localtime')", [], |r| r.get(0))
            .unwrap();
        add(&conn, u, 23_000, food, &today, 3);
        assert_eq!(
            pairs(&frequent_amounts_now(&conn, u).unwrap()),
            [(23_000, food, 3)]
        );
    }

    fn temp_db(tag: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "expense-core-store-{tag}-{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn a_version_1_file_gains_the_log_and_is_stamped_current() {
        let path = temp_db("v1");
        {
            let conn = open(&path).unwrap();
            user(&conn, "an");
            // What a 0.2.0 server left behind: no log table, version 1.
            conn.execute_batch(
                "DROP TRIGGER audit_log_no_update; DROP TRIGGER audit_log_no_delete;
                 DROP TABLE audit_log; PRAGMA user_version = 1;",
            )
            .unwrap();
        }
        let conn = open(&path).unwrap();
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM audit_log", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0);
        assert_eq!(count_users(&conn).unwrap(), 1);
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_version_2_file_gains_access_tokens_and_keeps_its_rows() {
        let path = temp_db("v2");
        {
            let conn = open(&path).unwrap();
            let u = user(&conn, "an");
            let food = category_id(&conn, u, "Ăn uống");
            insert_expense(&conn, u, 50_000, food, "2026-11-24", "").unwrap();
            // What a 0.5.0 server left behind: no token table, version 2.
            conn.execute_batch("DROP TABLE access_tokens; PRAGMA user_version = 2;")
                .unwrap();
        }
        let conn = open(&path).unwrap();
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, 3);
        assert_eq!(SCHEMA_VERSION, 3);
        let u = user_by_name(&conn, "an").unwrap().unwrap().user.id;
        assert_eq!(count_expenses(&conn, u).unwrap(), 1);
        assert!(list_access_tokens(&conn, u).unwrap().is_empty());
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn open_refuses_a_file_from_a_newer_server() {
        let path = temp_db("v3");
        {
            let conn = open(&path).unwrap();
            conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
                .unwrap();
        }
        let err = open(&path).unwrap_err();
        assert!(
            err.contains("phiên bản mới hơn"),
            "unexpected message: {err}"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn atomic_nests_and_rolls_back_only_its_own_part() {
        let conn = mem();
        let u = user(&conn, "an");
        let result: Result<(), String> = atomic(&conn, |c| {
            put_setting(c, u, "outer", "1")?;
            let inner: Result<(), String> = atomic(c, |c| {
                put_setting(c, u, "inner", "1")?;
                Err("stop".to_string())
            });
            assert!(inner.is_err());
            Ok(())
        });
        result.unwrap();
        assert_eq!(setting(&conn, u, "outer").unwrap().as_deref(), Some("1"));
        assert_eq!(setting(&conn, u, "inner").unwrap(), None);

        // A failure of the outer unit undoes everything inside it.
        let _ = atomic(&conn, |c| -> Result<(), String> {
            put_setting(c, u, "gone", "1")?;
            atomic(c, |c| put_setting(c, u, "gone-too", "1"))?;
            Err("stop".to_string())
        });
        assert_eq!(setting(&conn, u, "gone").unwrap(), None);
        assert_eq!(setting(&conn, u, "gone-too").unwrap(), None);
        assert!(conn.is_autocommit(), "no savepoint may stay open");
    }

    #[test]
    fn create_user_and_password_reset_work_inside_an_outer_unit() {
        let conn = mem();
        let id = atomic(&conn, |c| {
            let id = create_user(c, "an", "h", false)?;
            set_password_hash(c, id, "h2")?;
            Ok(id)
        })
        .unwrap();
        assert_eq!(user_by_id(&conn, id).unwrap().unwrap().password_hash, "h2");
        assert!(conn.is_autocommit());
    }

    #[test]
    fn open_refuses_a_v010_desktop_file() {
        let path = crate::legacy::tests::legacy_fixture("refuse");
        let err = open(&path).unwrap_err();
        assert!(err.contains("import-db"), "unexpected message: {err}");
        let _ = std::fs::remove_file(&path);
    }
}
