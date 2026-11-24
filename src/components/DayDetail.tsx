import { Trash2, Undo2 } from "lucide-react";
import type { Expense } from "@/lib/api";
import { categoryHue, formatVnd, longDate } from "@/lib/format";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card";

/** An expense deleted a moment ago, while it can still be brought back. */
export type Removed = {
  expense: Expense;
  /** Its position in the day's list, so the undo line takes its place. */
  index: number;
  /** Deleted from the keyboard: the undo button takes the focus. */
  viaKeyboard: boolean;
};

type Props = {
  dateKey: string;
  expenses: Expense[];
  onDelete: (removed: Removed) => void;
  /** Id of the expense saved a moment ago; its row animates in once. */
  justAddedId: number | null;
  removed: Removed | null;
  onUndo: () => void;
  restoring: boolean;
};

/**
 * What was spent on the selected day, newest first. A delete takes one click and
 * no dialog; the row is replaced for a few seconds by a line that can undo it.
 */
export default function DayDetail({
  dateKey,
  expenses,
  onDelete,
  justAddedId,
  removed,
  onUndo,
  restoring,
}: Props) {
  const total = expenses.reduce((sum, e) => sum + e.amount, 0);
  const undo = removed && removed.expense.spentOn === dateKey ? removed : null;

  const rows = expenses.map((e, index) => (
    <li
      key={e.id}
      className={cn(
        "group flex items-center gap-3 rounded-xl px-2 py-1.5 transition-colors duration-200 hover:bg-fill",
        e.id === justAddedId && "enter-row",
      )}
    >
      <span
        aria-hidden
        className="flex size-8 shrink-0 items-center justify-center rounded-lg text-sm"
        style={{ background: `hsl(${categoryHue(e.categoryId)} 65% 42% / 0.16)` }}
      >
        {e.categoryIcon}
      </span>
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-medium">{e.categoryName}</span>
        {e.note && <span className="block truncate text-xs text-ink-muted">{e.note}</span>}
      </span>
      <span className="money shrink-0 text-sm font-semibold">{formatVnd(e.amount)}</span>
      <Button
        variant="destructive"
        size="icon-sm"
        // detail 0: activated by Enter or Space rather than a pointer.
        onClick={(ev) => onDelete({ expense: e, index, viaKeyboard: ev.detail === 0 })}
        aria-label={`Xóa khoản ${e.categoryName} ${formatVnd(e.amount)}`}
        // A touch screen has no hover to reveal it, so there it always shows.
        className="text-ink-muted opacity-0 group-hover:opacity-100 hover:text-danger focus-visible:opacity-100 pointer-coarse:opacity-100"
      >
        <Trash2 />
      </Button>
    </li>
  ));

  if (undo) {
    const e = undo.expense;
    rows.splice(
      Math.min(undo.index, rows.length),
      0,
      // Same height as a row, so nothing below moves when it comes and goes.
      <li key={`undo-${e.id}`} className="fade-in flex min-h-11 items-center gap-3 rounded-xl px-2 py-1.5">
        <span role="status" className="min-w-0 flex-1 truncate text-sm text-ink-muted">
          Đã xóa <span className="money">{formatVnd(e.amount)}</span> · {e.categoryIcon} {e.categoryName}
        </span>
        <Button
          variant="ghost"
          size="xs"
          autoFocus={undo.viaKeyboard}
          disabled={restoring}
          onClick={onUndo}
          className="text-primary"
        >
          <Undo2 />
          Hoàn tác
        </Button>
      </li>,
    );
  }

  return (
    <Card className="min-h-0">
      <CardHeader>
        <CardTitle>{longDate(dateKey)}</CardTitle>
        <CardAction className="money text-sm font-semibold">{formatVnd(total)}</CardAction>
      </CardHeader>

      {rows.length === 0 ? (
        <p className="text-sm text-ink-muted">Ngày này chưa có khoản chi nào.</p>
      ) : (
        <ul className="scroll-fade -mx-2 min-h-0 flex-1 overflow-y-auto">{rows}</ul>
      )}
    </Card>
  );
}
