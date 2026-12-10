/**
 * Pure helpers for moving around the app: which view a URL hash names, and where
 * keyboard focus goes next. Kept free of the DOM so `pnpm test` runs them on Node.
 */

export type View = "calendar" | "stats" | "settings";

/**
 * The URL hash of each view. Stats and Settings get one so that, in a browser,
 * opening them adds a history entry and Back returns to the calendar instead of
 * leaving the app.
 */
const HASHES: Record<View, string> = {
  calendar: "",
  stats: "#thong-ke",
  settings: "#cai-dat",
};

export function hashForView(view: View): string {
  return HASHES[view];
}

/** The view a URL hash names; an empty or unknown hash is the calendar. */
export function viewFromHash(hash: string): View {
  const found = (Object.keys(HASHES) as View[]).find((v) => HASHES[v] !== "" && HASHES[v] === hash);
  return found ?? "calendar";
}

/** The first field, in form order, that still needs a value; null when all are filled. */
export function firstMissing<K>(fields: [key: K, filled: boolean][]): K | null {
  for (const [key, filled] of fields) if (!filled) return key;
  return null;
}

/**
 * Index of the element one Tab (or Shift+Tab) away from `current` in a list of
 * `count` tabbable elements; null when the move leaves the list, which is then
 * left to the browser.
 */
export function neighbourIndex(count: number, current: number, backwards: boolean): number | null {
  if (current < 0 || current >= count) return null;
  const next = backwards ? current - 1 : current + 1;
  return next >= 0 && next < count ? next : null;
}

/**
 * The day to select once the calendar moves to `year`-`month`: today when that
 * month holds it, else the month's first day. The day card and the entry form
 * follow the selection, so it must always lie in the month on screen; keeping the
 * old day there showed a date of another month with none of its expenses.
 */
export function selectionForMonth(year: number, month: number, today: string): string {
  const prefix = `${year}-${String(month).padStart(2, "0")}-`;
  return today.startsWith(prefix) ? today : `${prefix}01`;
}
