//! Compare the expense book with a bank statement.
//!
//! Pure functions, no I/O: the caller (the `/mcp` tool) reads the statement lines
//! from the assistant and the expenses from the store. A statement line is money
//! that left the account (a debit); credits are not expenses and never come here.
//!
//! Matching is by amount, one line to one expense:
//! 1. same amount, same day;
//! 2. then same amount up to `day_window` days apart, nearest first, the ledger
//!    day before the bank day preferred (a card payment posts a day or two late);
//! 3. then, for a line still unmatched, an augmenting path: a neighbour that took
//!    its only candidate moves to another of its own, so as many lines as
//!    possible pair up (maximum matching).
//!
//! What is left is the answer: bank lines with no expense (probably forgotten in
//! the book), expenses with no bank line (cash, another card, or a mistake), and
//! each day whose two totals differ.

use crate::model::{valid_date, Expense, MAX_AMOUNT, MAX_RANGE_DAYS};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// One debit of the bank statement, normalised by the caller.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatementLine {
    /// `YYYY-MM-DD`, the day the bank booked it.
    pub date: String,
    /// Whole VND, positive.
    pub amount: i64,
    /// The bank's description, kept for the report only.
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Matched {
    pub line: StatementLine,
    pub expense: Expense,
    /// Expense day minus bank day, in days (0 = same day, -1 = logged a day earlier).
    pub day_offset: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DayDiff {
    pub date: String,
    pub bank: i64,
    pub ledger: i64,
    /// `bank - ledger`: positive means the bank shows more spending than the book.
    pub diff: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReconcileReport {
    /// The statement's first and last day.
    pub from: String,
    pub to: String,
    pub bank_total: i64,
    /// Expenses of the book from `from` to `to`.
    pub ledger_total: i64,
    pub matched: Vec<Matched>,
    /// Bank lines no expense accounts for.
    pub missing_in_ledger: Vec<StatementLine>,
    /// Expenses from `from` to `to` no bank line accounts for.
    pub missing_in_statement: Vec<Expense>,
    /// Days from `from` to `to` whose bank and book totals differ, oldest first.
    pub day_diffs: Vec<DayDiff>,
}

/// Largest `day_window` accepted.
pub const MAX_DAY_WINDOW: i64 = 7;
/// Most statement lines one call takes.
pub const MAX_LINES: usize = 5000;

/// Days since 1970-01-01 of a valid `YYYY-MM-DD` (Howard Hinnant's algorithm).
pub fn day_number(date: &str) -> Option<i64> {
    if !valid_date(date) {
        return None;
    }
    let y: i64 = date[0..4].parse().ok()?;
    let m: i64 = date[5..7].parse().ok()?;
    let d: i64 = date[8..10].parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// The inverse of [`day_number`].
pub fn date_of(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Check the lines and return the statement's first and last day.
pub fn statement_range(
    lines: &[StatementLine],
    day_window: i64,
) -> Result<(String, String), String> {
    if lines.is_empty() {
        return Err("Sao kê không có dòng nào.".to_string());
    }
    if lines.len() > MAX_LINES {
        return Err(format!("Sao kê có quá {MAX_LINES} dòng."));
    }
    if !(0..=MAX_DAY_WINDOW).contains(&day_window) {
        return Err(format!("Độ lệch ngày phải từ 0 tới {MAX_DAY_WINDOW}."));
    }
    for (i, l) in lines.iter().enumerate() {
        if !valid_date(&l.date) {
            return Err(format!(
                "Dòng {}: ngày \"{}\" không hợp lệ (định dạng YYYY-MM-DD).",
                i + 1,
                l.date
            ));
        }
        if l.amount <= 0 {
            return Err(format!(
                "Dòng {}: số tiền phải lớn hơn 0 (chỉ gửi các dòng tiền ra).",
                i + 1
            ));
        }
        if l.amount > MAX_AMOUNT {
            return Err(format!(
                "Dòng {}: số tiền vượt quá giới hạn 999.999.999.999 ₫.",
                i + 1
            ));
        }
    }
    let from = lines
        .iter()
        .map(|l| l.date.as_str())
        .min()
        .unwrap_or_default();
    let to = lines
        .iter()
        .map(|l| l.date.as_str())
        .max()
        .unwrap_or_default();
    let span = day_number(to).unwrap_or(0) - day_number(from).unwrap_or(0) + 1;
    if span > MAX_RANGE_DAYS {
        return Err(format!(
            "Sao kê dài quá {MAX_RANGE_DAYS} ngày; hãy đối chiếu từng phần."
        ));
    }
    Ok((from.to_string(), to.to_string()))
}

/// Offsets tried after the same day, nearest first; at each distance the ledger
/// day before the bank day comes first.
fn offsets(day_window: i64) -> impl Iterator<Item = i64> {
    (1..=day_window).flat_map(|k| [-k, k])
}

/// Try to give line `li` one of its candidates, moving the line that holds it to
/// another of that line's candidates if needed (Kuhn's augmenting path).
fn augment(
    li: usize,
    candidates: &[Vec<usize>],
    owner: &mut [Option<usize>],
    line_match: &mut [Option<usize>],
    seen: &mut [bool],
) -> bool {
    for &ei in &candidates[li] {
        if seen[ei] {
            continue;
        }
        seen[ei] = true;
        let free = match owner[ei] {
            None => true,
            Some(other) => augment(other, candidates, owner, line_match, seen),
        };
        if free {
            owner[ei] = Some(li);
            line_match[li] = Some(ei);
            return true;
        }
    }
    false
}

/// Compare `lines` with `expenses`. `expenses` should cover the statement's range
/// widened by `day_window` on both sides, so a payment logged just outside it can
/// still match; only those inside the range count as missing from the statement.
pub fn reconcile(
    lines: &[StatementLine],
    expenses: &[Expense],
    day_window: i64,
) -> Result<ReconcileReport, String> {
    let (from, to) = statement_range(lines, day_window)?;
    let in_range = |d: &str| d >= from.as_str() && d <= to.as_str();

    // Bank days and expense days as numbers; lines in statement order (by day,
    // then as given) so ties resolve the same way every time.
    let mut order: Vec<usize> = (0..lines.len()).collect();
    order.sort_by(|&a, &b| lines[a].date.cmp(&lines[b].date));
    let line_day: Vec<i64> = lines
        .iter()
        .map(|l| day_number(&l.date).unwrap_or(0))
        .collect();
    let expense_day: Vec<Option<i64>> = expenses.iter().map(|e| day_number(&e.spent_on)).collect();

    // Candidate expenses of each line: same amount, within the window, in order
    // of preference (same day, then -1, +1, -2, +2 ...).
    let mut by_day_amount: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (ei, e) in expenses.iter().enumerate() {
        if let Some(d) = expense_day[ei] {
            by_day_amount.entry((d, e.amount)).or_default().push(ei);
        }
    }
    let candidates: Vec<Vec<usize>> = lines
        .iter()
        .enumerate()
        .map(|(li, l)| {
            std::iter::once(0)
                .chain(offsets(day_window))
                .flat_map(|o| {
                    by_day_amount
                        .get(&(line_day[li] + o, l.amount))
                        .into_iter()
                        .flatten()
                        .copied()
                })
                .collect()
        })
        .collect();

    // Greedy by preference: every same-day pair first, then each distance in turn.
    let mut owner: Vec<Option<usize>> = vec![None; expenses.len()];
    let mut line_match: Vec<Option<usize>> = vec![None; lines.len()];
    for offset in std::iter::once(0).chain(offsets(day_window)) {
        for &li in &order {
            if line_match[li].is_some() {
                continue;
            }
            let want = line_day[li] + offset;
            if let Some(&ei) = candidates[li]
                .iter()
                .find(|&&ei| owner[ei].is_none() && expense_day[ei] == Some(want))
            {
                owner[ei] = Some(li);
                line_match[li] = Some(ei);
            }
        }
    }
    // Augmenting paths for what greedy left unmatched.
    for &li in &order {
        if line_match[li].is_none() && !candidates[li].is_empty() {
            let mut seen = vec![false; expenses.len()];
            augment(li, &candidates, &mut owner, &mut line_match, &mut seen);
        }
    }
    let line_match: Vec<Option<(usize, i64)>> = line_match
        .iter()
        .enumerate()
        .map(|(li, m)| m.map(|ei| (ei, expense_day[ei].unwrap_or(0) - line_day[li])))
        .collect();
    let taken: Vec<bool> = owner.iter().map(Option::is_some).collect();

    let mut matched = Vec::new();
    let mut missing_in_ledger = Vec::new();
    for &li in &order {
        match line_match[li] {
            Some((ei, offset)) => matched.push(Matched {
                line: lines[li].clone(),
                expense: expenses[ei].clone(),
                day_offset: offset,
            }),
            None => missing_in_ledger.push(lines[li].clone()),
        }
    }
    let mut missing_in_statement: Vec<Expense> = expenses
        .iter()
        .enumerate()
        .filter(|(ei, e)| !taken[*ei] && in_range(&e.spent_on))
        .map(|(_, e)| e.clone())
        .collect();
    missing_in_statement.sort_by(|a, b| a.spent_on.cmp(&b.spent_on).then(a.id.cmp(&b.id)));

    let mut days: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for l in lines {
        days.entry(l.date.clone()).or_default().0 += l.amount;
    }
    for e in expenses.iter().filter(|e| in_range(&e.spent_on)) {
        days.entry(e.spent_on.clone()).or_default().1 += e.amount;
    }
    let bank_total = days.values().map(|v| v.0).sum();
    let ledger_total = days.values().map(|v| v.1).sum();
    let day_diffs = days
        .into_iter()
        .filter(|(_, (bank, ledger))| bank != ledger)
        .map(|(date, (bank, ledger))| DayDiff {
            date,
            bank,
            ledger,
            diff: bank - ledger,
        })
        .collect();

    Ok(ReconcileReport {
        from,
        to,
        bank_total,
        ledger_total,
        matched,
        missing_in_ledger,
        missing_in_statement,
        day_diffs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(date: &str, amount: i64) -> StatementLine {
        StatementLine {
            date: date.to_string(),
            amount,
            description: format!("GD {amount}"),
        }
    }

    fn exp(id: i64, date: &str, amount: i64) -> Expense {
        Expense {
            id,
            amount,
            category_id: 1,
            category_name: "Ăn uống".to_string(),
            category_icon: String::new(),
            spent_on: date.to_string(),
            note: String::new(),
            kind: crate::model::Kind::Expense,
        }
    }

    fn ids(r: &ReconcileReport) -> Vec<(i64, i64)> {
        r.matched
            .iter()
            .map(|m| (m.expense.id, m.day_offset))
            .collect()
    }

    #[test]
    fn day_numbers_round_trip_across_leap_days() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(
            day_number("2024-03-01").unwrap() - day_number("2024-02-28").unwrap(),
            2
        );
        assert_eq!(
            day_number("2026-03-01").unwrap() - day_number("2026-02-28").unwrap(),
            1
        );
        for d in ["2000-02-29", "2026-12-31", "2027-01-01", "1999-12-31"] {
            assert_eq!(date_of(day_number(d).unwrap()), d);
        }
        assert_eq!(day_number("2026-02-30"), None);
    }

    #[test]
    fn same_day_same_amount_matches_and_totals_agree() {
        let lines = [line("2026-11-24", 132_000), line("2026-11-24", 44_500)];
        let book = [exp(1, "2026-11-24", 44_500), exp(2, "2026-11-24", 132_000)];
        let r = reconcile(&lines, &book, 1).unwrap();
        assert_eq!(ids(&r), [(2, 0), (1, 0)]);
        assert!(r.missing_in_ledger.is_empty());
        assert!(r.missing_in_statement.is_empty());
        assert!(r.day_diffs.is_empty());
        assert_eq!((r.bank_total, r.ledger_total), (176_500, 176_500));
        assert_eq!(
            (r.from.as_str(), r.to.as_str()),
            ("2026-11-24", "2026-11-24")
        );
    }

    #[test]
    fn a_card_payment_booked_a_day_late_still_matches() {
        // Paid on the 24th (logged), booked by the bank on the 25th.
        let lines = [line("2026-11-25", 33_000)];
        let book = [exp(7, "2026-11-24", 33_000)];
        let r = reconcile(&lines, &book, 1).unwrap();
        assert_eq!(ids(&r), [(7, -1)]);
        // The expense lies before the statement's first day: not "missing", but
        // the 25th still shows a bank total the book does not have that day.
        assert!(r.missing_in_statement.is_empty());
        assert_eq!(
            r.day_diffs,
            [DayDiff {
                date: "2026-11-25".into(),
                bank: 33_000,
                ledger: 0,
                diff: 33_000
            }]
        );
        // With no window, it does not match.
        let r = reconcile(&lines, &book, 0).unwrap();
        assert!(r.matched.is_empty());
        assert_eq!(r.missing_in_ledger, lines);
    }

    #[test]
    fn the_same_amount_twice_is_two_matches_not_one() {
        let lines = [line("2026-11-25", 40_000), line("2026-11-25", 40_000)];
        let book = [exp(1, "2026-11-25", 40_000)];
        let r = reconcile(&lines, &book, 1).unwrap();
        assert_eq!(r.matched.len(), 1);
        assert_eq!(r.missing_in_ledger.len(), 1);
        assert_eq!(
            r.day_diffs,
            [DayDiff {
                date: "2026-11-25".into(),
                bank: 80_000,
                ledger: 40_000,
                diff: 40_000
            }]
        );
    }

    #[test]
    fn same_day_wins_over_a_neighbouring_day() {
        let lines = [line("2026-11-25", 23_000), line("2026-11-26", 23_000)];
        let book = [exp(1, "2026-11-25", 23_000), exp(2, "2026-11-26", 23_000)];
        let r = reconcile(&lines, &book, 1).unwrap();
        assert_eq!(ids(&r), [(1, 0), (2, 0)]);
    }

    #[test]
    fn cash_spending_shows_as_missing_from_the_statement() {
        let lines = [line("2026-11-26", 60_000)];
        let book = [
            exp(1, "2026-11-26", 60_000),
            exp(2, "2026-11-26", 15_000), // cash
            exp(3, "2026-12-05", 99_000), // after the statement: ignored
        ];
        let r = reconcile(&lines, &book, 1).unwrap();
        assert_eq!(
            r.missing_in_statement
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            [2]
        );
        assert_eq!(r.ledger_total, 75_000);
        assert_eq!(r.day_diffs[0].diff, -15_000);
    }

    #[test]
    fn a_line_taken_by_a_neighbour_is_rematched_so_both_pair_up() {
        // Greedy -1 first would give line 12 the expense of day 11 and leave
        // line 10 and expense 13 unmatched.
        let lines = [line("2026-11-10", 40_000), line("2026-11-12", 40_000)];
        let book = [exp(1, "2026-11-11", 40_000), exp(2, "2026-11-13", 40_000)];
        let r = reconcile(&lines, &book, 1).unwrap();
        assert_eq!(ids(&r), [(1, 1), (2, 1)]);
        assert!(r.missing_in_ledger.is_empty());
        assert!(r.missing_in_statement.is_empty());
    }

    #[test]
    fn bad_input_is_refused_in_vietnamese() {
        assert!(reconcile(&[], &[], 1)
            .unwrap_err()
            .contains("không có dòng"));
        assert!(reconcile(&[line("26/11/2026", 1)], &[], 1)
            .unwrap_err()
            .contains("Dòng 1"));
        assert!(reconcile(&[line("2026-11-26", 0)], &[], 1)
            .unwrap_err()
            .contains("lớn hơn 0"));
        assert!(reconcile(&[line("2026-11-26", 1)], &[], 8)
            .unwrap_err()
            .contains("Độ lệch"));
        // Amounts beyond the app's cap would overflow the totals.
        assert!(reconcile(&[line("2026-11-26", i64::MAX)], &[], 1)
            .unwrap_err()
            .contains("vượt quá"));
        // A statement longer than a leap year is refused (it would load the whole book).
        assert!(
            reconcile(&[line("2025-01-01", 1), line("2026-01-02", 1)], &[], 1)
                .unwrap_err()
                .contains("366")
        );
    }
}
