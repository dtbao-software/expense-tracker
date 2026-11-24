import { useEffect, useState } from "react";
import { CircleAlert, CircleCheck, Clock, FolderOpen } from "lucide-react";
import * as api from "@/lib/api";
import type { Category } from "@/lib/api";
import { categoryHue } from "@/lib/format";
import { openPicker, openPickerOnKey } from "@/lib/picker";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import Footer from "./Footer";

type Props = {
  categories: Category[];
  /** Ask the app shell to reload categories after a change. */
  onCategoriesChanged: () => Promise<void>;
};

function Section({ title, hint, children }: { title: string; hint?: string; children: React.ReactNode }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>{title}</CardTitle>
        {hint && <CardDescription>{hint}</CardDescription>}
      </CardHeader>
      <CardContent>{children}</CardContent>
    </Card>
  );
}

/** A labelled switch row; the whole label toggles it. */
function SwitchRow({
  id,
  label,
  checked,
  onChange,
}: {
  id: string;
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <div className="flex items-center justify-between gap-3">
      <Label htmlFor={id} className="text-sm font-normal text-ink">
        {label}
      </Label>
      <Switch id={id} checked={checked} onCheckedChange={onChange} />
    </div>
  );
}

export default function Settings({ categories, onCategoriesChanged }: Props) {
  const [newName, setNewName] = useState("");
  const [newIcon, setNewIcon] = useState("");
  const [editing, setEditing] = useState<number | null>(null);
  const [editName, setEditName] = useState("");
  const [editIcon, setEditIcon] = useState("");
  const [reminderTime, setReminderTime] = useState("20:00");
  const [reminderOn, setReminderOn] = useState(true);
  const [autostart, setAutostart] = useState(false);
  const [dataPath, setDataPath] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        if (s.reminder_time) setReminderTime(s.reminder_time);
        setReminderOn(s.reminder_enabled !== "0");
      })
      .catch((e) => setError(api.errorText(e)));
    api.isAutostart().then(setAutostart).catch((e) => setError(api.errorText(e)));
    api.dataFilePath().then(setDataPath).catch((e) => setError(api.errorText(e)));
  }, []);

  function report(e: unknown) {
    setError(api.errorText(e));
    setNotice("");
  }

  function announce(message: string) {
    setNotice(message);
    setError("");
  }

  async function saveTime(value: string) {
    setReminderTime(value);
    try {
      await api.setSetting("reminder_time", value);
      // Let the new time fire today even if the old one already did.
      await api.setSetting("reminder_last_fired", "");
      announce(`Đã đặt giờ nhắc lúc ${value}.`);
    } catch (e) {
      report(e);
    }
  }

  async function toggleReminder(on: boolean) {
    setReminderOn(on);
    try {
      await api.setSetting("reminder_enabled", on ? "1" : "0");
      announce(on ? "Đã bật nhắc nhở." : "Đã tắt nhắc nhở.");
    } catch (e) {
      report(e);
    }
  }

  async function toggleAutostart(on: boolean) {
    try {
      await api.setAutostart(on);
      setAutostart(await api.isAutostart());
      announce(on ? "Ứng dụng sẽ khởi động cùng Windows." : "Đã tắt khởi động cùng Windows.");
    } catch (e) {
      report(e);
    }
  }

  async function addCategory(e: React.FormEvent) {
    e.preventDefault();
    if (!newName.trim()) {
      setError("Tên loại chi tiêu không được để trống.");
      return;
    }
    try {
      await api.addCategory(newName, newIcon);
      setNewName("");
      setNewIcon("");
      await onCategoriesChanged();
      announce("Đã thêm loại chi tiêu.");
    } catch (err) {
      report(err);
    }
  }

  async function saveEdit(id: number) {
    try {
      await api.updateCategory(id, editName, editIcon);
      setEditing(null);
      await onCategoriesChanged();
      announce("Đã cập nhật loại chi tiêu.");
    } catch (e) {
      report(e);
    }
  }

  async function removeCategory(id: number) {
    try {
      await api.deleteCategory(id);
      await onCategoriesChanged();
      announce("Đã xóa loại chi tiêu.");
    } catch (e) {
      report(e);
    }
  }

  return (
    <div className="scroll-fade min-h-0 flex-1 overflow-y-auto pr-1">
      {/* Above the cards, not below: at the bottom of a scrolling panel the
          message was clipped by the window edge exactly when it mattered. */}
      {(error || notice) && (
        <Alert variant={error ? "destructive" : "success"} className="mb-4">
          {error ? <CircleAlert /> : <CircleCheck />}
          <AlertDescription>{error || notice}</AlertDescription>
        </Alert>
      )}

      <div className="grid grid-cols-[minmax(0,1fr)_minmax(320px,380px)] items-start gap-4">
        <Section
          title="Loại chi tiêu"
          hint="Tự thêm, đổi tên hoặc xóa loại. Không xóa được loại đang có khoản chi."
        >
          <ul className="-mx-2">
            {categories.map((c) => (
              <li
                key={c.id}
                className="group flex items-center gap-2.5 rounded-xl px-2 py-1.5 transition-colors duration-200 hover:bg-fill"
              >
                {editing === c.id ? (
                  <>
                    <Input
                      value={editIcon}
                      onChange={(e) => setEditIcon(e.target.value)}
                      maxLength={4}
                      aria-label="Biểu tượng"
                      className="h-8 w-12 px-2 text-center"
                    />
                    <Input
                      value={editName}
                      onChange={(e) => setEditName(e.target.value)}
                      aria-label="Tên loại chi tiêu"
                      className="h-8 flex-1"
                    />
                    <Button size="xs" onClick={() => saveEdit(c.id)}>
                      Lưu
                    </Button>
                    <Button variant="secondary" size="xs" onClick={() => setEditing(null)}>
                      Hủy
                    </Button>
                  </>
                ) : (
                  <>
                    <span
                      aria-hidden
                      className="flex size-8 shrink-0 items-center justify-center rounded-lg text-sm"
                      style={{ background: `hsl(${categoryHue(c.id)} 65% 42% / 0.16)` }}
                    >
                      {c.icon}
                    </span>
                    <span className="min-w-0 flex-1 truncate text-sm font-medium">{c.name}</span>
                    <Button
                      variant="secondary"
                      size="xs"
                      onClick={() => {
                        setEditing(c.id);
                        setEditName(c.name);
                        setEditIcon(c.icon);
                      }}
                    >
                      Sửa
                    </Button>
                    <Button variant="destructive" size="xs" onClick={() => removeCategory(c.id)}>
                      Xóa
                    </Button>
                  </>
                )}
              </li>
            ))}
          </ul>

          <form onSubmit={addCategory} className="mt-3 flex gap-2">
            <Input
              value={newIcon}
              onChange={(e) => setNewIcon(e.target.value)}
              maxLength={4}
              placeholder="☕"
              aria-label="Biểu tượng loại mới"
              className="w-12 px-2 text-center"
            />
            <Input
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="Tên loại chi tiêu mới"
              aria-label="Tên loại mới"
              className="flex-1"
            />
            <Button type="submit">Thêm</Button>
          </form>
        </Section>

        <div className="space-y-4">
          <Section title="Nhắc nhở" hint="Tới giờ mà hôm đó chưa nhập khoản nào, ứng dụng sẽ nhắc và mở màn hình nhập.">
            <SwitchRow id="reminder-on" label="Bật nhắc nhở" checked={reminderOn} onChange={toggleReminder} />
            <Label htmlFor="reminder-time" className="mt-4 block">
              Giờ nhắc
            </Label>
            {/* Same reason as the date field: a native time input renders in the
                webview locale and would show 8:00 PM instead of 20:00. Chromium
                only opens a time picker from its clock icon, which is invisible
                here, so the click has to call showPicker() itself. The ring sits
                on the wrapper because the input itself is invisible. */}
            <div className="relative mt-1.5 h-9 rounded-xl bg-surface-2 transition-colors duration-200 focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-primary hover:bg-fill-strong">
              <span aria-hidden className="flex h-full items-center justify-between gap-2 px-3 text-sm">
                <span className="money">{reminderTime}</span>
                <Clock className="size-4 shrink-0 text-ink-muted" />
              </span>
              <input
                id="reminder-time"
                type="time"
                value={reminderTime}
                aria-label="Giờ nhắc"
                onChange={(e) => e.target.value && saveTime(e.target.value)}
                onClick={openPicker}
                onKeyDown={openPickerOnKey}
                className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
              />
            </div>
            <p className="mt-1.5 text-xs text-ink-muted">
              Bấm vào ô để chọn giờ, hoặc gõ trực tiếp theo dạng 24 giờ.
            </p>
          </Section>

          <Section title="Khởi động" hint="Ứng dụng chạy ẩn trong khay hệ thống để giữ nhắc nhở hoạt động.">
            <SwitchRow
              id="autostart"
              label="Khởi động cùng Windows"
              checked={autostart}
              onChange={toggleAutostart}
            />
          </Section>

          <Section title="Dữ liệu" hint="Tệp dữ liệu nằm trong thư mục cài đặt ứng dụng; sao lưu bằng cách copy tệp này.">
            <p className="rounded-xl bg-surface-2 px-3 py-2 text-xs break-all">{dataPath || "…"}</p>
            <Button
              variant="secondary"
              onClick={() => api.revealDataFile().catch(report)}
              disabled={!dataPath}
              className="mt-2 w-full"
            >
              <FolderOpen />
              Mở thư mục chứa dữ liệu
            </Button>
          </Section>
        </div>
      </div>

      <Footer />
    </div>
  );
}
