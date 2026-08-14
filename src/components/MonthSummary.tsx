import { formatVnd, monthLabel } from "../lib/format";

type Props = {
  year: number;
  month: number;
  monthTotal: number;
  previousTotal: number;
  daysWithSpending: number;
  onShift: (delta: number) => void;
  onToday: () => void;
};

function Chevron({ dir }: { dir: "left" | "right" }) {
  return (
    <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      <path d={dir === "left" ? "M15 18l-6-6 6-6" : "M9 6l6 6-6 6"} />
    </svg>
  );
}

/** Month navigation plus the two numbers that answer "how is this month going?". */
export default function MonthSummary({
  year,
  month,
  monthTotal,
  previousTotal,
  daysWithSpending,
  onShift,
  onToday,
}: Props) {
  const delta = monthTotal - previousTotal;
  const percent = previousTotal > 0 ? Math.round((delta / previousTotal) * 100) : null;
  const average = daysWithSpending > 0 ? Math.round(monthTotal / daysWithSpending) : 0;

  return (
    <header className="flex flex-wrap items-end justify-between gap-4">
      <div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => onShift(-1)}
            aria-label="Tháng trước"
            className="flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-line text-ink-muted transition-colors duration-200 hover:border-primary hover:text-ink"
          >
            <Chevron dir="left" />
          </button>
          <button
            type="button"
            onClick={() => onShift(1)}
            aria-label="Tháng sau"
            className="flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-line text-ink-muted transition-colors duration-200 hover:border-primary hover:text-ink"
          >
            <Chevron dir="right" />
          </button>
          <h2 className="ml-2 text-xl font-semibold tracking-tight">{monthLabel(year, month)}</h2>
          <button
            type="button"
            onClick={onToday}
            className="ml-2 cursor-pointer rounded-lg px-2.5 py-1 text-xs font-medium text-primary transition-colors duration-200 hover:bg-primary-soft"
          >
            Hôm nay
          </button>
        </div>
        <p className="mt-2 text-sm text-ink-muted">
          {daysWithSpending > 0
            ? `${daysWithSpending} ngày có chi tiêu · trung bình ${formatVnd(average)}/ngày`
            : "Tháng này chưa có khoản chi nào"}
        </p>
      </div>

      <div className="text-right">
        <p className="text-xs font-medium uppercase tracking-wide text-ink-muted">Tổng chi tháng</p>
        <p className="money text-3xl font-semibold tracking-tight">{formatVnd(monthTotal)}</p>
        {previousTotal > 0 && (
          <p className="money mt-1 text-sm" style={{ color: delta > 0 ? "var(--danger)" : "var(--accent)" }}>
            {delta > 0 ? "▲" : "▼"} {formatVnd(Math.abs(delta))}
            {percent !== null && ` (${Math.abs(percent)}%)`} so với tháng trước
          </p>
        )}
      </div>
    </header>
  );
}
