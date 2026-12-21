import { useEffect, useId, useRef, useState } from "react";
import { compactVnd, formatVnd } from "@/lib/format";
import { axisLabels, niceMax, periodLabel, type Bar, type Side } from "@/lib/stats";
import { cn } from "@/lib/utils";

/** Plot height; the axis labels sit outside it. */
const PLOT_H = 200;
/** Room above the plot so the top grid label is not cut in half. */
const PAD_TOP = 10;
/** Room for the y axis labels on the left and the x axis labels below. */
const AXIS_W = 44;
const AXIS_H = 22;

type Props = {
  bars: Bar[];
  by: "day" | "month";
  /** Read by a screen reader before the values, e.g. "Chi theo ngày trong tháng". */
  label: string;
  /** The side drawn: spending in blue, income in the green it has everywhere else. */
  side: Side;
  busy?: boolean;
};

/**
 * One side of the book as bars over time, drawn in SVG at the container's real width so text
 * never stretches. Pointing at (or tapping) a bar shows its day and amount; with
 * the keyboard, the arrow keys walk the bars and Home/End jump to the ends.
 */
export default function SpendingChart({ bars, by, label, side, busy }: Props) {
  const wrap = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [active, setActive] = useState<number | null>(null);
  const tipId = useId();

  useEffect(() => {
    const el = wrap.current;
    if (!el) return;
    const observer = new ResizeObserver(([entry]) => setWidth(Math.floor(entry.contentRect.width)));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  // A new range starts with nothing picked.
  useEffect(() => setActive(null), [bars]);

  const top = niceMax(Math.max(0, ...bars.map((b) => b.total)));
  const plotW = Math.max(0, width - AXIS_W);
  const step = bars.length ? plotW / bars.length : 0;
  // Gaps only while bars are wide enough to keep them; a year of days packs tight.
  const gap = step >= 8 ? Math.min(6, step * 0.25) : step >= 3 ? 1 : 0;
  const base = PAD_TOP + PLOT_H;
  const y = (v: number) => (top ? base - (v / top) * PLOT_H : base);
  const grid = top ? [top, top / 2] : [];
  const labels = axisLabels(bars, by);

  function indexAt(clientX: number) {
    const box = wrap.current?.getBoundingClientRect();
    if (!box || !step) return null;
    const i = Math.floor((clientX - box.left - AXIS_W) / step);
    return i >= 0 && i < bars.length ? i : null;
  }

  function onKeyDown(e: React.KeyboardEvent) {
    if (!bars.length) return;
    const last = bars.length - 1;
    const moves: Record<string, number> = {
      ArrowLeft: Math.max(0, (active ?? last + 1) - 1),
      ArrowRight: Math.min(last, (active ?? -1) + 1),
      Home: 0,
      End: last,
    };
    if (!(e.key in moves)) {
      if (e.key === "Escape") setActive(null);
      return;
    }
    e.preventDefault();
    setActive(moves[e.key]);
  }

  const picked = active !== null ? bars[active] : null;
  // The tooltip centres on its bar but never leaves the chart.
  const tipX = active !== null ? AXIS_W + (active + 0.5) * step : 0;

  return (
    <div
      ref={wrap}
      className={cn("relative select-none transition-opacity duration-200", busy && "opacity-60")}
      aria-busy={busy || undefined}
    >
      {width > 0 && (
        <svg
          width={width}
          height={PAD_TOP + PLOT_H + AXIS_H}
          role="img"
          tabIndex={0}
          aria-label={label}
          aria-describedby={picked ? tipId : undefined}
          className="block touch-pan-y rounded-lg"
          onPointerMove={(e) => e.pointerType === "mouse" && setActive(indexAt(e.clientX))}
          onPointerDown={(e) => setActive(indexAt(e.clientX))}
          onPointerLeave={(e) => e.pointerType === "mouse" && setActive(null)}
          onKeyDown={onKeyDown}
          onBlur={() => setActive(null)}
        >
          {grid.map((v) => (
            <g key={v}>
              <line x1={AXIS_W} x2={width} y1={y(v)} y2={y(v)} className="stroke-line" strokeDasharray="3 3" />
              <text x={AXIS_W - 6} y={y(v)} dy="0.32em" textAnchor="end" className="money fill-ink-muted text-[11px]">
                {compactVnd(v)}
              </text>
            </g>
          ))}
          <line x1={AXIS_W} x2={width} y1={base} y2={base} className="stroke-line" />

          {bars.map((b, i) =>
            b.total > 0 ? (
              <rect
                key={b.period}
                x={AXIS_W + i * step + gap / 2}
                y={y(b.total)}
                width={Math.max(1, step - gap)}
                height={Math.max(1, base - y(b.total))}
                rx={step - gap >= 6 ? 3 : 0}
                className={cn(
                  "transition-opacity duration-150",
                  side === "income" ? "fill-accent" : "fill-primary",
                  active !== null && active !== i && "opacity-35",
                )}
              />
            ) : null,
          )}

          {/* An empty bar still shows where the pointer is. */}
          {picked && picked.total === 0 && (
            <line
              x1={tipX}
              x2={tipX}
              y1={base - 6}
              y2={base}
              className="stroke-ink-muted"
              strokeWidth={2}
            />
          )}

          {labels.map((l) => (
            <text
              key={l.index}
              x={AXIS_W + l.index * step}
              y={base + 15}
              className="money fill-ink-muted text-[11px]"
            >
              {l.text}
            </text>
          ))}
        </svg>
      )}
      {!width && <div style={{ height: PAD_TOP + PLOT_H + AXIS_H }} />}

      {picked && (
        <div
          id={tipId}
          role="status"
          className="pointer-events-none absolute top-0 z-10 rounded-xl bg-surface-raised px-3 py-2 text-xs shadow-raised"
          style={{
            left: Math.min(Math.max(tipX, AXIS_W + 70), width - 70),
            transform: "translateX(-50%)",
          }}
        >
          <p className="whitespace-nowrap text-ink-muted">{periodLabel(picked.period)}</p>
          <p className="money mt-0.5 whitespace-nowrap font-semibold">
            {picked.total > 0 ? formatVnd(picked.total) : side === "income" ? "Không thu" : "Không chi"}
          </p>
        </div>
      )}
    </div>
  );
}
