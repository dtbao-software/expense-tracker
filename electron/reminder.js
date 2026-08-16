/**
 * The reminder decision, kept free of I/O and of Electron so it can be tested directly.
 *
 * The scheduler that calls this lives in `main.js`.
 */

export const KEY_TIME = "reminder_time";
export const KEY_ENABLED = "reminder_enabled";
export const KEY_LAST_FIRED = "reminder_last_fired";

export const DEFAULT_TIME = "20:00";

/** How often the loop re-checks. A minute-granular reminder only needs 30 s. */
export const POLL_MS = 30_000;

/**
 * Command-line flag the autostart registry entry carries, so a login launch can
 * start hidden in the tray instead of popping a window in the user's face.
 */
export const AUTOSTART_FLAG = "--autostart";

/**
 * `HH:MM` as minutes since midnight, or `null` when the string is not a valid time.
 *
 * @param {string} s
 * @returns {number | null}
 */
export function parseHhmm(s) {
  const m = /^(\d{1,2}):(\d{2})$/.exec(s.trim());
  if (!m) return null;
  const hours = Number(m[1]);
  const minutes = Number(m[2]);
  if (hours > 23 || minutes > 59) return null;
  return hours * 60 + minutes;
}

/**
 * Local `YYYY-MM-DD`. `toISOString()` would shift to UTC and hand back yesterday
 * for anything before 07:00 in Vietnam.
 *
 * @param {Date} d
 */
export function dateKey(d) {
  const pad = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/**
 * Fires when the clock has reached `reminderHhmm`, nothing was logged today, and
 * today's reminder has not fired yet. A malformed time never fires.
 *
 * @param {Date} now
 * @param {string} reminderHhmm
 * @param {boolean} hasEntryToday
 * @param {string} lastFiredDate
 */
export function shouldRemind(now, reminderHhmm, hasEntryToday, lastFiredDate) {
  const at = parseHhmm(reminderHhmm);
  if (at === null) return false;
  if (hasEntryToday) return false;
  if (lastFiredDate === dateKey(now)) return false;
  return now.getHours() * 60 + now.getMinutes() >= at;
}
