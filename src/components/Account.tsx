import { useEffect, useRef, useState } from "react";
import { LogOut } from "lucide-react";
import * as api from "@/lib/api";
import type { User } from "@/lib/api";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field, Section, SwitchRow } from "./Section";

/** Mirrors the server's minimum (expense-core `PASSWORD_MIN`), so the hint is honest. */
const PASSWORD_MIN = 8;

type Feedback = {
  /** Show a completion message in the Settings banner. */
  announce: (message: string) => void;
  /** Show an error in the Settings banner. */
  report: (e: unknown) => void;
};

/** Who is signed in, sign out, and change one's own password. */
export function AccountSection({
  user,
  onLoggedOut,
  announce,
  report,
}: { user: User; onLoggedOut: () => void } & Feedback) {
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [repeat, setRepeat] = useState("");
  const [busy, setBusy] = useState(false);
  /** Desktop only: which server this app is connected to. */
  const [serverUrl, setServerUrl] = useState("");

  useEffect(() => {
    if (!api.inDesktopApp) return;
    api
      .connection()
      .then((c) => setServerUrl(c.serverUrl))
      .catch(() => {});
  }, []);

  const tooShort = next !== "" && next.length < PASSWORD_MIN;
  const mismatch = repeat !== "" && repeat !== next;

  async function signOut() {
    try {
      await api.logout();
    } catch {
      // The session may already be gone; signing out locally is still right.
    }
    onLoggedOut();
  }

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    if (!current || !next || tooShort || mismatch || repeat !== next) return;
    setBusy(true);
    try {
      await api.changePassword(current, next);
      setCurrent("");
      setNext("");
      setRepeat("");
      announce("Đã đổi mật khẩu. Các thiết bị khác đã bị đăng xuất.");
    } catch (err) {
      report(err);
    } finally {
      setBusy(false);
    }
  }

  return (
    <Section title="Tài khoản">
      <div className="flex items-center justify-between gap-3">
        <p className="min-w-0 text-sm">
          Đang đăng nhập: <span className="font-semibold">{user.username}</span>
          {user.isAdmin && <Badge className="ml-2 align-middle">Quản trị</Badge>}
        </p>
        <Button variant="secondary" size="sm" onClick={signOut}>
          <LogOut />
          Đăng xuất
        </Button>
      </div>
      {serverUrl && (
        <p className="mt-2 truncate text-xs text-ink-muted" title={serverUrl}>
          Máy chủ: {serverUrl}
        </p>
      )}

      <form onSubmit={submit} className="mt-5 space-y-3">
        {/* Lets a password manager tie the new password to the right account. */}
        <input type="hidden" name="username" autoComplete="username" value={user.username} readOnly />
        <Field id="pw-current" label="Mật khẩu hiện tại">
          <Input
            id="pw-current"
            type="password"
            autoComplete="current-password"
            value={current}
            onChange={(e) => setCurrent(e.target.value)}
          />
        </Field>
        <Field
          id="pw-new"
          label="Mật khẩu mới"
          hint={`Ít nhất ${PASSWORD_MIN} ký tự.`}
          error={tooShort ? `Mật khẩu cần ít nhất ${PASSWORD_MIN} ký tự.` : undefined}
        >
          <Input
            id="pw-new"
            type="password"
            autoComplete="new-password"
            aria-invalid={tooShort || undefined}
            aria-describedby={tooShort ? "pw-new-error" : "pw-new-hint"}
            value={next}
            onChange={(e) => setNext(e.target.value)}
          />
        </Field>
        <Field
          id="pw-repeat"
          label="Nhập lại mật khẩu mới"
          error={mismatch ? "Hai mật khẩu chưa khớp." : undefined}
        >
          <Input
            id="pw-repeat"
            type="password"
            autoComplete="new-password"
            aria-invalid={mismatch || undefined}
            aria-describedby={mismatch ? "pw-repeat-error" : undefined}
            value={repeat}
            onChange={(e) => setRepeat(e.target.value)}
          />
        </Field>
        <Button
          type="submit"
          variant="secondary"
          disabled={busy || !current || !next || tooShort || repeat !== next}
          className="w-full"
        >
          {busy ? "Đang đổi…" : "Đổi mật khẩu"}
        </Button>
      </form>
    </Section>
  );
}

/** Administrators: list accounts, create one, set a new password for one. */
export function UsersSection({ self, announce, report }: { self: User } & Feedback) {
  const [users, setUsers] = useState<User[]>([]);
  const [name, setName] = useState("");
  const [password, setPassword] = useState("");
  const [admin, setAdmin] = useState(false);
  const [resetting, setResetting] = useState<number | null>(null);
  const [resetPassword, setResetPassword] = useState("");
  /** Each account's "Đặt lại mật khẩu" button, to hand the focus back on cancel. */
  const resetButtons = useRef(new Map<number, HTMLButtonElement>());
  const refocus = useRef<number | null>(null);

  useEffect(() => {
    if (resetting !== null || refocus.current === null) return;
    resetButtons.current.get(refocus.current)?.focus();
    refocus.current = null;
  }, [resetting]);

  function cancelReset(id: number) {
    refocus.current = id;
    setResetting(null);
    setResetPassword("");
  }

  const reload = () => api.listUsers().then(setUsers).catch(report);

  // Load once on mount; later reloads follow a create.
  useEffect(() => {
    void reload();
  }, []);

  async function create(e: React.FormEvent) {
    e.preventDefault();
    try {
      await api.createUser(name, password, admin);
      announce(`Đã tạo tài khoản "${name.trim()}".`);
      setName("");
      setPassword("");
      setAdmin(false);
      await reload();
    } catch (err) {
      report(err);
    }
  }

  async function saveReset(user: User) {
    try {
      await api.resetUserPassword(user.id, resetPassword);
      announce(`Đã đặt mật khẩu mới cho "${user.username}" và đăng xuất mọi thiết bị của tài khoản đó.`);
      setResetting(null);
      setResetPassword("");
    } catch (err) {
      report(err);
    }
  }

  return (
    <Section
      title="Người dùng"
      hint="Mỗi tài khoản có sổ chi tiêu riêng. Không có đăng ký tự do: tài khoản mới tạo ở đây."
    >
      <ul className="-mx-2">
        {users.map((u) => (
          <li key={u.id} className="flex flex-wrap items-center gap-2 rounded-xl px-2 py-1.5">
            <span className="min-w-0 flex-1 truncate text-sm font-medium">
              {u.username}
              {u.id === self.id && <span className="font-normal text-ink-muted"> (bạn)</span>}
            </span>
            {u.isAdmin && <Badge>Quản trị</Badge>}
            {resetting === u.id ? (
              <form
                className="flex w-full gap-2"
                onSubmit={(e) => {
                  e.preventDefault();
                  void saveReset(u);
                }}
                onKeyDown={(e) => {
                  if (e.key !== "Escape") return;
                  e.preventDefault();
                  cancelReset(u.id);
                }}
              >
                <Input
                  type="password"
                  autoComplete="new-password"
                  aria-label={`Mật khẩu mới cho ${u.username}`}
                  placeholder={`Mật khẩu mới (≥ ${PASSWORD_MIN} ký tự)`}
                  value={resetPassword}
                  onChange={(e) => setResetPassword(e.target.value)}
                  className="h-8 flex-1"
                  autoFocus
                />
                <Button type="submit" size="xs" disabled={resetPassword.length < PASSWORD_MIN}>
                  Lưu
                </Button>
                <Button
                  type="button"
                  variant="secondary"
                  size="xs"
                  onClick={() => cancelReset(u.id)}
                >
                  Hủy
                </Button>
              </form>
            ) : (
              <Button
                ref={(el) => {
                  if (el) resetButtons.current.set(u.id, el);
                  else resetButtons.current.delete(u.id);
                }}
                variant="secondary"
                size="xs"
                onClick={() => {
                  setResetting(u.id);
                  setResetPassword("");
                }}
              >
                Đặt lại mật khẩu
              </Button>
            )}
          </li>
        ))}
      </ul>

      <form onSubmit={create} className="mt-4 space-y-3 border-t border-line pt-4">
        <Field id="new-user-name" label="Tên tài khoản mới">
          <Input
            id="new-user-name"
            autoComplete="off"
            autoCapitalize="none"
            spellCheck={false}
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
        </Field>
        <Field id="new-user-password" label="Mật khẩu ban đầu" hint={`Ít nhất ${PASSWORD_MIN} ký tự.`}>
          <Input
            id="new-user-password"
            type="password"
            autoComplete="new-password"
            aria-describedby="new-user-password-hint"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
        </Field>
        <SwitchRow id="new-user-admin" label="Quyền quản trị" checked={admin} onChange={setAdmin} />
        <Button
          type="submit"
          disabled={!name.trim() || password.length < PASSWORD_MIN}
          className="w-full"
        >
          Tạo tài khoản
        </Button>
      </form>
    </Section>
  );
}
