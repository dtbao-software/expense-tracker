import { useEffect, useState } from "react";
import * as api from "@/lib/api";
import type { AuditEntry } from "@/lib/api";
import { auditTime, auditWho } from "@/lib/format";
import { Button } from "@/components/ui/button";
import { Section } from "./Section";

/**
 * Administrators: every change on the server, newest first, administrators'
 * own included. Read-only by design: the server offers no way to edit or delete
 * a row, so this view has no controls besides loading older rows.
 */
export function AuditLogSection({ report }: { report: (e: unknown) => void }) {
  const [rows, setRows] = useState<AuditEntry[] | null>(null);
  /** False once a page came back short: nothing older remains. */
  const [more, setMore] = useState(false);
  const [loading, setLoading] = useState(false);

  async function load(before?: number) {
    setLoading(true);
    try {
      const page = await api.listAudit(before);
      setRows((current) => (before === undefined ? page : [...(current ?? []), ...page]));
      setMore(page.length === api.AUDIT_PAGE_SIZE);
    } catch (e) {
      report(e);
      setRows((current) => current ?? []);
    } finally {
      setLoading(false);
    }
  }

  // Load once on mount: Settings remounts each time it is opened, so the list
  // is fresh whenever an administrator comes to look.
  useEffect(() => {
    void load();
  }, []);

  return (
    <Section
      title="Nhật ký thay đổi"
      hint="Mọi thay đổi trên máy chủ, kể cả của quản trị viên. Không ai sửa hay xóa được nhật ký."
    >
      {rows === null ? (
        <p className="text-sm text-ink-muted">Đang tải…</p>
      ) : rows.length === 0 ? (
        <p className="text-sm text-ink-muted">Chưa có thay đổi nào.</p>
      ) : (
        <ol className="scroll-fade -mx-2 max-h-96 overflow-y-auto" aria-label="Các thay đổi, mới nhất trước">
          {rows.map((e) => (
            <li key={e.id} className="rounded-xl px-2 py-1.5">
              <p className="text-sm break-words">{e.summary}</p>
              <p className="mt-0.5 text-xs text-ink-muted">
                <time className="money" dateTime={e.at.replace(" ", "T")}>
                  {auditTime(e.at)}
                </time>
                {" · "}
                {auditWho(e)}
                {e.via === "cli" && " · dòng lệnh"}
                {e.via === "mcp" && " · trợ lý AI (MCP)"}
              </p>
            </li>
          ))}
        </ol>
      )}
      {more && rows && (
        <Button
          variant="secondary"
          size="sm"
          disabled={loading}
          onClick={() => void load(rows[rows.length - 1].id)}
          className="mt-3 w-full"
        >
          {loading ? "Đang tải…" : "Xem thêm"}
        </Button>
      )}
    </Section>
  );
}
