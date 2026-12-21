import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { TrendingDown, TrendingUp } from "lucide-react";
import * as api from "@/lib/api";
import type { CategoryTotal, Kind } from "@/lib/api";
import { categoryHue, formatVnd } from "@/lib/format";
import { categoryRows, change, changeTone, comparisonRanges, type ComparisonRanges, type DayRange } from "@/lib/stats";
import { Badge } from "@/components/ui/badge";
import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

/** Sum of a period's per-category totals: the period's total. */
const sum = (rows: CategoryTotal[]) => rows.reduce((s, r) => s + r.total, 0);

/** `1/12–10/12` */
function span(r: DayRange) {
  const d = (k: string) => `${Number(k.slice(8, 10))}/${Number(k.slice(5, 7))}`;
  return `${d(r.from)}–${d(r.to)}`;
}

/**
 * A change in words and colour together, never colour alone: "Tăng 50.000 ₫
 * (+12%)" in red when spending rose, "Giảm …" in green when it fell. For income
 * the colours swap: earning more is the good news.
 */
function Change({ side, now, before }: { side: Kind; now: number; before: number }) {
  const { delta, percent } = change(now, before);
  if (before === 0 && now === 0) return <Badge>{side === "income" ? "Chưa thu" : "Chưa chi"}</Badge>;
  const tone = changeTone(side, delta) ?? "neutral";
  if (before === 0) return <Badge variant={tone}>Mới</Badge>;
  if (delta === 0) return <Badge>Bằng nhau</Badge>;
  const up = delta > 0;
  return (
    <Badge variant={tone} className="money">
      {up ? <TrendingUp /> : <TrendingDown />}
      {up ? "Tăng" : "Giảm"} {formatVnd(Math.abs(delta))}
      {percent !== null && ` (${up ? "+" : "−"}${Math.abs(percent)}%)`}
    </Badge>
  );
}

function Line({
  side,
  label,
  now,
  before,
  beforeLabel,
}: {
  side: Kind;
  label: string;
  now: number;
  before: number;
  beforeLabel: string;
}) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-x-4 gap-y-1.5">
      <div className="min-w-0">
        <p className="text-xs font-medium text-ink-muted">{label}</p>
        <p className="money mt-0.5 font-display text-lg font-semibold">{formatVnd(now)}</p>
        <p className="money text-xs text-ink-muted">
          {beforeLabel}: {formatVnd(before)}
        </p>
      </div>
      <Change side={side} now={now} before={before} />
    </div>
  );
}

type Question = { side: Kind; ranges: ComparisonRanges };

type Totals = {
  /** The question these figures answer; figures for any other are never shown. */
  for: Question;
  current: CategoryTotal[];
  previous: CategoryTotal[];
  previousSame: CategoryTotal[] | null;
};

/**
 * This month against last month, in amount and percent: the whole months, and
 * while this month is still running, the same days of last month (1st to today),
 * which is the fair comparison. Per category below, on that same basis.
 */
export default function MonthCompare({
  year,
  month,
  today,
  side,
}: {
  year: number;
  month: number;
  today: string;
  side: Kind;
}) {
  const question = useMemo<Question>(
    () => ({ side, ranges: comparisonRanges(year, month, today) }),
    [side, year, month, today],
  );
  const { ranges } = question;
  const [loadedTotals, setTotals] = useState<Totals | null>(null);
  // Figures of another month or side are hidden from the first render after a change.
  const totals = loadedTotals?.for === question ? loadedTotals : null;
  const [error, setError] = useState("");

  /** The question on screen now; an answer to an older one arrived too late. */
  const latest = useRef(question);
  latest.current = question;

  const load = useCallback(async () => {
    try {
      const { side, ranges } = question;
      const { current, previous, previousSame } = ranges;
      const [cur, prev, same] = await Promise.all([
        api.categoryTotals(side, current.from, current.to),
        api.categoryTotals(side, previous.from, previous.to),
        previousSame ? api.categoryTotals(side, previousSame.from, previousSame.to) : Promise.resolve(null),
      ]);
      if (latest.current !== question) return;
      setTotals({ for: question, current: cur, previous: prev, previousSame: same });
      setError("");
    } catch (e) {
      if (latest.current === question) setError(api.errorText(e));
    }
  }, [question]);

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    const refresh = () => document.visibilityState === "visible" && void load();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [load]);

  const prevMonth = Number(ranges.previous.from.slice(5, 7));
  // Categories compare like with like: the same days while the month runs.
  const basis = totals ? (totals.previousSame ?? totals.previous) : [];
  const rows = useMemo(() => (totals ? categoryRows(totals.current, basis) : []), [totals, basis]);

  return (
    <Card className="gap-4" aria-busy={!totals || undefined}>
      <CardHeader>
        <CardTitle>So với tháng {prevMonth}</CardTitle>
        <CardDescription>
          {ranges.inProgress
            ? `Tháng đang chạy: so cùng kỳ ${span(ranges.current)} với ${span(ranges.previousSame!)}, và với cả tháng ${prevMonth}.`
            : `Cả tháng ${month} so với cả tháng ${prevMonth}.`}
        </CardDescription>
      </CardHeader>

      {error && (
        <p className="text-sm text-danger" role="alert">
          {error}
        </p>
      )}

      {totals && (
        <>
          <div className="grid gap-4 sm:grid-cols-2">
            {totals.previousSame && (
              <Line
                side={side}
                label={`Cùng kỳ (${span(ranges.current)})`}
                now={sum(totals.current)}
                before={sum(totals.previousSame)}
                beforeLabel={`Tháng ${prevMonth}, ${span(ranges.previousSame!)}`}
              />
            )}
            <Line
              side={side}
              label={ranges.inProgress ? "Tháng này tới hôm nay" : `Cả tháng ${month}`}
              now={sum(totals.current)}
              before={sum(totals.previous)}
              beforeLabel={`Cả tháng ${prevMonth}`}
            />
          </div>

          {rows.length > 0 && (
            <div className="border-t border-line pt-3">
              <p className="mb-1 text-xs font-medium text-ink-muted">
                Theo {side === "income" ? "loại thu" : "loại chi tiêu"}{ranges.inProgress ? " (cùng kỳ)" : ""}
              </p>
              <ul className="-mx-2">
                {rows.map((r) => (
                  <li key={r.categoryId} className="flex items-center gap-3 rounded-xl px-2 py-1.5">
                    <span
                      aria-hidden
                      className="flex size-8 shrink-0 items-center justify-center rounded-lg text-sm"
                      style={{ background: `hsl(${categoryHue(r.categoryId)} 65% 42% / 0.16)` }}
                    >
                      {r.icon}
                    </span>
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-sm font-medium">{r.name}</span>
                      <span className="money block truncate text-xs text-ink-muted">
                        {formatVnd(r.current)} · trước {formatVnd(r.previous)}
                      </span>
                    </span>
                    <Change side={side} now={r.current} before={r.previous} />
                  </li>
                ))}
              </ul>
            </div>
          )}
        </>
      )}
    </Card>
  );
}
