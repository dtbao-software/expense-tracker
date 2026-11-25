import { useEffect, useRef, useState } from "react";
import { CircleAlert } from "lucide-react";
import * as api from "@/lib/api";
import type { User } from "@/lib/api";
import { firstMissing } from "@/lib/navigation";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { DownloadList, useDownloads } from "./Downloads";
import { Field } from "./Section";
import Footer from "./Footer";

/**
 * Sign-in. Visible labels and the standard autocomplete tokens so a password
 * manager fills the fields; paste is never blocked.
 *
 * - Web: the page is already on the server; the installers sit underneath because
 *   a first-time visitor often came here to get the desktop app. With none on the
 *   server that card is left out: a visitor cannot act on its absence.
 * - Desktop: the app also needs the server's address, prefilled from the last
 *   connection so signing in again only needs the account.
 *
 * Focus goes to the first empty field, on open and after a "missing" message, so
 * a first launch does not start below the empty server field.
 */
type Field = "server" | "username" | "password";

export default function Login({ onLoggedIn }: { onLoggedIn: (user: User) => void }) {
  const [serverUrl, setServerUrl] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  // The desktop app has no server address yet to ask.
  const downloads = useDownloads(!api.inDesktopApp);
  const [missing, setMissing] = useState<Field | null>(null);
  const refs = {
    server: useRef<HTMLInputElement>(null),
    username: useRef<HTMLInputElement>(null),
    password: useRef<HTMLInputElement>(null),
  };

  /** The first field still empty, in form order; the server only in the desktop app. */
  const firstEmpty = (server: string) =>
    firstMissing<Field>([
      ...(api.inDesktopApp ? ([["server", server.trim() !== ""]] as [Field, boolean][]) : []),
      ["username", username.trim() !== ""],
      ["password", password !== ""],
    ]);

  useEffect(() => {
    if (!api.inDesktopApp) return;
    api
      .connection()
      .then((c) => {
        setServerUrl(c.serverUrl);
        return c.serverUrl;
      })
      .catch(() => "")
      .then((server) => refs[server.trim() ? "username" : "server"].current?.focus());
    // Runs once on open; the refs are stable.
  }, []);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    const empty = firstEmpty(serverUrl);
    if (empty !== null) {
      setError(empty === "server" ? "Hãy nhập địa chỉ máy chủ." : "Hãy nhập tên tài khoản và mật khẩu.");
      setMissing(empty);
      refs[empty].current?.focus();
      return;
    }
    setMissing(null);
    setBusy(true);
    setError("");
    try {
      onLoggedIn(await api.login(username, password, serverUrl));
    } catch (err) {
      setError(api.errorText(err));
      setPassword("");
    } finally {
      setBusy(false);
    }
  }

  return (
    // The page scrolls inside itself: from 900px up the body never scrolls (the
    // desktop layout), and a short browser window must still reach the button.
    <main className="h-full overflow-y-auto">
      <div className="flex min-h-full flex-col items-center justify-center gap-4 px-4 py-10">
        <Card className="w-full max-w-sm">
          <CardHeader>
            <CardTitle className="font-display text-xl">Quản lý chi tiêu</CardTitle>
            <CardDescription>
              {api.inDesktopApp
                ? "Kết nối tới máy chủ chi tiêu của bạn."
                : "Đăng nhập để xem sổ chi tiêu của bạn."}
            </CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={submit} className="space-y-4" noValidate>
              {api.inDesktopApp && (
                <Field id="login-server" label="Địa chỉ máy chủ" hint="Ví dụ: https://chitieu.example.com">
                  <Input
                    id="login-server"
                    ref={refs.server}
                    name="server"
                    type="url"
                    inputMode="url"
                    autoComplete="url"
                    autoCapitalize="none"
                    spellCheck={false}
                    aria-describedby="login-server-hint"
                    aria-invalid={missing === "server" || undefined}
                    placeholder="https://"
                    value={serverUrl}
                    onChange={(e) => setServerUrl(e.target.value)}
                  />
                </Field>
              )}
              <Field id="login-username" label="Tên tài khoản">
                <Input
                  id="login-username"
                  ref={refs.username}
                  name="username"
                  autoComplete="username"
                  autoCapitalize="none"
                  spellCheck={false}
                  aria-invalid={missing === "username" || undefined}
                  // The desktop app focuses once it knows whether the server is filled.
                  autoFocus={!api.inDesktopApp}
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                />
              </Field>
              <Field id="login-password" label="Mật khẩu">
                <Input
                  id="login-password"
                  ref={refs.password}
                  name="password"
                  aria-invalid={missing === "password" || undefined}
                  type="password"
                  autoComplete="current-password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </Field>
              {/* A line always there, so a message never pushes the centred card up
                  under the pointer; only one longer than a line adds height. */}
              <p role="alert" className="flex min-h-5 items-center gap-1.5 text-sm font-medium text-danger">
                {error && (
                  <>
                    <CircleAlert className="size-4 shrink-0" />
                    {error}
                  </>
                )}
              </p>
              <Button type="submit" size="lg" disabled={busy} aria-busy={busy} className="w-full">
                {busy ? "Đang đăng nhập…" : "Đăng nhập"}
              </Button>
            </form>
            <p className="mt-3 text-xs text-ink-muted">
              Chưa có tài khoản hoặc quên mật khẩu? Hãy nhờ người quản trị máy chủ.
            </p>
          </CardContent>
        </Card>

        {!api.inDesktopApp && downloads.files !== null && downloads.files.length > 0 && (
          <Card className="w-full max-w-sm">
            <CardHeader>
              <CardTitle>Ứng dụng cho máy tính</CardTitle>
              <CardDescription>
                Nhập nhanh bằng Ctrl+Alt+N, nhắc khi chưa ghi khoản nào. Dùng chung tài khoản này.
              </CardDescription>
            </CardHeader>
            <CardContent>
              <DownloadList files={downloads.files} />
            </CardContent>
          </Card>
        )}

        <Footer />
      </div>
    </main>
  );
}
