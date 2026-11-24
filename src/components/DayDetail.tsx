import { Trash2 } from "lucide-react";
import type { Expense } from "@/lib/api";
import { categoryHue, formatVnd, longDate } from "@/lib/format";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card";

type Props = {
  dateKey: string;
  expenses: Expense[];
  onDelete: (id: number) => void;
  /** Id of the expense saved a moment ago; its row animates in once. */
  justAddedId: number | null;
};

/** What was spent on the selected day, newest first. */
export default function DayDetail({ dateKey, expenses, onDelete, justAddedId }: Props) {
  const total = expenses.reduce((sum, e) => sum + e.amount, 0);

  return (
    <Card className="min-h-0">
      <CardHeader>
        <CardTitle>{longDate(dateKey)}</CardTitle>
        <CardAction className="money text-sm font-semibold">{formatVnd(total)}</CardAction>
      </CardHeader>

      {expenses.length === 0 ? (
        <p className="text-sm text-ink-muted">Ngày này chưa có khoản chi nào.</p>
      ) : (
        <ul className="scroll-fade -mx-2 min-h-0 flex-1 overflow-y-auto">
          {expenses.map((e) => (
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
                onClick={() => onDelete(e.id)}
                aria-label={`Xóa khoản ${e.categoryName} ${formatVnd(e.amount)}`}
                className="text-ink-muted opacity-0 group-hover:opacity-100 hover:text-danger focus-visible:opacity-100"
              >
                <Trash2 />
              </Button>
            </li>
          ))}
        </ul>
      )}
    </Card>
  );
}
