import { useEffect, useState } from "react";
import { Check, Copy } from "lucide-react";
import * as api from "@/lib/api";
import type { AccessToken } from "@/lib/api";
import { mcpAddCommand, mcpUrl } from "@/lib/mcp";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field, Section } from "./Section";

type Feedback = {
  announce: (message: string) => void;
  report: (e: unknown) => void;
};

/** How long a "Đã chép" tick stays on a copy button. */
const COPIED_MS = 1500;

/** `2026-12-10 08:15:00` -> `10/12/2026 08:15`. */
function shortTime(at: string) {
  const [d, t = ""] = at.split(" ");
  const [y, m, day] = d.split("-");
  return `${day}/${m}/${y} ${t.slice(0, 5)}`.trim();
}

/** A read-only line of text with a copy button beside it. */
function CopyLine({ label, value }: { label: string; value: string }) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const t = window.setTimeout(() => setCopied(false), COPIED_MS);
    return () => window.clearTimeout(t);
  }, [copied]);

  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      setCopied(true);
    } catch {
      // No clipboard permission: the text stays selectable in the field.
    }
  }

  return (
    <div className="space-y-1.5">
      <p className="text-xs font-medium text-ink-muted">{label}</p>
      <div className="flex items-start gap-2">
        <code className="money min-w-0 flex-1 rounded-xl bg-fill px-3 py-2 text-xs break-all select-all">
          {value}
        </code>
        <Button
          type="button"
          variant="secondary"
          size="sm"
          onClick={copy}
          aria-label={copied ? `Đã chép ${label.toLowerCase()}` : `Chép ${label.toLowerCase()}`}
        >
          {copied ? <Check /> : <Copy />}
          {copied ? "Đã chép" : "Chép"}
        </Button>
      </div>
    </div>
  );
}

/**
 * Personal access tokens for `/mcp`: lets Claude (Code or Desktop) read this
 * account's expense book and reconcile it with a bank statement.
 */
export function McpTokensSection({ announce, report }: Feedback) {
  const [tokens, setTokens] = useState<AccessToken[]>([]);
  const [label, setLabel] = useState("Claude");
  const [busy, setBusy] = useState(false);
  /** The token just created: its secret is shown this once. */
  const [created, setCreated] = useState<api.NewAccessToken | null>(null);
  /** The token whose "Thu hồi" was pressed once and waits for the second press. */
  const [confirming, setConfirming] = useState<number | null>(null);
  const [origin, setOrigin] = useState(api.inDesktopApp ? "" : window.location.origin);

  const reload = () => api.listAccessTokens().then(setTokens).catch(report);

  useEffect(() => {
    void reload();
    if (api.inDesktopApp) {
      api
        .connection()
        .then((c) => setOrigin(c.serverUrl))
        .catch(() => {});
    }
  }, []);

  async function create(e: React.FormEvent) {
    e.preventDefault();
    if (!label.trim()) return;
    setBusy(true);
    try {
      setCreated(await api.createAccessToken(label));
      await reload();
    } catch (err) {
      report(err);
    } finally {
      setBusy(false);
    }
  }

  async function revoke(token: AccessToken) {
    if (confirming !== token.id) {
      setConfirming(token.id);
      return;
    }
    try {
      await api.revokeAccessToken(token.id);
      setConfirming(null);
      if (created?.id === token.id) setCreated(null);
      announce(`Đã thu hồi token "${token.label}". Nơi nào đang dùng nó sẽ không truy cập được nữa.`);
      await reload();
    } catch (err) {
      report(err);
    }
  }

  return (
    <Section
      title="Kết nối Claude (MCP)"
      hint="Cho Claude đọc sổ chi tiêu để đối chiếu với sao kê ngân hàng và sửa giúp bạn. Token có toàn quyền với sổ của bạn; mọi thay đổi đều ghi vào nhật ký."
    >
      {created ? (
        <div className="space-y-3 rounded-2xl bg-fill/60 p-3" role="status">
          <p className="text-sm font-medium">
            Token "{created.label}" đã tạo. Chép ngay: token chỉ hiện một lần.
          </p>
          <CopyLine label="Token" value={created.token} />
          {origin && (
            <CopyLine label="Lệnh cho Claude Code" value={mcpAddCommand(origin, created.token)} />
          )}
          {origin && <p className="text-xs text-ink-muted">Địa chỉ MCP: {mcpUrl(origin)}</p>}
          <Button type="button" variant="secondary" size="sm" onClick={() => setCreated(null)}>
            Xong, đã chép
          </Button>
        </div>
      ) : (
        <form onSubmit={create} className="flex items-end gap-2">
          <div className="min-w-0 flex-1">
            <Field id="mcp-token-label" label="Tên token" hint="Để nhận ra nơi dùng nó, ví dụ: Claude trên laptop.">
              <Input
                id="mcp-token-label"
                autoComplete="off"
                maxLength={64}
                aria-describedby="mcp-token-label-hint"
                value={label}
                onChange={(e) => setLabel(e.target.value)}
              />
            </Field>
          </div>
          <Button type="submit" disabled={busy || !label.trim()} className="mb-5">
            {busy ? "Đang tạo…" : "Tạo token"}
          </Button>
        </form>
      )}

      {tokens.length > 0 && (
        <ul className="-mx-2 mt-4 border-t border-line pt-3">
          {tokens.map((t) => (
            <li key={t.id} className="flex items-center gap-2 rounded-xl px-2 py-1.5">
              <div className="min-w-0 flex-1">
                <p className="truncate text-sm font-medium">{t.label}</p>
                <p className="text-xs text-ink-muted">
                  Tạo {shortTime(t.createdAt)} ·{" "}
                  {t.lastUsedAt ? `dùng lần cuối ${shortTime(t.lastUsedAt)}` : "chưa dùng"}
                </p>
              </div>
              <Button
                type="button"
                variant={confirming === t.id ? "destructive" : "secondary"}
                size="xs"
                onClick={() => revoke(t)}
                onBlur={() => setConfirming((c) => (c === t.id ? null : c))}
              >
                {confirming === t.id ? "Bấm lần nữa để thu hồi" : "Thu hồi"}
              </Button>
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}
