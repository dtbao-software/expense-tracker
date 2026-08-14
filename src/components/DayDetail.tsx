import type { Expense } from "../lib/api";
import { categoryHue, formatVnd, longDate } from "../lib/format";

type Props = {
  dateKey: string;
  expenses: Expense[];
  onDelete: (id: number) => void;
};

function TrashIcon() {
  return (
    <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      <path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14M10 11v5M14 11v5" />
    </svg>
  );
}

/** What was spent on the selected day, newest first. */
export default function DayDetail({ dateKey, expenses, onDelete }: Props) {
  const total = expenses.reduce((sum, e) => sum + e.amount, 0);

  return (
    <section className="flex min-h-0 flex-col rounded-2xl border border-line bg-surface p-4">
      <div className="flex items-baseline justify-between gap-2">
        <h3 className="text-sm font-semibold">{longDate(dateKey)}</h3>
        <span className="money text-sm font-semibold">{formatVnd(total)}</span>
      </div>

      {expenses.length === 0 ? (
        <p className="mt-3 text-sm text-ink-muted">Ngày này chưa có khoản chi nào.</p>
      ) : (
        <ul className="mt-3 min-h-0 flex-1 space-y-1.5 overflow-y-auto pr-1">
          {expenses.map((e) => (
            <li
              key={e.id}
              className="group flex items-center gap-2.5 rounded-xl border border-line px-2.5 py-2"
            >
              <span
                aria-hidden
                className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg text-sm"
                style={{ background: `hsl(${categoryHue(e.categoryId)} 65% 42% / 0.18)` }}
              >
                {e.categoryIcon}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate text-sm font-medium">{e.categoryName}</span>
                {e.note && <span className="block truncate text-xs text-ink-muted">{e.note}</span>}
              </span>
              <span className="money shrink-0 text-sm font-semibold">{formatVnd(e.amount)}</span>
              <button
                type="button"
                onClick={() => onDelete(e.id)}
                aria-label={`Xóa khoản ${e.categoryName} ${formatVnd(e.amount)}`}
                className="shrink-0 cursor-pointer rounded-lg p-1.5 text-ink-muted opacity-0 transition-all duration-200 group-hover:opacity-100 hover:text-[var(--danger)] focus-visible:opacity-100"
              >
                <TrashIcon />
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
