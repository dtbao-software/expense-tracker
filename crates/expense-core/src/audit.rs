//! The append-only change log ("Nhật ký thay đổi").
//!
//! Every change to an account's data goes through one of the operations here,
//! which runs the store change and writes its log row in one atomic unit
//! ([`store::atomic`]): a refused change leaves no row, and a committed change
//! cannot lose its row. The table itself refuses `UPDATE` and `DELETE`
//! (triggers in [`store::init_schema`]), so nobody, administrators included, can
//! rewrite what happened through the app or its CLI.

use crate::legacy::{self, ImportReport};
use crate::model::{AuditEntry, Category, Expense, Kind};
use crate::store::{self, sql_err};
use crate::User;
use rusqlite::{params, Connection};
use std::path::Path;

/// The change came through the REST API (web or desktop app).
pub const VIA_API: &str = "api";
/// The change came from the server's command line.
pub const VIA_CLI: &str = "cli";
/// The change came from an AI assistant through `/mcp`, on the account's token.
pub const VIA_MCP: &str = "mcp";

/// Settings that change on every save as a convenience, not as a decision of the
/// user; logging them would bury the real changes.
pub const UNAUDITED_SETTINGS: [&str; 2] = ["last_category_id", "last_income_category_id"];

/// Rows the admin view loads at once.
pub const PAGE_SIZE: i64 = 100;

// A record of either side: the summary says "khoản chi" or "khoản thu".
pub const EXPENSE_ADD: &str = "expense.add";
pub const EXPENSE_UPDATE: &str = "expense.update";
pub const EXPENSE_DELETE: &str = "expense.delete";
pub const CATEGORY_ADD: &str = "category.add";
pub const CATEGORY_UPDATE: &str = "category.update";
pub const CATEGORY_DELETE: &str = "category.delete";
pub const SETTING_SET: &str = "setting.set";
pub const PASSWORD_CHANGE: &str = "password.change";
pub const USER_CREATE: &str = "user.create";
pub const USER_PASSWORD_RESET: &str = "user.password_reset";
pub const IMPORT_LEGACY: &str = "import.legacy";
pub const TOKEN_CREATE: &str = "token.create";
pub const TOKEN_REVOKE: &str = "token.revoke";

/// Who made a change. The name is copied into the row, so the log still reads
/// right if the account is renamed or removed later.
#[derive(Debug, Clone, PartialEq)]
pub struct Actor {
    pub id: Option<i64>,
    pub name: String,
    pub via: &'static str,
}

impl Actor {
    /// A signed-in account acting through the API.
    pub fn user(user: &User) -> Self {
        Self {
            id: Some(user.id),
            name: user.username.clone(),
            via: VIA_API,
        }
    }

    /// A signed-in account acting through an AI assistant on `/mcp`.
    pub fn mcp(user: &User) -> Self {
        Self {
            via: VIA_MCP,
            ..Self::user(user)
        }
    }

    /// The operator running a server command.
    pub fn cli() -> Self {
        Self {
            id: None,
            name: "CLI (máy chủ)".to_string(),
            via: VIA_CLI,
        }
    }
}

/// Append one row. `owner_id` is the account whose data changed; its current name
/// is copied into the row.
pub fn record(
    conn: &Connection,
    actor: &Actor,
    owner_id: Option<i64>,
    action: &str,
    summary: &str,
) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO audit_log (actor_id, actor_name, owner_id, owner_name, action, summary, via)
         VALUES (?1, ?2, ?3, (SELECT username FROM users WHERE id = ?3), ?4, ?5, ?6)",
        params![actor.id, actor.name, owner_id, action, summary, actor.via],
    )
    .map_err(sql_err)?;
    Ok(conn.last_insert_rowid())
}

/// Newest first; with `before`, only rows older than that id (the next page).
pub fn list(conn: &Connection, before: Option<i64>, limit: i64) -> Result<Vec<AuditEntry>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, at, actor_name, owner_name, action, summary, via FROM audit_log
             WHERE ?1 IS NULL OR id < ?1
             ORDER BY id DESC LIMIT ?2",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![before, limit], |r| {
            Ok(AuditEntry {
                id: r.get(0)?,
                at: r.get(1)?,
                actor_name: r.get(2)?,
                owner_name: r.get(3)?,
                action: r.get(4)?,
                summary: r.get(5)?,
                via: r.get(6)?,
            })
        })
        .map_err(sql_err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(sql_err)
}

/// `23000` -> `23.000 ₫`, the way the app writes money.
fn vnd(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if amount < 0 { "-" } else { "" };
    format!("{sign}{grouped} ₫")
}

/// `2026-11-24` -> `24/11/2026`.
fn day(spent_on: &str) -> String {
    match (spent_on.get(0..4), spent_on.get(5..7), spent_on.get(8..10)) {
        (Some(y), Some(m), Some(d)) => format!("{d}/{m}/{y}"),
        _ => spent_on.to_string(),
    }
}

fn label(icon: &str, name: &str) -> String {
    if icon.is_empty() {
        name.to_string()
    } else {
        format!("{icon} {name}")
    }
}

/// `khoản chi 23.000 ₫ · 🍜 Ăn uống · 24/11/2026 · note`
fn describe(e: &Expense) -> String {
    let mut text = format!(
        "{} {} · {} · {}",
        e.kind.record_noun(),
        vnd(e.amount),
        label(&e.category_icon, &e.category_name),
        day(&e.spent_on)
    );
    if !e.note.is_empty() {
        text.push_str(" · ");
        text.push_str(&e.note);
    }
    text
}

/// The result of an edit; its side is named only when the edit changed it.
fn after_edit(before: &Expense, after: &Expense) -> String {
    let text = describe(after);
    if before.kind != after.kind {
        return text;
    }
    match text.strip_prefix(after.kind.record_noun()) {
        Some(rest) => rest.trim_start().to_string(),
        None => text,
    }
}

fn not_found(e: Option<Expense>) -> Result<Expense, String> {
    e.ok_or_else(|| "Không tìm thấy khoản chi cần xóa.".to_string())
}

pub fn add_expense(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    amount: i64,
    category_id: i64,
    spent_on: &str,
    note: &str,
) -> Result<i64, String> {
    store::atomic(conn, |c| {
        let id = store::insert_expense(c, user_id, amount, category_id, spent_on, note)?;
        let saved = not_found(store::expense_by_id(c, user_id, id)?)?;
        record(
            c,
            actor,
            Some(user_id),
            EXPENSE_ADD,
            &format!("Thêm {}", describe(&saved)),
        )?;
        Ok(id)
    })
}

#[allow(clippy::too_many_arguments)]
pub fn update_expense(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    id: i64,
    amount: i64,
    category_id: i64,
    spent_on: &str,
    note: &str,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        let missing = || store::MISSING_EDIT.to_string();
        let before = store::expense_by_id(c, user_id, id)?.ok_or_else(missing)?;
        store::update_expense(c, user_id, id, amount, category_id, spent_on, note)?;
        let after = store::expense_by_id(c, user_id, id)?.ok_or_else(missing)?;
        record(
            c,
            actor,
            Some(user_id),
            EXPENSE_UPDATE,
            &format!(
                "Sửa {} → {}",
                describe(&before),
                after_edit(&before, &after)
            ),
        )?;
        Ok(())
    })
}

pub fn remove_expense(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    id: i64,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        let gone = not_found(store::expense_by_id(c, user_id, id)?)?;
        store::remove_expense(c, user_id, id)?;
        record(
            c,
            actor,
            Some(user_id),
            EXPENSE_DELETE,
            &format!("Xóa {}", describe(&gone)),
        )?;
        Ok(())
    })
}

pub fn add_category(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    name: &str,
    icon: &str,
    kind: Kind,
) -> Result<i64, String> {
    store::atomic(conn, |c| {
        let id = store::insert_category(c, user_id, name, icon, kind)?;
        // Read back: the store trims what was typed.
        let added = store::category_by_id(c, user_id, id)?
            .ok_or_else(|| "Không tìm thấy loại vừa thêm.".to_string())?;
        record(
            c,
            actor,
            Some(user_id),
            CATEGORY_ADD,
            &format!(
                "Thêm loại {}{}",
                if kind == Kind::Income { "thu " } else { "" },
                label(&added.icon, &added.name)
            ),
        )?;
        Ok(id)
    })
}

/// Rename a category and, with `kind`, put it on that side: a move carries every
/// record in it and gets a log row of its own. `None` keeps the side.
pub fn update_category(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    id: i64,
    name: &str,
    icon: &str,
    kind: Option<Kind>,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        let before = store::category_by_id(c, user_id, id)?;
        // The store owns the refusals (blank name, duplicate, not found).
        store::rename_category(c, user_id, id, name, icon)?;
        let (Some(before), Some(after)) = (before, store::category_by_id(c, user_id, id)?) else {
            return Err("Không tìm thấy loại cần sửa.".to_string());
        };
        let moved_to = kind.filter(|k| *k != before.kind);
        let shown = |c: &Category| label(&c.icon, &c.name);
        if moved_to.is_none() || shown(&before) != shown(&after) {
            record(
                c,
                actor,
                Some(user_id),
                CATEGORY_UPDATE,
                &format!("Sửa loại {} → {}", shown(&before), shown(&after)),
            )?;
        }
        if let Some(to) = moved_to {
            let records = store::set_category_kind(c, user_id, id, to)?;
            record(
                c,
                actor,
                Some(user_id),
                CATEGORY_UPDATE,
                &format!(
                    "Chuyển loại {} từ {} sang {} ({records} khoản)",
                    shown(&after),
                    before.kind.label(),
                    to.label()
                ),
            )?;
        }
        Ok(())
    })
}

pub fn remove_category(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    id: i64,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        let before = store::category_by_id(c, user_id, id)?;
        store::remove_category(c, user_id, id)?;
        let Some(before) = before else {
            return Err("Không tìm thấy loại cần xóa.".to_string());
        };
        record(
            c,
            actor,
            Some(user_id),
            CATEGORY_DELETE,
            &format!("Xóa loại {}", label(&before.icon, &before.name)),
        )?;
        Ok(())
    })
}

pub fn put_setting(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    key: &str,
    value: &str,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        store::put_setting(c, user_id, key, value)?;
        if !UNAUDITED_SETTINGS.contains(&key) {
            record(
                c,
                actor,
                Some(user_id),
                SETTING_SET,
                &format!("Đặt {key} = {value}"),
            )?;
        }
        Ok(())
    })
}

/// A user changing their own password. Ends every session of the account (the
/// caller re-adds the one making the change).
pub fn change_password(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    password_hash: &str,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        store::set_password_hash(c, user_id, password_hash)?;
        record(c, actor, Some(user_id), PASSWORD_CHANGE, "Đổi mật khẩu")?;
        Ok(())
    })
}

/// An administrator (or the CLI) setting another account's password; ends every
/// session of that account.
pub fn reset_password(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    password_hash: &str,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        store::set_password_hash(c, user_id, password_hash)?;
        let name = store::user_by_id(c, user_id)?
            .map(|r| r.user.username)
            .unwrap_or_default();
        record(
            c,
            actor,
            Some(user_id),
            USER_PASSWORD_RESET,
            &format!("Đặt lại mật khẩu cho {name}"),
        )?;
        Ok(())
    })
}

/// A user creating a personal access token for the `/mcp` endpoint.
pub fn create_access_token(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    token_hash: &str,
    label: &str,
) -> Result<i64, String> {
    store::atomic(conn, |c| {
        let id = store::insert_access_token(c, user_id, token_hash, label)?;
        record(
            c,
            actor,
            Some(user_id),
            TOKEN_CREATE,
            &format!("Tạo token MCP \"{}\"", label.trim()),
        )?;
        Ok(id)
    })
}

/// A user revoking one of their access tokens.
pub fn revoke_access_token(
    conn: &Connection,
    actor: &Actor,
    user_id: i64,
    id: i64,
) -> Result<(), String> {
    store::atomic(conn, |c| {
        let token = store::access_token_by_id(c, user_id, id)?
            .ok_or_else(|| "Không tìm thấy token cần thu hồi.".to_string())?;
        store::delete_access_token(c, user_id, id)?;
        record(
            c,
            actor,
            Some(user_id),
            TOKEN_REVOKE,
            &format!("Thu hồi token MCP \"{}\"", token.label),
        )?;
        Ok(())
    })
}

pub fn create_user(
    conn: &Connection,
    actor: &Actor,
    username: &str,
    password_hash: &str,
    is_admin: bool,
) -> Result<i64, String> {
    store::atomic(conn, |c| {
        let id = store::create_user(c, username, password_hash, is_admin)?;
        let name = store::user_by_id(c, id)?
            .map(|r| r.user.username)
            .unwrap_or_default();
        let role = if is_admin { " (quản trị)" } else { "" };
        record(
            c,
            actor,
            Some(id),
            USER_CREATE,
            &format!("Tạo tài khoản {name}{role}"),
        )?;
        Ok(id)
    })
}

pub fn import_legacy(
    conn: &Connection,
    actor: &Actor,
    legacy_path: &Path,
    user_id: i64,
) -> Result<ImportReport, String> {
    store::atomic(conn, |c| {
        let r = legacy::import_legacy(c, legacy_path, user_id)?;
        let file = legacy_path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        record(
            c,
            actor,
            Some(user_id),
            IMPORT_LEGACY,
            &format!(
                "Nhập dữ liệu bản 0.1.0 từ \"{file}\": {} khoản chi, {} loại mới, \
                 {} loại trùng tên được gộp, {} cài đặt",
                r.expenses, r.categories_added, r.categories_matched, r.settings
            ),
        )?;
        Ok(r)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::{category_id, mem, user};

    fn rows(conn: &Connection) -> Vec<AuditEntry> {
        list(conn, None, 1000).unwrap()
    }

    fn actor(conn: &Connection, id: i64) -> Actor {
        Actor::user(&store::user_by_id(conn, id).unwrap().unwrap().user)
    }

    #[test]
    fn every_expense_change_writes_one_row() {
        let conn = mem();
        let u = user(&conn, "an");
        let a = actor(&conn, u);
        let food = category_id(&conn, u, "Ăn uống");

        let id = add_expense(&conn, &a, u, 23_000, food, "2026-11-24", " trưa ").unwrap();
        remove_expense(&conn, &a, u, id).unwrap();

        let log = rows(&conn);
        assert_eq!(log.len(), 2);
        assert_eq!(log[0].action, EXPENSE_DELETE);
        assert_eq!(log[1].action, EXPENSE_ADD);
        assert_eq!(
            log[1].summary,
            "Thêm khoản chi 23.000 ₫ · 🍜 Ăn uống · 24/11/2026 · trưa"
        );
        assert_eq!(
            log[0].summary,
            "Xóa khoản chi 23.000 ₫ · 🍜 Ăn uống · 24/11/2026 · trưa"
        );
        assert_eq!(log[1].actor_name, "an");
        assert_eq!(log[1].owner_name.as_deref(), Some("an"));
        assert_eq!(log[1].via, VIA_API);
    }

    #[test]
    fn an_edited_expense_logs_before_and_after() {
        let conn = mem();
        let u = user(&conn, "an");
        let a = actor(&conn, u);
        let food = category_id(&conn, u, "Ăn uống");
        let travel = category_id(&conn, u, "Đi lại");
        let id = add_expense(&conn, &a, u, 23_000, food, "2026-11-24", "trưa").unwrap();

        update_expense(&conn, &a, u, id, 25_000, travel, "2026-11-23", " xe ôm ").unwrap();

        let saved = store::expense_by_id(&conn, u, id).unwrap().unwrap();
        assert_eq!(
            (
                saved.amount,
                saved.category_id,
                saved.spent_on.as_str(),
                saved.note.as_str()
            ),
            (25_000, travel, "2026-11-23", "xe ôm")
        );
        let log = rows(&conn);
        assert_eq!(log.len(), 2);
        assert_eq!(log[0].action, EXPENSE_UPDATE);
        assert_eq!(
            log[0].summary,
            "Sửa khoản chi 23.000 ₫ · 🍜 Ăn uống · 24/11/2026 · trưa → 25.000 ₫ · 🛵 Đi lại · 23/11/2026 · xe ôm"
        );
    }

    #[test]
    fn a_refused_edit_keeps_the_expense_as_it_was() {
        let conn = mem();
        let a_id = user(&conn, "a");
        let b_id = user(&conn, "b");
        let a = actor(&conn, a_id);
        let a_food = category_id(&conn, a_id, "Ăn uống");
        let b_food = category_id(&conn, b_id, "Ăn uống");
        let id = add_expense(&conn, &a, a_id, 23_000, a_food, "2026-11-24", "").unwrap();

        assert!(update_expense(&conn, &a, a_id, id, 0, a_food, "2026-11-24", "").is_err());
        assert!(update_expense(&conn, &a, a_id, id, 1_000, b_food, "2026-11-24", "").is_err());
        assert!(update_expense(&conn, &a, a_id, id, 1_000, a_food, "2026-02-30", "").is_err());
        let missing = update_expense(&conn, &a, a_id, 9999, 1_000, a_food, "2026-11-24", "");
        assert!(missing.unwrap_err().contains("Không tìm thấy"));
        // Another user's expense reads as absent, never as editable.
        let b = actor(&conn, b_id);
        assert!(update_expense(&conn, &b, b_id, id, 1_000, b_food, "2026-11-24", "").is_err());

        let kept = store::expense_by_id(&conn, a_id, id).unwrap().unwrap();
        assert_eq!((kept.amount, kept.category_id), (23_000, a_food));
        assert_eq!(rows(&conn).len(), 1, "only the add is logged");
    }

    #[test]
    fn a_refused_change_writes_nothing_and_changes_nothing() {
        let conn = mem();
        let a_id = user(&conn, "a");
        let b_id = user(&conn, "b");
        let a = actor(&conn, a_id);
        let b_food = category_id(&conn, b_id, "Ăn uống");
        let a_food = category_id(&conn, a_id, "Ăn uống");

        assert!(add_expense(&conn, &a, a_id, 0, a_food, "2026-11-24", "").is_err());
        assert!(add_expense(&conn, &a, a_id, 1000, b_food, "2026-11-24", "").is_err());
        assert!(remove_expense(&conn, &a, a_id, 9999).is_err());
        assert!(add_category(&conn, &a, a_id, "Ăn uống", "", Kind::Expense).is_err());
        assert!(update_category(&conn, &a, a_id, b_food, "x", "", None).is_err());
        assert!(remove_category(&conn, &a, a_id, b_food).is_err());
        assert!(reset_password(&conn, &a, 9999, "h").is_err());
        assert!(create_user(&conn, &a, "B", "h", false).is_err());

        assert!(rows(&conn).is_empty());
    }

    #[test]
    fn category_changes_show_before_and_after() {
        let conn = mem();
        let u = user(&conn, "an");
        let a = actor(&conn, u);
        let id = add_category(&conn, &a, u, " Cà phê ", "☕", Kind::Expense).unwrap();
        update_category(&conn, &a, u, id, "Cafe sáng", "☕", None).unwrap();
        remove_category(&conn, &a, u, id).unwrap();

        let log = rows(&conn);
        let summaries: Vec<&str> = log.iter().rev().map(|e| e.summary.as_str()).collect();
        assert_eq!(
            summaries,
            [
                "Thêm loại ☕ Cà phê",
                "Sửa loại ☕ Cà phê → ☕ Cafe sáng",
                "Xóa loại ☕ Cafe sáng",
            ]
        );
    }

    #[test]
    fn the_remembered_category_is_not_logged() {
        let conn = mem();
        let u = user(&conn, "an");
        let a = actor(&conn, u);
        put_setting(&conn, &a, u, "last_category_id", "3").unwrap();
        put_setting(&conn, &a, u, "reminder_time", "21:30").unwrap();

        let log = rows(&conn);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].action, SETTING_SET);
        assert_eq!(log[0].summary, "Đặt reminder_time = 21:30");
        assert_eq!(
            store::setting(&conn, u, "last_category_id")
                .unwrap()
                .as_deref(),
            Some("3")
        );
    }

    #[test]
    fn admin_and_cli_actions_name_the_actor_and_the_owner() {
        let conn = mem();
        let admin = store::create_user(&conn, "admin", "h", true).unwrap();
        let by_admin = actor(&conn, admin);

        let an = create_user(&conn, &by_admin, "an", "h", false).unwrap();
        reset_password(&conn, &by_admin, an, "h2").unwrap();
        create_user(&conn, &Actor::cli(), "boss", "h", true).unwrap();
        change_password(&conn, &actor(&conn, an), an, "h3").unwrap();

        let log = rows(&conn);
        let line = |i: usize| {
            let e = &log[i];
            (
                e.actor_name.as_str(),
                e.owner_name.as_deref(),
                e.action.as_str(),
                e.summary.as_str(),
                e.via.as_str(),
            )
        };
        assert_eq!(
            line(3),
            ("admin", Some("an"), USER_CREATE, "Tạo tài khoản an", "api")
        );
        assert_eq!(
            line(2),
            (
                "admin",
                Some("an"),
                USER_PASSWORD_RESET,
                "Đặt lại mật khẩu cho an",
                "api"
            )
        );
        assert_eq!(
            line(1),
            (
                "CLI (máy chủ)",
                Some("boss"),
                USER_CREATE,
                "Tạo tài khoản boss (quản trị)",
                "cli"
            )
        );
        assert_eq!(
            line(0),
            ("an", Some("an"), PASSWORD_CHANGE, "Đổi mật khẩu", "api")
        );
        assert_eq!(
            store::user_by_id(&conn, an).unwrap().unwrap().password_hash,
            "h3"
        );
    }

    #[test]
    fn import_is_one_row_and_still_refuses_twice() {
        let path = crate::legacy::tests::legacy_fixture("audit");
        let conn = mem();
        let u = user(&conn, "bao");
        let cli = Actor::cli();
        import_legacy(&conn, &cli, &path, u).unwrap();
        assert!(import_legacy(&conn, &cli, &path, u).is_err());
        let _ = std::fs::remove_file(&path);

        let log = rows(&conn);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].action, IMPORT_LEGACY);
        assert!(log[0].summary.contains("5 khoản chi"), "{}", log[0].summary);
        assert_eq!(log[0].owner_name.as_deref(), Some("bao"));
    }

    #[test]
    fn the_log_can_be_added_to_but_never_edited_or_deleted() {
        let conn = mem();
        let u = user(&conn, "an");
        record(&conn, &actor(&conn, u), Some(u), SETTING_SET, "x").unwrap();
        assert!(conn
            .execute("UPDATE audit_log SET summary = 'y'", [])
            .is_err());
        assert!(conn.execute("DELETE FROM audit_log", []).is_err());
        assert_eq!(rows(&conn)[0].summary, "x");
    }

    #[test]
    fn pages_go_strictly_backwards() {
        let conn = mem();
        let u = user(&conn, "an");
        let a = actor(&conn, u);
        let ids: Vec<i64> = (0..5)
            .map(|i| record(&conn, &a, Some(u), SETTING_SET, &i.to_string()).unwrap())
            .collect();
        let first = list(&conn, None, 2).unwrap();
        assert_eq!(
            first.iter().map(|e| e.id).collect::<Vec<_>>(),
            [ids[4], ids[3]]
        );
        let next = list(&conn, Some(ids[3]), 2).unwrap();
        assert_eq!(
            next.iter().map(|e| e.id).collect::<Vec<_>>(),
            [ids[2], ids[1]]
        );
        let last = list(&conn, Some(ids[1]), 2).unwrap();
        assert_eq!(last.iter().map(|e| e.id).collect::<Vec<_>>(), [ids[0]]);
    }

    #[test]
    fn the_log_outlives_the_account_it_names() {
        let conn = mem();
        let u = user(&conn, "an");
        record(&conn, &actor(&conn, u), Some(u), SETTING_SET, "x").unwrap();
        conn.execute("DELETE FROM users WHERE id = ?1", params![u])
            .unwrap();
        let log = rows(&conn);
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].owner_name.as_deref(), Some("an"));
    }
}
