/**
 * The monthly "get your bank statement and reconcile it" reminder. Pure, so
 * `pnpm test` runs it on Node; the desktop app's scheduler mirrors the same rule
 * in Rust (`src-tauri/src/reminder.rs`).
 *
 * Settings (per account, on the server):
 * - `statement_reminder_enabled`: "0" turns it off; anything else (or absent) is on.
 * - `statement_reminder_day`: day of the month it starts asking, 1-28 (default 1).
 * - `statement_reconciled`: the last month (`YYYY-MM`) marked as reconciled.
 */

export const KEY_ENABLED = "statement_reminder_enabled";
export const KEY_DAY = "statement_reminder_day";
export const KEY_RECONCILED = "statement_reconciled";

/** The day of the month the reminder starts, clamped so every month has it. */
export function reminderDay(settings: Record<string, string>): number {
  const day = Number.parseInt(settings[KEY_DAY] ?? "", 10);
  if (!Number.isFinite(day)) return 1;
  return Math.min(28, Math.max(1, day));
}

/** `YYYY-MM` of the month before the one `today` falls in. */
function previousMonth(today: string): string {
  let y = Number(today.slice(0, 4));
  let m = Number(today.slice(5, 7)) - 1;
  if (m === 0) {
    y -= 1;
    m = 12;
  }
  return `${y}-${String(m).padStart(2, "0")}`;
}

/**
 * The month (`YYYY-MM`) whose statement is due for reconciling, or null. From the
 * reminder day on, last month is due until it is marked reconciled.
 */
export function statementDue(settings: Record<string, string>, today: string): string | null {
  if (settings[KEY_ENABLED] === "0") return null;
  if (Number(today.slice(8, 10)) < reminderDay(settings)) return null;
  const due = previousMonth(today);
  const done = settings[KEY_RECONCILED] ?? "";
  return done >= due ? null : due;
}
