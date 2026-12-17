import type { Kind } from "@/lib/api";
import { cn } from "@/lib/utils";
import { Kbd } from "@/components/ui/kbd";

const SIDES: { kind: Kind; label: string; key: string }[] = [
  { kind: "expense", label: "Chi", key: "-" },
  { kind: "income", label: "Thu", key: "+" },
];

type Props = {
  value: Kind;
  onChange: (kind: Kind) => void;
  /** Names the group for a screen reader: what is being switched. */
  label: string;
  /** Show the key that switches to the other side (only where that key works). */
  showKeys?: boolean;
  className?: string;
};

/**
 * Chi | Thu: the book's two sides as a segmented radio group. One thumb slides
 * between the halves, the same as the view tabs; arrow keys switch while it has
 * the focus.
 */
export default function SideSwitch({ value, onChange, label, showKeys, className }: Props) {
  function onKeyDown(e: React.KeyboardEvent<HTMLDivElement>) {
    if (!["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(e.key)) return;
    e.preventDefault();
    const next: Kind = value === "expense" ? "income" : "expense";
    onChange(next);
    e.currentTarget.querySelector<HTMLElement>(`[data-side="${next}"]`)?.focus();
  }

  return (
    <div
      role="radiogroup"
      aria-label={label}
      onKeyDown={onKeyDown}
      style={{ "--segment": value === "expense" ? 0 : 1 } as React.CSSProperties}
      className={cn(
        "relative inline-grid h-8 auto-cols-fr grid-flow-col rounded-[10px] bg-fill p-0.5 pointer-coarse:h-11",
        "before:absolute before:inset-y-0.5 before:left-0.5 before:w-[calc((100%-0.25rem)/2)] before:translate-x-[calc(var(--segment)*100%)] before:rounded-lg before:bg-surface-raised before:shadow-raised before:transition-[translate] before:duration-440 before:ease-spring",
        className,
      )}
    >
      {SIDES.map((s) => {
        const active = s.kind === value;
        return (
          <button
            key={s.kind}
            type="button"
            role="radio"
            data-side={s.kind}
            aria-checked={active}
            aria-keyshortcuts={showKeys ? s.key : undefined}
            tabIndex={active ? 0 : -1}
            onClick={() => onChange(s.kind)}
            className={cn(
              "relative flex min-w-14 cursor-pointer items-center justify-center gap-1.5 rounded-lg px-3 text-[13px] font-medium whitespace-nowrap text-ink select-none",
              active && "font-semibold",
            )}
          >
            {s.label}
            {showKeys && !active && (
              <Kbd aria-hidden className="h-4 min-w-4 px-0.5 text-[11px] pointer-coarse:hidden">
                {s.key === "-" ? "−" : s.key}
              </Kbd>
            )}
          </button>
        );
      })}
    </div>
  );
}
