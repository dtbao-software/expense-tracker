import { TrendingDown, TrendingUp } from "lucide-react";
import { formatVnd } from "@/lib/format";
import { cn } from "@/lib/utils";
import { Badge } from "@/components/ui/badge";

type Props = {
  /** Spent this month. */
  monthTotal: number;
  /** Received this month; Thu and Còn lại show only once there is some. */
  incomeTotal: number;
  /** Spent last month. */
  previousTotal: number;
  daysWithSpending: number;
};

function Figure({ label, value, className }: { label: string; value: number; className?: string }) {
  return (
    <div>
      <p className="text-xs font-medium text-ink-muted">{label}</p>
      <p className={cn("money mt-0.5 font-display text-lg font-semibold", className)}>{formatVnd(value)}</p>
    </div>
  );
}

/** The numbers that answer "how is this month going?", at the top of the calendar card. */
export default function MonthSummary({ monthTotal, incomeTotal, previousTotal, daysWithSpending }: Props) {
  const balance = incomeTotal - monthTotal;
  const delta = monthTotal - previousTotal;
  const percent = previousTotal > 0 ? Math.round((delta / previousTotal) * 100) : null;
  const average = daysWithSpending > 0 ? Math.round(monthTotal / daysWithSpending) : 0;

  return (
    <div className="flex flex-wrap items-end justify-between gap-x-4 gap-y-2">
      <div className="flex flex-wrap items-end gap-x-6 gap-y-2">
        <div>
          <p className="text-xs font-medium text-ink-muted">Tổng chi tháng</p>
          <p className="money mt-0.5 font-display text-3xl font-semibold">{formatVnd(monthTotal)}</p>
        </div>
        {incomeTotal > 0 && (
          <>
            <Figure label="Tổng thu" value={incomeTotal} className="text-accent" />
            {/* The minus sign says it too, not the colour alone. */}
            <Figure label="Còn lại" value={balance} className={balance < 0 ? "text-danger" : undefined} />
          </>
        )}
      </div>

      {/* Narrower than this it wraps under the figures, so it lines up with them. */}
      <div className="flex flex-col items-start gap-1.5 min-[1100px]:items-end min-[1100px]:text-right">
        {previousTotal > 0 &&
          (delta === 0 ? (
            <Badge>Bằng tháng trước</Badge>
          ) : (
            <Badge variant={delta > 0 ? "bad" : "good"} className="money">
              {delta > 0 ? <TrendingUp /> : <TrendingDown />}
              {formatVnd(Math.abs(delta))}
              {percent !== null && ` (${Math.abs(percent)}%)`} so với tháng trước
            </Badge>
          ))}
        <p className="text-xs text-ink-muted">
          {daysWithSpending > 0
            ? `${daysWithSpending} ngày có chi tiêu · trung bình ${formatVnd(average)}/ngày`
            : "Tháng này chưa có khoản chi nào"}
        </p>
      </div>
    </div>
  );
}
