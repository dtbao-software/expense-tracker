import { useEffect, useState } from "react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import * as api from "../lib/api";
import type { Category } from "../lib/api";
import { categoryHue } from "../lib/format";
import { openPicker, openPickerOnKey } from "../lib/picker";

function ClockIcon() {
  return (
    <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden className="shrink-0 text-ink-muted">
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </svg>
  );
}

type Props = {
  categories: Category[];
  /** Ask the app shell to reload categories after a change. */
  onCategoriesChanged: () => Promise<void>;
};

function Switch({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className="relative h-6 w-11 shrink-0 cursor-pointer rounded-full transition-colors duration-200"
      style={{ background: checked ? "var(--primary)" : "var(--surface-2)", border: "1px solid var(--border)" }}
    >
      <span
        className="absolute top-0.5 h-4.5 w-4.5 rounded-full bg-white transition-all duration-200"
        style={{ left: checked ? "1.5rem" : "0.15rem" }}
      />
    </button>
  );
}

function Card({ title, hint, children }: { title: string; hint?: string; children: React.ReactNode }) {
  return (
    <section className="rounded-2xl border border-line bg-surface p-4">
      <h3 className="text-sm font-semibold">{title}</h3>
      {hint && <p className="mt-1 text-xs text-ink-muted">{hint}</p>}
      <div className="mt-3">{children}</div>
    </section>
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
    <div className="min-h-0 flex-1 overflow-y-auto pr-1">
      {/* Above the cards, not below: at the bottom of a scrolling panel the
          message was clipped by the window edge exactly when it mattered. */}
      {(error || notice) && (
        <p
          role="status"
          className="mb-4 rounded-xl px-4 py-2.5 text-sm"
          style={
            error
              ? { background: "color-mix(in srgb, var(--danger) 14%, transparent)", color: "var(--danger)" }
              : { background: "color-mix(in srgb, var(--accent) 14%, transparent)", color: "var(--accent)" }
          }
        >
          {error || notice}
        </p>
      )}

      <div className="grid gap-4 lg:grid-cols-[1fr_360px]">
        <Card
          title="Loại chi tiêu"
          hint="Tự thêm, đổi tên hoặc xóa loại. Không xóa được loại đang có khoản chi."
        >
          <ul className="space-y-1.5">
            {categories.map((c) => (
              <li
                key={c.id}
                className="flex items-center gap-2.5 rounded-xl border border-line px-2.5 py-2"
              >
                {editing === c.id ? (
                  <>
                    <input
                      value={editIcon}
                      onChange={(e) => setEditIcon(e.target.value)}
                      maxLength={4}
                      aria-label="Biểu tượng"
                      className="w-12 rounded-lg border border-line bg-surface-2 px-2 py-1.5 text-center text-sm outline-none focus:border-primary"
                    />
                    <input
                      value={editName}
                      onChange={(e) => setEditName(e.target.value)}
                      aria-label="Tên loại chi tiêu"
                      className="min-w-0 flex-1 rounded-lg border border-line bg-surface-2 px-2.5 py-1.5 text-sm outline-none focus:border-primary"
                    />
                    <button
                      type="button"
                      onClick={() => saveEdit(c.id)}
                      className="cursor-pointer rounded-lg bg-primary px-2.5 py-1.5 text-xs font-medium text-on-primary"
                    >
                      Lưu
                    </button>
                    <button
                      type="button"
                      onClick={() => setEditing(null)}
                      className="cursor-pointer rounded-lg border border-line px-2.5 py-1.5 text-xs"
                    >
                      Hủy
                    </button>
                  </>
                ) : (
                  <>
                    <span
                      aria-hidden
                      className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg text-sm"
                      style={{ background: `hsl(${categoryHue(c.id)} 65% 42% / 0.18)` }}
                    >
                      {c.icon}
                    </span>
                    <span className="min-w-0 flex-1 truncate text-sm font-medium">{c.name}</span>
                    <button
                      type="button"
                      onClick={() => {
                        setEditing(c.id);
                        setEditName(c.name);
                        setEditIcon(c.icon);
                      }}
                      className="cursor-pointer rounded-lg border border-line px-2.5 py-1.5 text-xs transition-colors duration-200 hover:border-primary"
                    >
                      Sửa
                    </button>
                    <button
                      type="button"
                      onClick={() => removeCategory(c.id)}
                      className="cursor-pointer rounded-lg border border-line px-2.5 py-1.5 text-xs transition-colors duration-200 hover:border-[var(--danger)] hover:text-[var(--danger)]"
                    >
                      Xóa
                    </button>
                  </>
                )}
              </li>
            ))}
          </ul>

          <form onSubmit={addCategory} className="mt-3 flex gap-2">
            <input
              value={newIcon}
              onChange={(e) => setNewIcon(e.target.value)}
              maxLength={4}
              placeholder="☕"
              aria-label="Biểu tượng loại mới"
              className="w-12 rounded-lg border border-line bg-surface-2 px-2 py-2 text-center text-sm outline-none focus:border-primary"
            />
            <input
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="Tên loại chi tiêu mới"
              aria-label="Tên loại mới"
              className="min-w-0 flex-1 rounded-lg border border-line bg-surface-2 px-3 py-2 text-sm outline-none focus:border-primary"
            />
            <button
              type="submit"
              className="cursor-pointer rounded-lg bg-primary px-4 py-2 text-sm font-medium text-on-primary transition-opacity duration-200 hover:opacity-90"
            >
              Thêm
            </button>
          </form>
        </Card>

        <div className="space-y-4">
          <Card title="Nhắc nhở" hint="Tới giờ mà hôm đó chưa nhập khoản nào, ứng dụng sẽ nhắc và mở màn hình nhập.">
            <div className="flex items-center justify-between gap-3">
              <span className="text-sm">Bật nhắc nhở</span>
              <Switch checked={reminderOn} onChange={toggleReminder} label="Bật nhắc nhở" />
            </div>
            <label htmlFor="reminder-time" className="mt-3 block text-xs font-medium text-ink-muted">
              Giờ nhắc
            </label>
            {/* Same reason as the date field: a native time input renders in the
                webview locale and would show 8:00 PM instead of 20:00. Chromium
                only opens a time picker from its clock icon, which is invisible
                here, so the click has to call showPicker() itself. */}
            <div className="relative mt-1 rounded-xl border border-line bg-surface-2 transition-colors duration-200 focus-within:border-primary">
              <span aria-hidden className="flex items-center justify-between gap-2 px-3 py-2 text-sm">
                <span className="money">{reminderTime}</span>
                <ClockIcon />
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
          </Card>

          <Card title="Khởi động" hint="Ứng dụng chạy ẩn trong khay hệ thống để giữ nhắc nhở hoạt động.">
            <div className="flex items-center justify-between gap-3">
              <span className="text-sm">Khởi động cùng Windows</span>
              <Switch checked={autostart} onChange={toggleAutostart} label="Khởi động cùng Windows" />
            </div>
          </Card>

          <Card title="Dữ liệu" hint="Tệp dữ liệu nằm trong thư mục cài đặt ứng dụng; sao lưu bằng cách copy tệp này.">
            <p className="break-all rounded-lg bg-surface-2 px-3 py-2 text-xs">{dataPath || "…"}</p>
            <button
              type="button"
              onClick={() => revealItemInDir(dataPath).catch(report)}
              disabled={!dataPath}
              className="mt-2 w-full cursor-pointer rounded-lg border border-line py-2 text-sm transition-colors duration-200 hover:border-primary disabled:opacity-50"
            >
              Mở thư mục chứa dữ liệu
            </button>
          </Card>
        </div>
      </div>
    </div>
  );
}
