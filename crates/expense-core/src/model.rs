//! Types exchanged as JSON (camelCase, matching `src/lib/api.ts`) and the input
//! rules shared by every part of the product.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Which side of the book something is on. The side belongs to the category; a
/// record is on the side of its category, so the two can never disagree.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Money out ("Chi").
    Expense,
    /// Money in ("Thu").
    Income,
}

impl Kind {
    /// The value stored in `categories.kind`, the same word the JSON uses.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Expense => "expense",
            Kind::Income => "income",
        }
    }

    /// The side as the app names it.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Expense => "Chi",
            Kind::Income => "Thu",
        }
    }

    /// One record of this side, inside a sentence.
    pub fn record_noun(self) -> &'static str {
        match self {
            Kind::Expense => "khoản chi",
            Kind::Income => "khoản thu",
        }
    }

    /// A category of this side, at the start of a sentence.
    pub fn category_noun(self) -> &'static str {
        match self {
            Kind::Expense => "Loại chi tiêu",
            Kind::Income => "Loại thu",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub sort_order: i64,
    pub kind: Kind,
}

/// One record of the book: an expense, or an income when its category is one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: i64,
    pub amount: i64,
    pub category_id: i64,
    pub category_name: String,
    pub category_icon: String,
    /// The day it happened, `YYYY-MM-DD`.
    pub spent_on: String,
    pub note: String,
    /// The side of its category.
    pub kind: Kind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonthData {
    /// The month's expenses, newest first. Like the two totals below, income is not
    /// in it: apps from before income existed read these three as spending.
    pub expenses: Vec<Expense>,
    /// `"YYYY-MM-DD"` -> total spent that day, so the calendar can render directly.
    pub day_totals: BTreeMap<String, i64>,
    /// Total spent in the month.
    pub month_total: i64,
    /// The month's incomes, newest first.
    pub incomes: Vec<Expense>,
    /// `"YYYY-MM-DD"` -> total received that day.
    pub income_day_totals: BTreeMap<String, i64>,
    /// Total received in the month.
    pub income_total: i64,
}

/// An account as the API shows it; never carries the password hash.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub username: String,
    pub is_admin: bool,
}

/// An amount the user keeps logging in the same category: the entry form offers it
/// as a one-click suggestion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FrequentAmount {
    pub amount: i64,
    pub category_id: i64,
    /// How many times it was logged inside the window.
    pub count: i64,
}

/// One row of the change log, as the admin view shows it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub id: i64,
    /// Server local time, `YYYY-MM-DD HH:MM:SS`.
    pub at: String,
    pub actor_name: String,
    /// The account whose data changed; absent for a change that belongs to no account.
    pub owner_name: Option<String>,
    /// Machine-readable kind, e.g. `expense.add` (see `audit.rs`).
    pub action: String,
    /// One Vietnamese line saying what changed.
    pub summary: String,
    /// `api`, `cli` or `mcp`.
    pub via: String,
}

/// Total of one side in one period: a day (`YYYY-MM-DD`) or a month (`YYYY-MM`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PeriodTotal {
    pub period: String,
    pub total: i64,
}

/// Total of one category over a date range.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotal {
    pub category_id: i64,
    pub category_name: String,
    pub category_icon: String,
    pub total: i64,
}

/// Longest range, in days counting both ends, a per-day query covers: a leap year.
pub const MAX_RANGE_DAYS: i64 = 366;

/// A personal access token as its owner sees it. The secret itself is shown once,
/// at creation, and never stored: the database keeps only its SHA-256.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AccessToken {
    pub id: i64,
    pub label: String,
    /// Server local time, `YYYY-MM-DD HH:MM:SS`.
    pub created_at: String,
    /// Last request that used it; absent until it is used.
    pub last_used_at: Option<String>,
}

/// Longest label of an access token.
pub const TOKEN_LABEL_MAX: usize = 64;

/// Default expense categories, seeded once for every new account.
pub const SEED_CATEGORIES: [(&str, &str); 8] = [
    ("Ăn uống", "🍜"),
    ("Đi lại", "🛵"),
    ("Nhà ở", "🏠"),
    ("Hóa đơn", "🧾"),
    ("Sức khỏe", "💊"),
    ("Mua sắm", "🛍️"),
    ("Giải trí", "🎬"),
    ("Khác", "📦"),
];

/// Default income categories, seeded once for every account: at creation, or when a
/// database from before income existed is upgraded. Names are unique per account
/// across both sides, so none may repeat one of [`SEED_CATEGORIES`].
pub const SEED_INCOME_CATEGORIES: [(&str, &str); 4] = [
    ("Lương", "💰"),
    ("Thưởng", "🎁"),
    ("Làm thêm", "💼"),
    ("Thu khác", "💵"),
];

/// `YYYY-MM-DD` naming a real calendar day; anything else has no business arriving.
pub fn valid_date(s: &str) -> bool {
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
    // 2026-02-31 and 2026-04-31 have the right shape but no date.
    let year: i32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    chrono::NaiveDate::from_ymd_opt(year, month, day).is_some()
}

/// Largest amount of one expense, in VND: the entry form's own limit
/// (`MAX_AMOUNT` in src/lib/quick-entry.ts). It also keeps every sum far from
/// overflowing an i64.
pub const MAX_AMOUNT: i64 = 999_999_999_999;

/// Longest username accepted, in characters.
pub const USERNAME_MAX: usize = 64;

/// Trims and checks a username: 1..=64 characters, no whitespace or control
/// characters (it is typed on a login form and shown in lists).
pub fn normalize_username(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("Tên tài khoản không được để trống.".to_string());
    }
    if name.chars().count() > USERNAME_MAX {
        return Err(format!("Tên tài khoản dài tối đa {USERNAME_MAX} ký tự."));
    }
    if name.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Tên tài khoản không được chứa khoảng trắng.".to_string());
    }
    Ok(name.to_string())
}

/// Shortest password accepted, in characters.
pub const PASSWORD_MIN: usize = 8;

pub fn check_password_strength(password: &str) -> Result<(), String> {
    if password.chars().count() < PASSWORD_MIN {
        return Err(format!("Mật khẩu cần ít nhất {PASSWORD_MIN} ký tự."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_must_exist() {
        for bad in [
            "2026-02-29",
            "2026-02-31",
            "2026-04-31",
            "2026-00-10",
            "2026-01-00",
            "14/08/2026",
            "2026-13-01",
        ] {
            assert!(!valid_date(bad), "{bad} should be rejected");
        }
        assert!(valid_date("2028-02-29"));
        assert!(valid_date("2026-12-31"));
    }

    #[test]
    fn usernames_are_trimmed_and_bounded() {
        assert_eq!(normalize_username("  bao ").unwrap(), "bao");
        assert!(normalize_username("   ").is_err());
        assert!(normalize_username("a b").is_err());
        assert!(normalize_username(&"x".repeat(USERNAME_MAX + 1)).is_err());
        assert!(normalize_username(&"x".repeat(USERNAME_MAX)).is_ok());
    }

    #[test]
    fn json_uses_the_frontend_field_names() {
        let e = Expense {
            id: 1,
            amount: 50_000,
            category_id: 2,
            category_name: "Ăn uống".into(),
            category_icon: "🍜".into(),
            spent_on: "2026-08-14".into(),
            note: String::new(),
            kind: Kind::Income,
        };
        let json = serde_json::to_string(&e).unwrap();
        for key in ["categoryId", "categoryName", "categoryIcon", "spentOn"] {
            assert!(json.contains(key), "missing {key} in {json}");
        }
        assert!(json.contains(r#""kind":"income""#), "{json}");
    }
}
