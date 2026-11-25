import { useEffect, useRef, useState } from "react";
import { CalendarDays, ChevronLeft, ChevronRight } from "lucide-react";
import { Popover } from "radix-ui";
import {
  addMonths,
  dayLabel,
  daysInMonth,
  keyFor,
  leadingBlanks,
  longDate,
  monthLabel,
  shiftDay,
  todayKey,
  WEEKDAYS,
} from "@/lib/format";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";

type Props = {
  id: string;
  /** `YYYY-MM-DD`. */
  value: string;
  onChange: (key: string) => void;
};

/** Arrow keys move the focused day by these many days. */
const ARROW_DAYS: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

/**
 * The entry form's day field. The browser's own date picker spoke the browser's
 * language (November, Su Mo Tu, Clear) and started the week on Sunday, beside a
 * Vietnamese calendar that starts on Monday; this one matches the calendar.
 * One Tab stop; Enter or Space opens it, arrows move the day, Enter picks, Esc
 * closes and leaves the day as it was.
 */
export default function DatePicker({ id, value, onChange }: Props) {
  const [open, setOpen] = useState(false);
  /** The day the arrow keys are on; its month is the one shown. */
  const [focused, setFocused] = useState(value);
  const picked = useRef(false);
  const grid = useRef<HTMLDivElement>(null);
  const today = todayKey();
  const [y, m] = focused.split("-").map(Number);

  // Every opening starts on the day the form has.
  useEffect(() => {
    if (open) setFocused(value);
  }, [open, value]);

  // The focus follows the day the arrow keys moved to, once its month is drawn
  // (crossing into another month redraws the grid and drops the old button, so the
  // focus cannot be checked for; the key handler marks the move instead). Opening
  // sets the focus in onOpenAutoFocus.
  const moved = useRef(false);
  useEffect(() => {
    if (!open || !moved.current) return;
    moved.current = false;
    grid.current?.querySelector<HTMLButtonElement>(`[data-day="${focused}"]`)?.focus();
  }, [open, focused]);

  function pick(key: string) {
    picked.current = true;
    setOpen(false);
    onChange(key);
  }

  function onGridKeyDown(e: React.KeyboardEvent) {
    const days = ARROW_DAYS[e.key];
    if (days !== undefined) {
      e.preventDefault();
      moved.current = true;
      setFocused((k) => shiftDay(k, days));
    } else if (e.key === "PageUp" || e.key === "PageDown") {
      e.preventDefault();
      moved.current = true;
      shiftMonth(e.key === "PageUp" ? -1 : 1);
    }
  }

  /** Same day number in the next or previous month, kept inside that month. */
  function shiftMonth(delta: -1 | 1) {
    setFocused((k) => {
      const next = addMonths(y, m, delta);
      const day = Math.min(Number(k.slice(8)), daysInMonth(next.year, next.month));
      return keyFor(next.year, next.month, day);
    });
  }

  const blanks = leadingBlanks(y, m);
  const count = daysInMonth(y, m);
  const yesterday = shiftDay(today, -1);

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          id={id}
          type="button"
          aria-label={`Ngày chi: ${longDate(value)}`}
          className="flex h-9 w-full cursor-pointer items-center justify-between gap-2 rounded-xl bg-surface-2 px-3 text-sm text-ink transition-colors duration-200 hover:bg-fill-strong"
        >
          {dayLabel(value, today)}
          <CalendarDays className="size-4 shrink-0 text-ink-muted" />
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          align="start"
          sideOffset={6}
          collisionPadding={12}
          aria-label="Chọn ngày chi"
          // The focus goes to the selected day, not the first button (‹). It is set
          // here, when Radix would move it, because an effect runs while the popover
          // is still being measured and cannot take the focus yet.
          onOpenAutoFocus={(e) => {
            e.preventDefault();
            const day = (e.currentTarget as HTMLElement).querySelector<HTMLButtonElement>(`[data-day="${value}"]`);
            (day ?? (e.currentTarget as HTMLElement).querySelector<HTMLButtonElement>("[data-day]"))?.focus();
          }}
          // Picking a day hands the focus to the amount (the form does that); only a
          // close without a pick returns it to this field.
          onCloseAutoFocus={(e) => {
            if (picked.current) e.preventDefault();
            picked.current = false;
          }}
          className="fade-in z-50 w-72 rounded-2xl bg-surface p-3 text-ink shadow-raised ring-1 ring-line"
        >
          <div className="mb-2 flex items-center justify-between">
            <p className="font-display text-sm font-semibold">{monthLabel(y, m)}</p>
            <div className="flex">
              <Button variant="ghost" size="icon-sm" onClick={() => shiftMonth(-1)} aria-label="Tháng trước">
                <ChevronLeft />
              </Button>
              <Button variant="ghost" size="icon-sm" onClick={() => shiftMonth(1)} aria-label="Tháng sau">
                <ChevronRight />
              </Button>
            </div>
          </div>

          <div className="grid grid-cols-7 gap-1 text-center text-xs font-medium text-ink-muted">
            {WEEKDAYS.map((w) => (
              <span key={w} className="pb-1">
                {w}
              </span>
            ))}
          </div>
          <div ref={grid} className="grid grid-cols-7 gap-1" onKeyDown={onGridKeyDown}>
            {Array.from({ length: blanks }, (_, i) => (
              <span key={`blank-${i}`} aria-hidden />
            ))}
            {Array.from({ length: count }, (_, i) => {
              const key = keyFor(y, m, i + 1);
              const isValue = key === value;
              return (
                <button
                  key={key}
                  type="button"
                  data-day={key}
                  // Roving focus: one stop for Tab, the arrows move inside.
                  tabIndex={key === focused ? 0 : -1}
                  onClick={() => pick(key)}
                  aria-label={longDate(key)}
                  aria-pressed={isValue}
                  aria-current={key === today ? "date" : undefined}
                  className={cn(
                    "press flex h-8 cursor-pointer items-center justify-center rounded-lg text-sm pointer-coarse:h-10",
                    isValue ? "bg-primary font-semibold text-on-primary" : "hover:bg-fill",
                    !isValue && key === today && "font-semibold text-primary",
                  )}
                >
                  {i + 1}
                </button>
              );
            })}
          </div>

          <div className="mt-3 flex gap-2">
            <Button variant="secondary" size="sm" className="flex-1" onClick={() => pick(today)}>
              Hôm nay
            </Button>
            <Button variant="secondary" size="sm" className="flex-1" onClick={() => pick(yesterday)}>
              Hôm qua
            </Button>
          </div>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
