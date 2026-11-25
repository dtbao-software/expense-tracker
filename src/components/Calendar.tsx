import { compactVnd, daysInMonth, formatVnd, keyFor, leadingBlanks, todayKey, WEEKDAYS } from "@/lib/format";
import { cn } from "@/lib/utils";

type Props = {
  year: number;
  month: number;
  dayTotals: Record<string, number>;
  selected: string;
  onSelect: (key: string) => void;
  /**
   * Which way the last month change went: -1 back, 1 forward, 0 none (no slide).
   * App resets it to 0 when a view is entered, so a remount never replays a slide.
   */
  direction: -1 | 0 | 1;
};

/**
 * Month grid, Monday first. Each day shows what was spent that day; the cell tint
 * scales with the amount relative to the busiest day of the month, so a heavy day
 * is visible before reading a single number.
 */
export default function Calendar({ year, month, dayTotals, selected, onSelect, direction }: Props) {
  const total = daysInMonth(year, month);
  const blanks = leadingBlanks(year, month);
  const today = todayKey();
  const max = Math.max(0, ...Object.entries(dayTotals)
    .filter(([k]) => k.startsWith(`${year}-${String(month).padStart(2, "0")}`))
    .map(([, v]) => v));

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="mb-1 grid grid-cols-7 gap-1.5">
        {WEEKDAYS.map((w) => (
          // Centred over the day number (24px, at the cell's top left after its 6px
          // padding) rather than over the cell, so a wide window cannot leave a date
          // looking as if it belongs to the column beside it.
          <div key={w} className="ml-1.5 flex w-6 justify-center pb-1 text-xs font-medium whitespace-nowrap text-ink-muted">
            {w}
          </div>
        ))}
      </div>

      {/* Keyed by month so a change remounts the grid and plays the slide once. */}
      <div
        key={`${year}-${month}`}
        className={cn("grid flex-1 grid-cols-7 grid-rows-6 gap-1.5", direction !== 0 && "enter-month")}
        style={{ "--from-x": `${direction * 16}px` } as React.CSSProperties}
      >
        {Array.from({ length: blanks }, (_, i) => (
          <div key={`blank-${i}`} aria-hidden />
        ))}

        {Array.from({ length: total }, (_, i) => {
          const day = i + 1;
          const key = keyFor(year, month, day);
          const amount = dayTotals[key] ?? 0;
          const isToday = key === today;
          const isSelected = key === selected;
          // Keep the faintest tint readable rather than invisible; the ceiling keeps
          // ink text >= 9:1 on the busiest day.
          const intensity = amount > 0 && max > 0 ? 0.08 + 0.32 * (amount / max) : 0;

          return (
            <button
              key={key}
              type="button"
              onClick={() => onSelect(key)}
              aria-label={`Ngày ${day}: ${amount > 0 ? formatVnd(amount) : "chưa có khoản chi"}`}
              aria-current={isToday ? "date" : undefined}
              aria-pressed={isSelected}
              className={cn(
                "press group flex cursor-pointer flex-col items-start justify-between rounded-xl p-1.5 text-left",
                isSelected ? "ring-2 ring-primary" : "hover:ring-2 hover:ring-fill-strong",
                amount === 0 && "hover:bg-fill",
              )}
              style={intensity > 0 ? { background: `rgba(var(--heat), ${intensity})` } : undefined}
            >
              <span
                className={cn(
                  "flex size-6 items-center justify-center rounded-full text-sm",
                  isToday && "bg-primary font-semibold text-on-primary",
                  !isToday && amount > 0 && "font-medium text-ink",
                  !isToday && amount === 0 && "text-ink-muted group-hover:text-ink",
                )}
              >
                {day}
              </span>
              {amount > 0 && (
                <span className="money w-full truncate px-0.5 text-right text-sm font-semibold text-ink">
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
