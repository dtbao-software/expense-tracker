/**
 * Pure helpers behind the Stats tab: which dates a range covers, the empty days
 * and months the chart still needs, the axis scale and labels. Kept free of the
 * DOM so `pnpm test` runs them on Node.
 */
import { addMonths, daysInMonth, keyFor, shiftDay } from "./format.ts";

/** The chart's ranges: days over 1, 3, 6 or 12 months, or months over a year. */
export type RangeKind = "1m" | "3m" | "6m" | "12m" | "year";

export const RANGE_KINDS: RangeKind[] = ["1m", "3m", "6m", "12m", "year"];

/** Short labels for the range picker. */
export const RANGE_LABEL: Record<RangeKind, string> = {
  "1m": "1 tháng",
  "3m": "3 tháng",
  "6m": "6 tháng",
  "12m": "1 năm",
  year: "Theo tháng",
};

const RANGE_SPAN: Record<RangeKind, string> = {
  "1m": "theo ngày trong tháng",
  "3m": "theo ngày trong 3 tháng",
  "6m": "theo ngày trong 6 tháng",
  "12m": "theo ngày trong 1 năm",
  year: "theo tháng trong 12 tháng",
};

/** The side of the book a figure is on; the same values as `Kind` in api.ts. */
export type Side = "expense" | "income";

/** What a range shows, for the screen reader and the caption: `Chi theo ngày trong tháng`. */
export function rangeDescription(side: Side, range: RangeKind): string {
  return `${side === "income" ? "Thu" : "Chi"} ${RANGE_SPAN[range]}`;
}

/**
 * `from`..`to`: the days whose records count (totals, averages). `end`: where
 * the chart's axis stops, the last day of the month on screen, so the current
 * month draws at full width with its coming days still empty.
 */
export type Range = { from: string; to: string; end: string; by: "day" | "month" };

export type Bar = { period: string; total: number };

const MONTHS_OF: Record<RangeKind, number> = { "1m": 1, "3m": 3, "6m": 6, "12m": 12, year: 12 };

/**
 * The dates a range covers. It ends with the month on screen (`year`-`month`):
 * at today when that month holds today, else at its last day. It starts on the
 * first day of the earliest whole month it spans.
 */
export function rangeFor(kind: RangeKind, year: number, month: number, today: string): Range {
  const first = addMonths(year, month, -(MONTHS_OF[kind] - 1));
  const lastDay = keyFor(year, month, daysInMonth(year, month));
  const holdsToday = today.startsWith(keyFor(year, month, 1).slice(0, 8));
  return {
    from: keyFor(first.year, first.month, 1),
    to: holdsToday ? today : lastDay,
    end: lastDay,
    by: kind === "year" ? "month" : "day",
  };
}

/** Every day from `from` to `to`, with 0 where `totals` has no entry. */
export function fillDays(from: string, to: string, totals: Bar[]): Bar[] {
  const known = new Map(totals.map((t) => [t.period, t.total]));
  const out: Bar[] = [];
  for (let day = from; day <= to; day = shiftDay(day, 1)) {
    out.push({ period: day, total: known.get(day) ?? 0 });
  }
  return out;
}

/** Every month (`YYYY-MM`) the dates `from`..`to` touch, with 0 where `totals` has none. */
export function fillMonths(from: string, to: string, totals: Bar[]): Bar[] {
  const known = new Map(totals.map((t) => [t.period, t.total]));
  const out: Bar[] = [];
  let y = Number(from.slice(0, 4));
  let m = Number(from.slice(5, 7));
  const last = to.slice(0, 7);
  for (;;) {
    const period = keyFor(y, m, 1).slice(0, 7);
    if (period > last) break;
    out.push({ period, total: known.get(period) ?? 0 });
    ({ year: y, month: m } = addMonths(y, m, 1));
  }
  return out;
}

/** The smallest 1, 2, 2.5 or 5 × 10ⁿ at or above `value`: the y axis top. */
export function niceMax(value: number): number {
  if (value <= 0) return 0;
  const power = 10 ** Math.floor(Math.log10(value));
  for (const step of [1, 2, 2.5, 5, 10]) {
    if (step * power >= value) return step * power;
  }
  return 10 * power;
}

export type Summary = { total: number; average: number; peak: Bar | null };

/** Total, average per bar (empty bars included) and the largest bar, if any is above 0. */
export function summarize(bars: Bar[]): Summary {
  const total = bars.reduce((sum, b) => sum + b.total, 0);
  const peak = bars.reduce<Bar | null>((best, b) => (b.total > (best?.total ?? 0) ? b : best), null);
  return { total, average: bars.length ? Math.round(total / bars.length) : 0, peak };
}

export type AxisLabel = { index: number; text: string };

/** `T3`, or `T3/26` when the year needs saying (the first label of an earlier year). */
function monthName(period: string, withYear: boolean): string {
  const text = `T${Number(period.slice(5, 7))}`;
  return withYear ? `${text}/${period.slice(2, 4)}` : text;
}

/**
 * The x axis labels. A month of days: a mark each week (`8/11`). Longer: one per
 * month (`T11`), every other month past six, so a phone stays legible. Month bars
 * get the same thinning; the first label carries the year when the range spans two.
 */
export function axisLabels(bars: Bar[], by: "day" | "month"): AxisLabel[] {
  if (bars.length === 0) return [];
  if (by === "day" && bars.length <= 31) {
    return bars
      .map((b, index) => ({ index, b }))
      .filter(({ index }) => index % 7 === 0)
      .map(({ index, b }) => ({ index, text: `${Number(b.period.slice(8, 10))}/${Number(b.period.slice(5, 7))}` }));
  }
  const starts = bars
    .map((b, index) => ({ index, period: b.period }))
    .filter(({ period }) => by === "month" || period.endsWith("-01"));
  const step = starts.length > 6 ? 2 : 1;
  const spansYears = bars[0].period.slice(0, 4) !== bars[bars.length - 1].period.slice(0, 4);
  const lastYear = bars[bars.length - 1].period.slice(0, 4);
  return starts
    .filter((_, i) => i % step === 0)
    .map(({ index, period }, i) => ({
      index,
      text: monthName(period, by === "month" && spansYears && i === 0 && period.slice(0, 4) !== lastYear),
    }));
}

/** How a bar's period reads in the tooltip: `Thứ Năm, 10/12/2026` or `Tháng 12/2026`. */
export function periodLabel(period: string): string {
  if (period.length === 7) return `Tháng ${Number(period.slice(5, 7))}/${period.slice(0, 4)}`;
  const [y, m, d] = period.split("-").map(Number);
  const names = ["Chủ Nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"];
  return `${names[new Date(y, m - 1, d).getDay()]}, ${period.slice(8, 10)}/${period.slice(5, 7)}/${y}`;
}

// --- month comparison ---------------------------------------------------------

export type DayRange = { from: string; to: string };

export type ComparisonRanges = {
  /** The month on screen, up to today while it is in progress. */
  current: DayRange;
  /** The month before, whole. */
  previous: DayRange;
  /** The month before up to the same day of the month (its last day if shorter); null for a finished month. */
  previousSame: DayRange | null;
  inProgress: boolean;
};

/** The day ranges the month comparison asks the server for. */
export function comparisonRanges(year: number, month: number, today: string): ComparisonRanges {
  const prev = addMonths(year, month, -1);
  const prevDays = daysInMonth(prev.year, prev.month);
  const inProgress = today.startsWith(keyFor(year, month, 1).slice(0, 8));
  const current = {
    from: keyFor(year, month, 1),
    to: inProgress ? today : keyFor(year, month, daysInMonth(year, month)),
  };
  const previous = { from: keyFor(prev.year, prev.month, 1), to: keyFor(prev.year, prev.month, prevDays) };
  const sameDay = Math.min(Number(today.slice(8, 10)), prevDays);
  return {
    current,
    previous,
    previousSame: inProgress ? { from: previous.from, to: keyFor(prev.year, prev.month, sameDay) } : null,
    inProgress,
  };
}

/** `now` against `before`: the difference and its rounded percent (null when `before` is 0). */
export function change(now: number, before: number): { delta: number; percent: number | null } {
  return { delta: now - before, percent: before > 0 ? Math.round(((now - before) / before) * 100) : null };
}

/**
 * Whether a change is welcome: earning more and spending less are "good", the
 * reverse "bad"; null when nothing changed.
 */
export function changeTone(side: Side, delta: number): "good" | "bad" | null {
  if (delta === 0) return null;
  return delta > 0 === (side === "income") ? "good" : "bad";
}

export type CategoryAmount = { categoryId: number; categoryName: string; categoryIcon: string; total: number };

export type CategoryRow = {
  categoryId: number;
  name: string;
  icon: string;
  current: number;
  previous: number;
  delta: number;
  percent: number | null;
};

/** Every category used in either period, with its change; the biggest change first. */
export function categoryRows(current: CategoryAmount[], previous: CategoryAmount[]): CategoryRow[] {
  const rows = new Map<number, CategoryRow>();
  const row = (c: CategoryAmount) =>
    rows.get(c.categoryId) ??
    rows
      .set(c.categoryId, {
        categoryId: c.categoryId,
        name: c.categoryName,
        icon: c.categoryIcon,
        current: 0,
        previous: 0,
        delta: 0,
        percent: null,
      })
      .get(c.categoryId)!;
  for (const c of current) row(c).current = c.total;
  for (const c of previous) row(c).previous = c.total;
  return [...rows.values()]
    .map((r) => ({ ...r, ...change(r.current, r.previous) }))
    .sort((a, b) => Math.abs(b.delta) - Math.abs(a.delta) || b.current - a.current);
}
