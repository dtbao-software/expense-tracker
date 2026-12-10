const GROUPED = new Intl.NumberFormat("vi-VN");

/** `50000` -> `"50.000 ₫"` */
export function formatVnd(amount: number): string {
  return `${GROUPED.format(amount)} ₫`;
}

/** Calendar cells are narrow: `50000` -> `"50k"`, `1250000` -> `"1,25tr"`. */
export function compactVnd(amount: number): string {
  if (amount >= 1_000_000) {
    const millions = amount / 1_000_000;
    // Only decimals lose their trailing zeros: 10tr must not become 1tr.
    const text = millions >= 10 ? millions.toFixed(0) : millions.toFixed(2).replace(/\.?0+$/, "");
    return `${text.replace(".", ",")}tr`;
  }
  if (amount >= 1_000) {
    const thousands = amount / 1_000;
    const text = thousands >= 100 ? thousands.toFixed(0) : thousands.toFixed(1);
    return `${text.replace(".", ",").replace(/,0$/, "")}k`;
  }
  return String(amount);
}

/** Keeps only digits, then regroups them so the field reads `1.250.000`. */
export function groupDigits(raw: string): string {
  const digits = raw.replace(/\D/g, "").replace(/^0+(?=\d)/, "");
  return digits === "" ? "" : GROUPED.format(Number(digits));
}

export function parseDigits(raw: string): number {
  const digits = raw.replace(/\D/g, "");
  return digits === "" ? 0 : Number(digits);
}

/**
 * `YYYY-MM-DD` in *local* time.
 *
 * `toISOString()` would be UTC and put a late-evening expense on the wrong day
 * for every timezone east of London.
 */
export function dateKey(date: Date): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

export function keyFor(year: number, month: number, day: number): string {
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

export const todayKey = (): string => dateKey(new Date());

export function monthLabel(year: number, month: number): string {
  return `Tháng ${month} năm ${year}`;
}

/** Monday-first, the way a Vietnamese calendar reads. */
export const WEEKDAYS = ["Th 2", "Th 3", "Th 4", "Th 5", "Th 6", "Th 7", "CN"];

export function daysInMonth(year: number, month: number): number {
  return new Date(year, month, 0).getDate();
}

/** How many blank cells go before day 1, with Monday as column 0. */
export function leadingBlanks(year: number, month: number): number {
  return (new Date(year, month - 1, 1).getDay() + 6) % 7;
}

export function addMonths(year: number, month: number, delta: number) {
  const d = new Date(year, month - 1 + delta, 1);
  return { year: d.getFullYear(), month: d.getMonth() + 1 };
}

/** The day `days` after `key` (negative: before), across month and year ends. */
export function shiftDay(key: string, days: number): string {
  const [y, m, d] = key.split("-").map(Number);
  return dateKey(new Date(y, m - 1, d + days));
}

/** `"2026-08-14"` -> `"Thứ Năm, 14/08/2026"` */
export function longDate(key: string): string {
  const [y, m, d] = key.split("-").map(Number);
  const names = ["Chủ Nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"];
  const date = new Date(y, m - 1, d);
  return `${names[date.getDay()]}, ${String(d).padStart(2, "0")}/${String(m).padStart(2, "0")}/${y}`;
}

/** `"2026-08-14"` -> `"14/08/2026"` */
export function shortDate(key: string): string {
  const [y, m, d] = key.split("-");
  return `${d}/${m}/${y}`;
}

/**
 * How the entry form names the day an expense goes to: `"Hôm nay"` / `"Hôm qua"`
 * for the two days people log most, `dd/mm/yyyy` for any other. `today` is passed
 * in (normally `todayKey()`) so the helper stays pure.
 */
export function dayLabel(key: string, today: string): string {
  if (key === today) return "Hôm nay";
  const [y, m, d] = today.split("-").map(Number);
  if (key === dateKey(new Date(y, m - 1, d - 1))) return "Hôm qua";
  return shortDate(key);
}

/** Stable per-category accent, so a category keeps its colour across the app. */
const CATEGORY_HUES = [214, 152, 25, 340, 265, 190, 45, 0];

export function categoryHue(id: number): number {
  return CATEGORY_HUES[Math.abs(id - 1) % CATEGORY_HUES.length];
}

/** A change-log time, `"2026-11-24 20:31:05"` -> `"24/11/2026 20:31"`. */
export function auditTime(at: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2}) (\d{2}):(\d{2})/.exec(at);
  return m ? `${m[3]}/${m[2]}/${m[1]} ${m[4]}:${m[5]}` : at;
}

/**
 * Who made a logged change: the actor alone when they changed their own data,
 * `actor → owner` when it was someone else's (an administrator, the CLI).
 */
export function auditWho(e: { actorName: string; ownerName: string | null; via: string }): string {
  return e.ownerName && e.ownerName !== e.actorName ? `${e.actorName} → ${e.ownerName}` : e.actorName;
}
