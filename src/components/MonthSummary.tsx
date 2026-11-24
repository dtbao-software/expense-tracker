import { TrendingDown, TrendingUp } from "lucide-react";
import { formatVnd } from "@/lib/format";
import { Badge } from "@/components/ui/badge";

type Props = {
  monthTotal: number;
  previousTotal: number;
  daysWithSpending: number;
};

/** The numbers that answer "how is this month going?", at the top of the calendar card. */
export default function MonthSummary({ monthTotal, previousTotal, daysWithSpending }: Props) {
  const delta = monthTotal - previousTotal;
  const percent = previousTotal > 0 ? Math.round((delta / previousTotal) * 100) : null;
  const average = daysWithSpending > 0 ? Math.round(monthTotal / daysWithSpending) : 0;

  return (
    <div className="flex flex-wrap items-end justify-between gap-x-4 gap-y-2">
      <div>
        <p className="text-xs font-medium text-ink-muted">Tổng chi tháng</p>
        <p className="money mt-0.5 font-display text-3xl font-semibold">{formatVnd(monthTotal)}</p>
      </div>

      <div className="flex flex-col items-end gap-1.5 text-right">
        {previousTotal > 0 &&
          (delta === 0 ? (
            <Badge>Bằng tháng trước</Badge>
          ) : (
            <Badge variant={delta > 0 ? "up" : "down"} className="money">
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
