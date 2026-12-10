import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import * as api from "@/lib/api";
import type { PeriodTotal } from "@/lib/api";
import { formatVnd, shortDate } from "@/lib/format";
import {
  RANGE_DESCRIPTION,
  RANGE_KINDS,
  RANGE_LABEL,
  fillDays,
  fillMonths,
  periodLabel,
  rangeFor,
  summarize,
  type RangeKind,
} from "@/lib/stats";
import { cn } from "@/lib/utils";
import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import SpendingChart from "./SpendingChart";

/** The last range picked survives a reload, per browser or desktop install. */
const RANGE_KEY = "qlct.stats.range";

function savedRange(): RangeKind {
  const v = localStorage.getItem(RANGE_KEY) as RangeKind | null;
  return v && RANGE_KINDS.includes(v) ? v : "1m";
}

/** A segmented radio group: one range at a time, arrow keys move between them. */
function RangePicker({ value, onChange }: { value: RangeKind; onChange: (k: RangeKind) => void }) {
  function onKeyDown(e: React.KeyboardEvent) {
    const i = RANGE_KINDS.indexOf(value);
    const next =
      e.key === "ArrowRight" || e.key === "ArrowDown"
        ? RANGE_KINDS[(i + 1) % RANGE_KINDS.length]
        : e.key === "ArrowLeft" || e.key === "ArrowUp"
          ? RANGE_KINDS[(i - 1 + RANGE_KINDS.length) % RANGE_KINDS.length]
          : null;
    if (!next) return;
    e.preventDefault();
    onChange(next);
    (e.currentTarget.querySelector(`[data-kind="${next}"]`) as HTMLElement | null)?.focus();
  }

  return (
    <div
      role="radiogroup"
      aria-label="Khoảng thời gian"
      onKeyDown={onKeyDown}
      className="flex h-8 w-full rounded-[10px] bg-fill p-0.5 sm:w-auto pointer-coarse:h-11"
    >
      {RANGE_KINDS.map((k) => (
        <button
          key={k}
          type="button"
          role="radio"
          data-kind={k}
          aria-checked={k === value}
          tabIndex={k === value ? 0 : -1}
          onClick={() => onChange(k)}
          className={cn(
            "press flex-auto rounded-lg px-2 text-xs font-medium whitespace-nowrap text-ink sm:text-[13px]",
            k === value && "bg-surface-raised font-semibold shadow-raised",
          )}
        >
          {RANGE_LABEL[k]}
        </button>
      ))}
    </div>
  );
}

function Stat({ label, value, detail }: { label: string; value: string; detail?: string }) {
  return (
    <div className="min-w-0">
      <p className="text-xs font-medium text-ink-muted">{label}</p>
      <p className="money mt-0.5 font-display text-lg font-semibold">{value}</p>
      {detail && <p className="truncate text-xs text-ink-muted">{detail}</p>}
    </div>
  );
}

type Props = {
  /** The month on screen: every range ends with it. */
  year: number;
  month: number;
  today: string;
  /** Rendered under the chart card (the month comparison). */
  children?: React.ReactNode;
};

/** The Stats tab: spending over a chosen range as a bar chart, plus its summary. */
export default function StatsView({ year, month, today, children }: Props) {
  const [kind, setKind] = useState<RangeKind>(savedRange);
  const [totals, setTotals] = useState<PeriodTotal[]>([]);
  const [loaded, setLoaded] = useState("");
  const [error, setError] = useState("");
  const range = useMemo(() => rangeFor(kind, year, month, today), [kind, year, month, today]);
  const key = `${range.by}:${range.from}:${range.to}`;

  /** The range on screen now; an answer for any other range arrived too late. */
  const latest = useRef(key);
  latest.current = key;

  const load = useCallback(async () => {
    try {
      const rows =
        range.by === "day"
          ? await api.dayTotals(range.from, range.to)
          : await api.monthTotals(range.from, range.to);
      if (latest.current !== key) return;
      setTotals(rows);
      setLoaded(key);
      setError("");
    } catch (e) {
      if (latest.current === key) setError(api.errorText(e));
    }
  }, [range, key]);

  useEffect(() => {
    void load();
  }, [load]);

  // Coming back to the window picks up what was logged elsewhere.
  useEffect(() => {
    const refresh = () => document.visibilityState === "visible" && void load();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [load]);

  function pick(k: RangeKind) {
    setKind(k);
    localStorage.setItem(RANGE_KEY, k);
  }

  // The axis runs to the end of the month on screen; the numbers stop at today.
  const bars = useMemo(
    () =>
      range.by === "day" ? fillDays(range.from, range.end, totals) : fillMonths(range.from, range.end, totals),
    [range, totals],
  );
  const counted = useMemo(
    () => bars.filter((b) => b.period <= range.to.slice(0, b.period.length)),
    [bars, range],
  );
  const { total, average, peak } = summarize(counted);
  const unit = range.by === "day" ? "ngày" : "tháng";

  return (
    <div className="grid grid-cols-[minmax(0,1fr)] content-start gap-4">
      <Card className="gap-4">
        <CardHeader className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <CardTitle>{RANGE_DESCRIPTION[kind]}</CardTitle>
            <CardDescription className="money">
              {shortDate(range.from)} – {shortDate(range.to)}
            </CardDescription>
          </div>
          <RangePicker value={kind} onChange={pick} />
        </CardHeader>

        {error ? (
          <p className="text-sm text-danger" role="alert">
            {error}
          </p>
        ) : (
          <>
            <div className="grid grid-cols-[repeat(auto-fit,minmax(9.5rem,1fr))] gap-3">
              <Stat label="Tổng chi" value={formatVnd(total)} />
              <Stat label={`Trung bình mỗi ${unit}`} value={formatVnd(average)} />
              <Stat
                label={`${unit === "ngày" ? "Ngày" : "Tháng"} chi nhiều nhất`}
                value={peak ? formatVnd(peak.total) : "—"}
                detail={peak ? periodLabel(peak.period) : undefined}
              />
            </div>
            <SpendingChart
              bars={bars}
              by={range.by}
              busy={loaded !== key}
              label={`${RANGE_DESCRIPTION[kind]}, ${shortDate(range.from)} đến ${shortDate(range.to)}. Tổng ${formatVnd(total)}. Dùng phím mũi tên để xem từng ${unit}.`}
            />
          </>
        )}
      </Card>
      {children}
    </div>
  );
}
