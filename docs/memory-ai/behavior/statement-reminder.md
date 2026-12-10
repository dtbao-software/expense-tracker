---
title: Monthly Bank Statement Reminder
category: behavior
order: 21
purpose: When the app asks to reconcile last month's bank statement - the shared rule, the in-app strip and the desktop notification.
status: active
updated: 2026-12-10
source: src/lib/statement-reminder.ts, src/lib/statement-reminder.test.js, src/components/StatementBanner.tsx, src/components/Settings.tsx, src/App.tsx, src-tauri/src/reminder.rs, src-tauri/src/client.rs
confidence: confirmed
verified_at: 2026-12-10
keywords: statementDue, reminderDay, statement_due, statement_notification, statement_reminder_enabled, statement_reminder_day, statement_reconciled, statementReminderFired, statement_reminder_fired, StatementBanner, KEY_STATEMENT_ENABLED, KEY_STATEMENT_DAY, KEY_STATEMENT_RECONCILED
---

# Monthly Bank Statement Reminder

> From a chosen day of each month, last month's statement is "due" until the
> owner marks it reconciled; the app shows a quiet strip, and the desktop app
> raises one notification per month per PC.

Asked for by the owner on 2026-12-10 ("nhắc lấy sao kê ngân hàng rồi so sánh");
chosen: monthly, day selectable. Reconciliation itself happens in Claude over
[MCP](mcp-server.md).

## Rule (same in TS and Rust)

Settings per account ([settings-store](../data/settings-store.md)):
`statement_reminder_enabled` ("0" = off, default on), `statement_reminder_day`
(clamped 1–28, junk → 1), `statement_reconciled` (`YYYY-MM`). Due month =
the month before today, when today's day ≥ the reminder day and
`statement_reconciled < due` (string compare); else none. January → December of
the year before. `statementDue` (TS) and `statement_due` (Rust) implement it;
both are unit-tested with the same cases.

## Web and desktop strip (`StatementBanner`)

Rendered by the app shell under the header on every view; reads `/api/settings`
on mount, on each view change (`refreshKey`) and on window focus. Text: "Đến lúc
đối chiếu sao kê tháng M/YYYY" + how (statement → Claude, Settings → Kết nối
Claude). "Đã đối chiếu" stores the due month in `statement_reconciled`; "Để sau"
hides it until the next launch. It takes no focus (the amount field keeps it) —
see [fast-entry-goal](../rule/fast-entry-goal.md).

Settings → "Đối chiếu sao kê" (web and desktop): a switch and the day (number
field, saved on blur/Enter only if changed, clamped; 35 → 28).

## Desktop notification

`reminder::tick`, after reading settings: `statement_notification(settings,
today, client.json statementReminderFired)` → a due month not yet notified on
this machine → store it in `client.json`, show a system notification; no window,
no input form. 🟡 The real notification was not observed (`tauri dev` not run);
only the pure functions are tested.

## See also

- [reminder-scheduler](reminder-scheduler.md), [client-config](../data/client-config.md)
