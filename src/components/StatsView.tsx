import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import * as api from "@/lib/api";
import type { Kind, PeriodTotal } from "@/lib/api";
import { formatVnd, shortDate } from "@/lib/format";
import {
  RANGE_KINDS,
  RANGE_LABEL,
  fillDays,
  fillMonths,
  periodLabel,
  rangeDescription,
  rangeFor,
  summarize,
  type RangeKind,
} from "@/lib/stats";
import { cn } from "@/lib/utils";
import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import SideSwitch from "./SideSwitch";
import SpendingChart from "./SpendingChart";

/** The last range picked survives a reload, per browser or desktop install. */
const RANGE_KEY = "qlct.stats.range";

const NONE: PeriodTotal[] = [];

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
  /** The side of the book on show. */
  side: Kind;
  onSideChange: (side: Kind) => void;
  /** Rendered under the chart card (the month comparison). */
  children?: React.ReactNode;
};

/** The Stats tab: spending or income over a chosen range as a bar chart, plus its summary. */
export default function StatsView({ year, month, today, side, onSideChange, children }: Props) {
  const [kind, setKind] = useState<RangeKind>(savedRange);
  const [totals, setTotals] = useState<PeriodTotal[]>([]);
  const [loaded, setLoaded] = useState("");
  const [error, setError] = useState("");
  const range = useMemo(() => rangeFor(kind, year, month, today), [kind, year, month, today]);
  const key = `${side}:${range.by}:${range.from}:${range.to}`;

  /** The side and range on screen now; an answer for any other arrived too late. */
  const latest = useRef(key);
  latest.current = key;

  const load = useCallback(async () => {
    try {
      const rows =
        range.by === "day"
          ? await api.dayTotals(side, range.from, range.to)
          : await api.monthTotals(side, range.from, range.to);
      if (latest.current !== key) return;
      setTotals(rows);
      setLoaded(key);
      setError("");
    } catch (e) {
      if (latest.current === key) setError(api.errorText(e));
    }
  }, [side, range, key]);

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

  // Until the new side answers, the other side's figures must not stand under its labels.
  const answered = loaded.startsWith(`${side}:`);
  const known = answered ? totals : NONE;
  const amount = (v: number) => (answered ? formatVnd(v) : "…");

  // The axis runs to the end of the month on screen; the numbers stop at today.
  const bars = useMemo(
    () =>
      range.by === "day" ? fillDays(range.from, range.end, known) : fillMonths(range.from, range.end, known),
    [range, known],
  );
  const counted = useMemo(
    () => bars.filter((b) => b.period <= range.to.slice(0, b.period.length)),
    [bars, range],
  );
  const { total, average, peak } = summarize(counted);
  const verb = side === "income" ? "thu" : "chi";
  const description = rangeDescription(side, kind);
  const unit = range.by === "day" ? "ngày" : "tháng";

  return (
    <div className="grid grid-cols-[minmax(0,1fr)] content-start gap-4">
      <Card className="gap-4">
        <CardHeader className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <CardTitle>{description}</CardTitle>
            <CardDescription className="money">
              {shortDate(range.from)} – {shortDate(range.to)}
            </CardDescription>
          </div>
          <div className="flex w-full flex-wrap items-center gap-2 sm:w-auto">
            <SideSwitch value={side} onChange={onSideChange} label="Thống kê khoản" />
            <RangePicker value={kind} onChange={pick} />
          </div>
        </CardHeader>

        {error ? (
          <p className="text-sm text-danger" role="alert">
            {error}
          </p>
        ) : (
          <>
            <div className="grid grid-cols-[repeat(auto-fit,minmax(9.5rem,1fr))] gap-3">
              <Stat label={`Tổng ${verb}`} value={amount(total)} />
              <Stat label={`Trung bình mỗi ${unit}`} value={amount(average)} />
              <Stat
                label={`${unit === "ngày" ? "Ngày" : "Tháng"} ${verb} nhiều nhất`}
                value={peak ? formatVnd(peak.total) : answered ? "—" : "…"}
                detail={peak ? periodLabel(peak.period) : undefined}
              />
            </div>
            <SpendingChart
              bars={bars}
              by={range.by}
              side={side}
              busy={loaded !== key}
              label={`${description}, ${shortDate(range.from)} đến ${shortDate(range.to)}. Tổng ${formatVnd(total)}. Dùng phím mũi tên để xem từng ${unit}.`}
            />
          </>
        )}
      </Card>
      {children}
    </div>
  );
}
