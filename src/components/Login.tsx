import { useState } from "react";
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
 * Sign-in for the web app. Visible labels and the standard autocomplete tokens so
 * a password manager fills both fields; paste is never blocked. The installers sit
 * underneath because a first-time visitor often came here to get the desktop app.
 */
export default function Login({ onLoggedIn }: { onLoggedIn: (user: User) => void }) {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    if (!username.trim() || !password) {
      setError("Hãy nhập tên tài khoản và mật khẩu.");
      return;
    }
    setBusy(true);
    setError("");
    try {
      onLoggedIn(await api.login(username, password));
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
            <CardDescription>Đăng nhập để xem sổ chi tiêu của bạn.</CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={submit} className="space-y-4" noValidate>
              <Field id="login-username" label="Tên tài khoản">
                <Input
                  id="login-username"
                  name="username"
                  autoComplete="username"
                  autoCapitalize="none"
                  spellCheck={false}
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

        <Footer />
      </div>
    </main>
  );
}
