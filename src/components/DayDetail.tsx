import { Pencil, Trash2 } from "lucide-react";
import type { Expense } from "@/lib/api";
import { categoryHue, formatVnd, longDate } from "@/lib/format";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card";
import UndoLine from "@/components/UndoLine";

/** A record deleted a moment ago, while it can still be brought back. */
export type Removed = {
  expense: Expense;
  /** Its position in the day's list, so the undo line takes its place. */
  index: number;
  /** Deleted from the keyboard: the undo button takes the focus. */
  viaKeyboard: boolean;
};

type Props = {
  dateKey: string;
  /** The day's expenses and incomes, newest first. */
  records: Expense[];
  onDelete: (removed: Removed) => void;
  /** Opens the expense in the entry form to change it. */
  onEdit: (expense: Expense) => void;
  /** The expense open in the entry form, highlighted in the list. */
  editingId: number | null;
  /** Id of the expense saved a moment ago; its row animates in once. */
  justAddedId: number | null;
  removed: Removed | null;
  onUndo: () => void;
  /** True while the pointer or the focus rests on the undo line, so it waits. */
  onUndoHold: (held: boolean) => void;
  restoring: boolean;
};

/**
 * What was spent and received on the selected day, newest first. A click on a row opens it in
 * the entry form to change it. A delete takes one click and no dialog; the row is
 * replaced by a line that can undo it, which stays while the pointer or the focus
 * rests on it and goes a few seconds after.
 */
export default function DayDetail({
  dateKey,
  records,
  onDelete,
  onEdit,
  editingId,
  justAddedId,
  removed,
  onUndo,
  onUndoHold,
  restoring,
}: Props) {
  const sum = (kind: Expense["kind"]) =>
    records.reduce((total, e) => (e.kind === kind ? total + e.amount : total), 0);
  const hasIncome = records.some((e) => e.kind === "income");
  const undo = removed && removed.expense.spentOn === dateKey ? removed : null;
  // The row actions show on hover and on focus; a touch screen has no hover, so
  // there they always show.
  const rowAction = "text-ink-muted opacity-0 group-hover:opacity-100 focus-visible:opacity-100 pointer-coarse:opacity-100";

  const rows = records.map((e, index) => {
    const income = e.kind === "income";
    const label = `${income ? "thu" : "chi"} ${e.categoryName} ${formatVnd(e.amount)}`;
    const editing = e.id === editingId;
    return (
      <li
        key={e.id}
        aria-current={editing || undefined}
        className={cn(
          "group flex items-center gap-1 rounded-xl transition-colors duration-200 hover:bg-fill",
          editing && "bg-primary-soft hover:bg-primary-soft",
          e.id === justAddedId && "enter-row",
        )}
      >
        {/* The row itself is the edit target: a big, obvious one that needs no
            hover to find. The pencil beside it says the same to a first look. */}
        <button
          type="button"
          onClick={() => onEdit(e)}
          aria-label={`Sửa khoản ${label}`}
          title="Bấm để sửa khoản này"
          className="flex min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-xl py-1.5 pl-2 text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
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
          <span className={cn("money shrink-0 text-sm font-semibold", income && "text-accent")}>
            {income && "+"}
            {formatVnd(e.amount)}
          </span>
        </button>
        <Button
          variant="ghost"
          size="icon-sm"
          tabIndex={-1}
          onClick={() => onEdit(e)}
          aria-hidden
          title="Sửa khoản này"
          className={cn(rowAction, "hover:text-ink", editing && "opacity-100")}
        >
          <Pencil />
        </Button>
        <Button
          variant="destructive"
          size="icon-sm"
          // detail 0: activated by Enter or Space rather than a pointer.
          onClick={(ev) => onDelete({ expense: e, index, viaKeyboard: ev.detail === 0 })}
          aria-label={`Xóa khoản ${label}`}
          title="Xóa khoản này (có thể hoàn tác)"
          className={cn(rowAction, "mr-2 hover:text-danger")}
        >
          <Trash2 />
        </Button>
      </li>
    );
  });

  if (undo) {
    const e = undo.expense;
    rows.splice(
      Math.min(undo.index, rows.length),
      0,
      <UndoLine
        key={`undo-${e.id}`}
        onUndo={onUndo}
        onHold={onUndoHold}
        autoFocus={undo.viaKeyboard}
        restoring={restoring}
      >
        Đã xóa <span className="money">{formatVnd(e.amount)}</span> · {e.categoryIcon} {e.categoryName}
      </UndoLine>,
    );
  }

  return (
    <Card className="min-h-0">
      <CardHeader>
        <CardTitle>{longDate(dateKey)}</CardTitle>
        {/* A day with income names both figures; a day without reads as it always did. */}
        <CardAction className="money text-right text-sm font-semibold">
          {hasIncome ? (
            <>
              <span className="block text-accent">Thu {formatVnd(sum("income"))}</span>
              <span className="block">Chi {formatVnd(sum("expense"))}</span>
            </>
          ) : (
            formatVnd(sum("expense"))
          )}
        </CardAction>
      </CardHeader>

      {rows.length === 0 ? (
        <p className="text-sm text-ink-muted">Ngày này chưa có khoản nào.</p>
      ) : (
        <ul className="scroll-fade -mx-2 min-h-0 flex-1 overflow-y-auto">{rows}</ul>
      )}
    </Card>
  );
}
