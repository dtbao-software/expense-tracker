import { compactVnd, daysInMonth, formatVnd, keyFor, leadingBlanks, todayKey, WEEKDAYS } from "../lib/format";

type Props = {
  year: number;
  month: number;
  dayTotals: Record<string, number>;
  selected: string;
  onSelect: (key: string) => void;
};

/**
 * Month grid, Monday first. Each day shows what was spent that day; the cell tint
 * scales with the amount relative to the busiest day of the month, so a heavy day
 * is visible before reading a single number.
 */
export default function Calendar({ year, month, dayTotals, selected, onSelect }: Props) {
  const total = daysInMonth(year, month);
  const blanks = leadingBlanks(year, month);
  const today = todayKey();
  const max = Math.max(0, ...Object.entries(dayTotals)
    .filter(([k]) => k.startsWith(`${year}-${String(month).padStart(2, "0")}`))
    .map(([, v]) => v));

  return (
    <div className="flex h-full flex-col">
      <div className="mb-1 grid grid-cols-7 gap-2 px-1">
        {WEEKDAYS.map((w) => (
          <div key={w} className="pb-1 text-center text-xs font-medium text-ink-muted">
            {w}
          </div>
        ))}
      </div>

      <div className="grid flex-1 grid-cols-7 grid-rows-6 gap-2">
        {Array.from({ length: blanks }, (_, i) => (
          <div key={`blank-${i}`} aria-hidden className="rounded-xl border border-transparent" />
        ))}

        {Array.from({ length: total }, (_, i) => {
          const day = i + 1;
          const key = keyFor(year, month, day);
          const amount = dayTotals[key] ?? 0;
          const isToday = key === today;
          const isSelected = key === selected;
          // Keep the faintest tint readable rather than invisible.
          const intensity = amount > 0 && max > 0 ? 0.1 + 0.45 * (amount / max) : 0;

          return (
            <button
              key={key}
              type="button"
              onClick={() => onSelect(key)}
              aria-label={`Ngày ${day}: ${amount > 0 ? formatVnd(amount) : "chưa có khoản chi"}`}
              aria-current={isToday ? "date" : undefined}
              className={`group flex cursor-pointer flex-col items-start justify-between rounded-xl border p-2 text-left transition-colors duration-200 hover:border-primary ${
                isSelected ? "border-primary ring-2 ring-primary/40" : "border-line"
              }`}
              style={{ background: `rgba(var(--heat), ${intensity})` }}
            >
              <span
                className={`flex h-6 w-6 items-center justify-center rounded-full text-sm ${
                  isToday
                    ? "bg-primary font-semibold text-on-primary"
                    : "font-medium text-ink-muted group-hover:text-ink"
                }`}
              >
                {day}
              </span>
              {amount > 0 && (
                <span className="money w-full truncate text-right text-sm font-semibold text-ink">
                  {compactVnd(amount)}
                </span>
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
}
