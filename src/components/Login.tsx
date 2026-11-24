import { useEffect, useState } from "react";
import { CircleAlert } from "lucide-react";
import * as api from "@/lib/api";
import type { User } from "@/lib/api";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import Downloads from "./Downloads";
import { Field } from "./Section";
import Footer from "./Footer";

/**
 * Sign-in. Visible labels and the standard autocomplete tokens so a password
 * manager fills the fields; paste is never blocked.
 *
 * - Web: the page is already on the server; the installers sit underneath because
 *   a first-time visitor often came here to get the desktop app.
 * - Desktop: the app also needs the server's address, prefilled from the last
 *   connection so signing in again only needs the account.
 */
export default function Login({ onLoggedIn }: { onLoggedIn: (user: User) => void }) {
  const [serverUrl, setServerUrl] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!api.inDesktopApp) return;
    api
      .connection()
      .then((c) => setServerUrl(c.serverUrl))
      .catch(() => {});
  }, []);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    if (api.inDesktopApp && !serverUrl.trim()) {
      setError("Hãy nhập địa chỉ máy chủ.");
      return;
    }
    if (!username.trim() || !password) {
      setError("Hãy nhập tên tài khoản và mật khẩu.");
      return;
    }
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
                    name="server"
                    type="url"
                    inputMode="url"
                    autoComplete="url"
                    autoCapitalize="none"
                    spellCheck={false}
                    aria-describedby="login-server-hint"
                    placeholder="https://"
                    value={serverUrl}
                    onChange={(e) => setServerUrl(e.target.value)}
                  />
                </Field>
              )}
              <Field id="login-username" label="Tên tài khoản">
                <Input
                  id="login-username"
                  name="username"
                  autoComplete="username"
                  autoCapitalize="none"
                  spellCheck={false}
                  // The desktop form usually has the server prefilled already.
                  autoFocus
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                />
              </Field>
              <Field id="login-password" label="Mật khẩu">
                <Input
                  id="login-password"
                  name="password"
                  type="password"
                  autoComplete="current-password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </Field>
              {error && (
                <Alert variant="destructive">
                  <CircleAlert />
                  <AlertDescription>{error}</AlertDescription>
                </Alert>
              )}
              <Button type="submit" size="lg" disabled={busy} className="w-full">
                {busy ? "Đang đăng nhập…" : "Đăng nhập"}
              </Button>
            </form>
            <p className="mt-3 text-xs text-ink-muted">
              Chưa có tài khoản hoặc quên mật khẩu? Hãy nhờ người quản trị máy chủ.
            </p>
          </CardContent>
        </Card>

        {!api.inDesktopApp && (
          <Card className="w-full max-w-sm">
            <CardHeader>
              <CardTitle>Ứng dụng cho máy tính</CardTitle>
              <CardDescription>
                Nhập nhanh bằng Ctrl+Alt+N, nhắc khi chưa ghi khoản nào. Dùng chung tài khoản này.
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Downloads />
            </CardContent>
          </Card>
        )}

        <Footer />
      </div>
    </main>
  );
}
