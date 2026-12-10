import { useCallback, useEffect, useState } from "react";
import { Landmark } from "lucide-react";
import * as api from "@/lib/api";
import { todayKey } from "@/lib/format";
import { KEY_RECONCILED, statementDue } from "@/lib/statement-reminder";
import { Button } from "@/components/ui/button";

/** `2026-11` -> `tháng 11/2026` */
const monthName = (ym: string) => `tháng ${Number(ym.slice(5, 7))}/${ym.slice(0, 4)}`;

/**
 * Once a month (from the day chosen in Settings): get last month's bank statement
 * and compare it with the book. A quiet strip, never a dialog: it takes no focus
 * and costs the entry path nothing. "Đã đối chiếu" ends it for that month; "Để
 * sau" hides it until the app is opened again.
 *
 * `refreshKey` changes when the user may have edited the reminder settings (a view
 * change), so the strip follows them without a reload.
 */
export default function StatementBanner({ refreshKey }: { refreshKey: string }) {
  const [due, setDue] = useState<string | null>(null);
  const [later, setLater] = useState(false);
  const [busy, setBusy] = useState(false);

  const check = useCallback(() => {
    api
      .getSettings()
      .then((s) => setDue(statementDue(s, todayKey())))
      .catch(() => {});
  }, []);

  useEffect(check, [check, refreshKey]);

  useEffect(() => {
    const refresh = () => document.visibilityState === "visible" && check();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [check]);

  if (!due || later) return null;

  async function done() {
    if (!due) return;
    setBusy(true);
    try {
      await api.setSetting(KEY_RECONCILED, due);
      setDue(null);
    } catch {
      // Left showing; the next check or press tries again.
    } finally {
      setBusy(false);
    }
  }

  return (
    <aside
      aria-label="Nhắc đối chiếu sao kê"
      className="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-2 rounded-2xl bg-primary-soft px-4 py-3"
    >
      <Landmark aria-hidden className="size-5 shrink-0 text-primary" />
      <p className="min-w-0 flex-1 text-sm">
        <span className="font-semibold">Đến lúc đối chiếu sao kê {monthName(due)}.</span>{" "}
        <span className="text-ink-muted">
          Tải sao kê từ ngân hàng rồi nhờ Claude so với sổ chi tiêu (kết nối trong Cài đặt → Kết nối Claude).
        </span>
      </p>
      <div className="flex gap-2">
        <Button size="sm" variant="ghost" onClick={() => setLater(true)}>
          Để sau
        </Button>
        <Button size="sm" onClick={done} disabled={busy} aria-busy={busy || undefined}>
          Đã đối chiếu
        </Button>
      </div>
    </aside>
  );
}
