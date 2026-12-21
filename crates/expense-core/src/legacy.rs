//! Import of a v0.1.0 desktop `data.db` (single user, no owner columns) into one
//! account of the server store.
//!
//! The source file is opened read-only and never changed. Categories are matched
//! by name against the account's own (the seeded defaults have the same names), so
//! re-mapped ids keep every expense on the right category.

use crate::model::Kind;
use crate::store::{atomic, categories, count_expenses, is_legacy, put_setting, sql_err};
use rusqlite::{params, Connection, OpenFlags};
use std::collections::HashMap;
use std::path::Path;

/// Settings that describe one desktop installation rather than the account; they
/// stay behind. (The reminder's "already fired today" marker is kept per device.)
const DEVICE_SETTINGS: [&str; 1] = ["reminder_last_fired"];

/// What one import brought over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub categories_added: usize,
    pub categories_matched: usize,
    pub expenses: usize,
    pub settings: usize,
}

/// Copy every category, expense and account-level setting of the v0.1.0 file at
/// `legacy_path` into the account `user_id`, in one transaction.
///
/// Refuses an account that already has expenses, so running the import twice can
/// never double the records.
pub fn import_legacy(
    conn: &Connection,
    legacy_path: &Path,
    user_id: i64,
) -> Result<ImportReport, String> {
    // Read-only and no create: a mistyped path must fail, not leave an empty file.
    let src = Connection::open_with_flags(legacy_path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(
        |e| {
            format!(
                "Không mở được tệp \"{}\" để nhập. Chi tiết: {e}",
                legacy_path.display()
            )
        },
    )?;
    if !is_legacy(&src).map_err(sql_err)? {
        return Err(format!(
            "\"{}\" không phải tệp dữ liệu của bản desktop 0.1.0.",
            legacy_path.display()
        ));
    }
    let legacy_categories: Vec<(i64, String, String, i64)> = {
        let mut stmt = src
            .prepare("SELECT id, name, icon, sort_order FROM categories ORDER BY sort_order, id")
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .map_err(sql_err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql_err)?
    };
    let legacy_expenses: Vec<(i64, i64, String, String, String)> = {
        let mut stmt = src
            .prepare(
                "SELECT amount_vnd, category_id, spent_on, note, created_at
                 FROM expenses ORDER BY id",
            )
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })
            .map_err(sql_err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql_err)?
    };
    let legacy_settings: Vec<(String, String)> = {
        let mut stmt = src
            .prepare("SELECT key, value FROM settings ORDER BY key")
            .map_err(sql_err)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(sql_err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql_err)?
    };
    drop(src);

    atomic(conn, |tx| {
        // Checked inside the transaction: a running server (WAL) could otherwise add an
        // expense between the check and the inserts. If it writes after this read, the
        // commit fails with SQLITE_BUSY instead of mixing the two.
        if count_expenses(tx, user_id)? > 0 {
            return Err(
            "Tài khoản này đã có dữ liệu chi tiêu; chỉ nhập được vào tài khoản chưa có khoản chi nào."
                .to_string(),
        );
        }
        let mut report = ImportReport {
            categories_added: 0,
            categories_matched: 0,
            expenses: 0,
            settings: 0,
        };

        // A 0.1.0 file holds expenses only. Where one of its categories is named like
        // a default income one ("Lương"), that category, still empty as the account
        // has no records, moves to the expense side: matched as it was, it would turn
        // old spending into income.
        for c in categories(tx, user_id, Kind::Income)? {
            if legacy_categories
                .iter()
                .any(|(_, name, ..)| *name == c.name)
            {
                tx.execute(
                    "UPDATE categories SET kind = ?1 WHERE id = ?2",
                    params![Kind::Expense, c.id],
                )
                .map_err(sql_err)?;
            }
        }

        // Old category id -> the account's category id.
        let existing: HashMap<String, i64> = categories(tx, user_id, Kind::Expense)?
            .into_iter()
            .map(|c| (c.name, c.id))
            .collect();
        let mut next_order: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM categories WHERE user_id = ?1",
                params![user_id],
                |r| r.get(0),
            )
            .map_err(sql_err)?;
        let mut id_map: HashMap<i64, i64> = HashMap::new();
        for (old_id, name, icon, _order) in &legacy_categories {
            let new_id = if let Some(&id) = existing.get(name) {
                report.categories_matched += 1;
                id
            } else {
                tx.execute(
                "INSERT INTO categories (user_id, name, icon, sort_order) VALUES (?1, ?2, ?3, ?4)",
                params![user_id, name, icon, next_order],
            )
            .map_err(sql_err)?;
                next_order += 1;
                report.categories_added += 1;
                tx.last_insert_rowid()
            };
            id_map.insert(*old_id, new_id);
        }

        for (amount, old_category, spent_on, note, created_at) in &legacy_expenses {
            let category_id = *id_map.get(old_category).ok_or_else(|| {
                format!(
                "Tệp nguồn có khoản chi trỏ tới loại chi tiêu không tồn tại (id {old_category})."
            )
            })?;
            tx.execute(
            "INSERT INTO expenses (user_id, amount_vnd, category_id, spent_on, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![user_id, amount, category_id, spent_on, note, created_at],
        )
        .map_err(sql_err)?;
            report.expenses += 1;
        }

        for (key, value) in &legacy_settings {
            if DEVICE_SETTINGS.contains(&key.as_str()) {
                continue;
            }
            put_setting(tx, user_id, key, value)?;
            report.settings += 1;
        }

        Ok(report)
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::store::tests::{mem, user};
    use crate::store::{all_settings, categories, create_user, month_data};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// The exact v0.1.0 schema (src-tauri/src/db.rs `init_schema` as released).
    const V010_SCHEMA: &str = "PRAGMA foreign_keys = ON;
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
         );";

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    /// A v0.1.0 file on disk: the seeded categories in v0.1.0 order but with
    /// different ids than a fresh account gets, one custom category, five expenses
    /// across two months and three settings.
    pub(crate) fn legacy_fixture(tag: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "expense-core-legacy-{tag}-{}-{}.db",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_file(&path);
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(V010_SCHEMA).unwrap();
        // Ids start at 10 so a naive id copy would point at the wrong rows.
        conn.execute_batch(
            "INSERT INTO categories (id, name, icon, sort_order) VALUES
                 (10, 'Ăn uống', '🍜', 0), (11, 'Đi lại', '🛵', 1), (12, 'Khác', '📦', 2),
                 (13, 'Cà phê', '☕', 3);
             INSERT INTO expenses (amount_vnd, category_id, spent_on, note, created_at) VALUES
                 (50000, 10, '2026-08-14', 'trưa', '2026-08-14 12:00:00'),
                 (30000, 11, '2026-08-14', '', '2026-08-14 18:00:00'),
                 (25000, 13, '2026-08-15', 'sáng', '2026-08-15 08:00:00'),
                 (120000, 10, '2026-08-20', '', '2026-08-20 19:00:00'),
                 (99000, 12, '2026-09-01', '', '2026-09-01 10:00:00');
             INSERT INTO settings (key, value) VALUES
                 ('reminder_time', '21:15'), ('reminder_enabled', '1'),
                 ('reminder_last_fired', '2026-09-01');",
        )
        .unwrap();
        path
    }

    #[test]
    fn imports_every_row_onto_the_right_categories() {
        let path = legacy_fixture("full");
        let before = std::fs::read(&path).unwrap();

        let conn = mem();
        let _other = user(&conn, "someone-else"); // shifts the new account's ids
        let u = user(&conn, "bao");

        let report = import_legacy(&conn, &path, u).unwrap();
        assert_eq!(
            report,
            ImportReport {
                categories_added: 1,   // Cà phê
                categories_matched: 3, // Ăn uống, Đi lại, Khác
                expenses: 5,
                settings: 2, // reminder_last_fired belongs to a device, not the account
            }
        );

        // Totals computed independently from the fixture's literal amounts.
        let aug = month_data(&conn, u, 2026, 8).unwrap();
        assert_eq!(aug.month_total, 50_000 + 30_000 + 25_000 + 120_000);
        assert_eq!(aug.day_totals.get("2026-08-14"), Some(&80_000));
        assert_eq!(month_data(&conn, u, 2026, 9).unwrap().month_total, 99_000);

        // Every expense kept its category by name, not by the old id.
        let by_note: Vec<(String, String)> = aug
            .expenses
            .iter()
            .map(|e| (e.spent_on.clone(), e.category_name.clone()))
            .collect();
        assert!(by_note.contains(&("2026-08-15".into(), "Cà phê".into())));
        assert!(by_note.contains(&("2026-08-20".into(), "Ăn uống".into())));
        assert!(by_note.contains(&("2026-08-14".into(), "Đi lại".into())));

        assert_eq!(categories(&conn, u, Kind::Expense).unwrap().len(), 8 + 1);
        let settings = all_settings(&conn, u).unwrap();
        assert_eq!(
            settings.get("reminder_time").map(String::as_str),
            Some("21:15")
        );
        assert!(!settings.contains_key("reminder_last_fired"));

        // The source file is byte-for-byte unchanged.
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn old_spending_named_like_an_income_category_stays_spending() {
        let path = legacy_fixture("luong");
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "INSERT INTO categories (id, name, icon, sort_order) VALUES (20, 'Lương', '🤑', 4);
                 INSERT INTO expenses (amount_vnd, category_id, spent_on)
                     VALUES (2000000, 20, '2026-08-25');",
            )
            .unwrap();
        let conn = mem();
        let u = user(&conn, "bao");
        import_legacy(&conn, &path, u).unwrap();

        assert_eq!(
            month_data(&conn, u, 2026, 8).unwrap().month_total,
            225_000 + 2_000_000
        );
        let income = categories(&conn, u, Kind::Income).unwrap();
        assert!(income.iter().all(|c| c.name != "Lương"));
        assert_eq!(income.len(), 3);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn refuses_an_account_that_already_has_expenses() {
        let path = legacy_fixture("twice");
        let conn = mem();
        let u = create_user(&conn, "bao", "h", false).unwrap();
        import_legacy(&conn, &path, u).unwrap();

        let err = import_legacy(&conn, &path, u).unwrap_err();
        assert!(err.contains("đã có dữ liệu"), "unexpected message: {err}");
        // Nothing doubled.
        assert_eq!(month_data(&conn, u, 2026, 8).unwrap().expenses.len(), 4);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn refuses_a_file_that_is_not_a_v010_database() {
        let conn = mem();
        let u = user(&conn, "bao");

        let missing = std::env::temp_dir().join("expense-core-legacy-does-not-exist.db");
        let _ = std::fs::remove_file(&missing);
        assert!(import_legacy(&conn, &missing, u).is_err());
        // Opening read-only must not have created it.
        assert!(!missing.exists());

        // A server database is not a v0.1.0 file.
        let server_file = std::env::temp_dir().join(format!(
            "expense-core-legacy-server-{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&server_file);
        drop(crate::store::open(&server_file).unwrap());
        let err = import_legacy(&conn, &server_file, u).unwrap_err();
        assert!(err.contains("0.1.0"), "unexpected message: {err}");
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", server_file.display()));
        }
    }
}
