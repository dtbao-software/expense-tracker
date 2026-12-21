import { useEffect, useRef, useState } from "react";
import { CircleAlert, CircleCheck, Clock, X } from "lucide-react";
import * as api from "@/lib/api";
import type { Categories, Category, Kind, User } from "@/lib/api";
import { categoryHue } from "@/lib/format";
import { cn } from "@/lib/utils";
import { openPicker, openPickerOnKey } from "@/lib/picker";
import { DEFAULT_CATEGORY_ICON, categoryIcon } from "@/lib/quick-entry";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { AccountSection, UsersSection } from "./Account";
import { AuditLogSection } from "./AuditLog";
import { McpTokensSection } from "./McpTokens";
import { KEY_DAY, KEY_ENABLED, reminderDay } from "@/lib/statement-reminder";
import Downloads from "./Downloads";
import Footer from "./Footer";
import { Section, SwitchRow } from "./Section";
import SideSwitch from "./SideSwitch";
import UndoLine from "./UndoLine";

/** How long a completion message stays in the banner. */
const NOTICE_MS = 4000;

/** How long a deleted category can be brought back, as for a deleted expense. */
const UNDO_MS = 8000;

/** How long a restored row keeps its entrance class (longer than the animation). */
const RESTORED_MS = 1600;

/** A category deleted a moment ago, while it can still be brought back. */
type RemovedCategory = { category: Category; index: number; viaKeyboard: boolean };

/** What the category card says on each side. */
const SIDE: Record<Kind, { category: string; record: string; name: string; other: Kind }> = {
  expense: { category: "loại chi tiêu", record: "khoản chi", name: "Chi", other: "income" },
  income: { category: "loại thu", record: "khoản thu", name: "Thu", other: "expense" },
};

/** "Windows" on Windows; the desktop app also ships for Linux. */
const SYSTEM_NAME = /Windows/i.test(navigator.userAgent) ? "Windows" : "máy tính";

type Props = {
  categories: Categories;
  /** Ask the app shell to reload categories, and the month they label, after a change. */
  onCategoriesChanged: () => Promise<void>;
  /** The signed-in account. */
  user: User;
  onLoggedOut: () => void;
};

export default function Settings({ categories: allCategories, onCategoriesChanged, user, onLoggedOut }: Props) {
  /** The side whose categories are listed; a new one is added to it. */
  const [kind, setKind] = useState<Kind>("expense");
  const categories = allCategories[kind];
  const side = SIDE[kind];
  const [newName, setNewName] = useState("");
  const [newIcon, setNewIcon] = useState("");
  const [editing, setEditing] = useState<number | null>(null);
  const [editName, setEditName] = useState("");
  const [editIcon, setEditIcon] = useState("");
  const [reminderTime, setReminderTime] = useState("20:00");
  const [reminderOn, setReminderOn] = useState(true);
  const [autostart, setAutostart] = useState(false);
  const [statementOn, setStatementOn] = useState(true);
  const [statementDay, setStatementDay] = useState("1");
  /** The day the server holds, so leaving the field unchanged saves nothing. */
  const savedStatementDay = useRef("1");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [removed, setRemoved] = useState<RemovedCategory | null>(null);
  /** The pointer or the focus is on the undo line: its countdown waits. */
  const [undoHeld, setUndoHeld] = useState(false);
  const [restoring, setRestoring] = useState(false);
  /** The category brought back a moment ago; its row (at the end) flashes once. */
  const [restoredId, setRestoredId] = useState<number | null>(null);
  /** Each row's "Sửa" button, so closing its editor hands the focus back to it. */
  const editButtons = useRef(new Map<number, HTMLButtonElement>());
  /** The row whose editor just closed; its "Sửa" button takes the focus. */
  const refocus = useRef<number | null>(null);

  // A completion message confirms and then gets out of the way; an error stays
  // until the next action, since it may need reading twice.
  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(() => setNotice(""), NOTICE_MS);
    return () => window.clearTimeout(timer);
  }, [notice]);

  useEffect(() => {
    if (removed === null || undoHeld) return;
    const timer = window.setTimeout(() => setRemoved(null), UNDO_MS);
    return () => window.clearTimeout(timer);
  }, [removed, undoHeld]);

  // A new delete (or none) starts with a fresh, running countdown.
  useEffect(() => setUndoHeld(false), [removed]);

  useEffect(() => {
    if (restoredId === null) return;
    const timer = window.setTimeout(() => setRestoredId(null), RESTORED_MS);
    return () => window.clearTimeout(timer);
  }, [restoredId]);

  useEffect(() => {
    if (editing !== null || refocus.current === null) return;
    editButtons.current.get(refocus.current)?.focus();
    refocus.current = null;
  }, [editing]);


  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        if (s.reminder_time) setReminderTime(s.reminder_time);
        setReminderOn(s.reminder_enabled !== "0");
        setStatementOn(s[KEY_ENABLED] !== "0");
        setStatementDay(String(reminderDay(s)));
        savedStatementDay.current = String(reminderDay(s));
      })
      .catch((e) => setError(api.errorText(e)));
    // Tray and autostart exist only in the desktop app.
    if (!api.inDesktopApp) return;
    api.isAutostart().then(setAutostart).catch((e) => setError(api.errorText(e)));
  }, []);

  function report(e: unknown) {
    setError(api.errorText(e));
    setNotice("");
  }

  function announce(message: string) {
    setNotice(message);
    setError("");
  }

  // Both reminder controls move at once, then go back if the server refuses, so
  // they never show a state that was not saved.
  async function saveTime(value: string) {
    const before = reminderTime;
    setReminderTime(value);
    try {
      await api.setSetting("reminder_time", value);
    } catch (e) {
      setReminderTime(before);
      report(e);
      return;
    }
    try {
      // Let the new time fire today even if the old one already did. The marker is
      // this machine's, kept by the desktop app beside its server connection.
      await api.resetReminderToday();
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
      setReminderOn(!on);
      report(e);
    }
  }

  async function toggleStatement(on: boolean) {
    setStatementOn(on);
    try {
      await api.setSetting(KEY_ENABLED, on ? "1" : "0");
      announce(on ? "Đã bật nhắc đối chiếu sao kê." : "Đã tắt nhắc đối chiếu sao kê.");
    } catch (e) {
      setStatementOn(!on);
      report(e);
    }
  }

  /** Saved when the field is left or Enter is pressed, clamped to 1-28. */
  async function saveStatementDay() {
    const day = String(reminderDay({ [KEY_DAY]: statementDay }));
    setStatementDay(day);
    if (day === savedStatementDay.current) return;
    try {
      await api.setSetting(KEY_DAY, day);
      savedStatementDay.current = day;
      announce(`Sẽ nhắc đối chiếu sao kê từ ngày ${day} hằng tháng.`);
    } catch (e) {
      report(e);
    }
  }

  async function toggleAutostart(on: boolean) {
    try {
      await api.setAutostart(on);
      setAutostart(await api.isAutostart());
      announce(on ? `Ứng dụng sẽ khởi động cùng ${SYSTEM_NAME}.` : `Đã tắt khởi động cùng ${SYSTEM_NAME}.`);
    } catch (e) {
      report(e);
    }
  }

  async function addCategory(e: React.FormEvent) {
    e.preventDefault();
    // "Thêm" is disabled while the name is blank; this only guards a stray Enter.
    if (!newName.trim()) return;
    try {
      await api.addCategory(newName, categoryIcon(newIcon), kind);
      setNewName("");
      setNewIcon("");
      await onCategoriesChanged();
      announce(`Đã thêm ${side.category}.`);
    } catch (err) {
      report(err);
    }
  }

  function closeEdit(id: number) {
    refocus.current = id;
    setEditing(null);
  }

  async function saveEdit(id: number) {
    try {
      await api.updateCategory(id, editName, categoryIcon(editIcon));
      closeEdit(id);
      await onCategoriesChanged();
      announce(`Đã cập nhật ${side.category}.`);
    } catch (e) {
      report(e);
    }
  }

  /**
   * Moves the category with everything logged in it to the other side, for pay that
   * was logged as an expense category. No dialog: nothing is lost, and the list
   * follows the category there, where the same button brings it back.
   */
  async function moveSide(c: Category) {
    const to = side.other;
    const name = editName.trim() || c.name;
    const icon = categoryIcon(editIcon);
    try {
      await api.updateCategory(c.id, name, icon, to);
      // Reloaded before the list switches: the row must be there to take the focus.
      await onCategoriesChanged();
      setKind(to);
      closeEdit(c.id);
      setRestoredId(c.id);
      announce(`Đã chuyển ${icon} ${name} và mọi khoản trong đó sang ${SIDE[to].name}.`);
    } catch (e) {
      report(e);
    }
  }

  /**
   * Deletes at once, with no dialog: the row turns into a line that can bring the
   * category back, the same height, so the next row's "Xóa" never slides under the
   * pointer. That line names what went, so no banner repeats it.
   */
  async function removeCategory(target: RemovedCategory) {
    try {
      await api.deleteCategory(target.category.id);
      setRemoved(target);
      // A stale error would mislead; a notice expires on its own, and dropping it
      // here would pull the list up under the pointer.
      setError("");
      await onCategoriesChanged();
    } catch (e) {
      report(e);
    }
  }

  /**
   * Only a category with no records can be deleted, so adding it again with the
   * same name and icon loses nothing; it comes back at the end of the list, where
   * its row flashes. No banner: one would push the whole list down under the
   * pointer that just pressed "Hoàn tác".
   */
  async function undoRemove() {
    if (removed === null) return;
    const { name, icon, kind: removedKind } = removed.category;
    setRestoring(true);
    try {
      const id = await api.addCategory(name, icon, removedKind);
      setRemoved(null);
      await onCategoriesChanged();
      setRestoredId(id);
    } catch (e) {
      report(e);
    } finally {
      setRestoring(false);
    }
  }

  const rows = categories.map((c, index) => (
    <li
      key={c.id}
      className={cn(
        "group flex items-center gap-2.5 rounded-xl px-2 py-1.5 transition-colors duration-200 hover:bg-fill",
        c.id === restoredId && "enter-row",
      )}
    >
      {editing === c.id ? (
        // A real form: Enter saves, Esc cancels, like any native editor.
        <form
          className="flex min-w-0 flex-1 flex-wrap items-center gap-2.5"
          onSubmit={(e) => {
            e.preventDefault();
            void saveEdit(c.id);
          }}
          onKeyDown={(e) => {
            if (e.key !== "Escape") return;
            e.preventDefault();
            closeEdit(c.id);
          }}
        >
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
            aria-label={`Tên ${side.category}`}
            className="h-8 min-w-24 flex-1"
            autoFocus
          />
          <Button type="submit" size="xs" disabled={!editName.trim()}>
            Lưu
          </Button>
          <Button variant="secondary" size="xs" onClick={() => closeEdit(c.id)}>
            Hủy
          </Button>
          <div className="flex basis-full flex-wrap items-center gap-x-2.5 gap-y-1 text-xs text-ink-muted">
            <Button variant="secondary" size="xs" onClick={() => void moveSide(c)}>
              Chuyển sang {SIDE[side.other].name}
            </Button>
            cùng mọi {side.record} đã ghi trong loại này
          </div>
        </form>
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
            ref={(el) => {
              if (el) editButtons.current.set(c.id, el);
              else editButtons.current.delete(c.id);
            }}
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
          <Button
            variant="destructive"
            size="xs"
            // detail 0: activated by Enter or Space rather than a pointer.
            onClick={(ev) => removeCategory({ category: c, index, viaKeyboard: ev.detail === 0 })}
            aria-label={`Xóa loại ${c.name}`}
            title="Xóa loại này (có thể hoàn tác)"
          >
            Xóa
          </Button>
        </>
      )}
    </li>
  ));
  if (removed && removed.category.kind === kind) {
    const c = removed.category;
    rows.splice(
      Math.min(removed.index, rows.length),
      0,
      <UndoLine
        key={`undo-${c.id}`}
        onUndo={undoRemove}
        onHold={setUndoHeld}
        autoFocus={removed.viaKeyboard}
        restoring={restoring}
      >
        Đã xóa loại {c.icon} {c.name}
      </UndoLine>,
    );
  }

  return (
    <div className="scroll-fade min-h-0 flex-1 overflow-y-auto pr-1">
      {/* Floats over the page instead of sitting above the cards: in the flow it
          pushed every card down under the pointer, and at the top of a long column
          it could be scrolled out of sight. A notice hides itself; an error stays
          until the next action or the close button. */}
      {(error || notice) && (
        <div className="fade-in fixed bottom-4 left-1/2 z-50 w-[min(30rem,calc(100%-2rem))] -translate-x-1/2 rounded-xl bg-surface shadow-raised ring-1 ring-line">
          <Alert variant={error ? "destructive" : "success"} className="items-center pr-1.5">
            {error ? <CircleAlert /> : <CircleCheck />}
            <AlertDescription className="flex-1">{error || notice}</AlertDescription>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label="Đóng thông báo"
              onClick={() => {
                setError("");
                setNotice("");
              }}
            >
              <X />
            </Button>
          </Alert>
        </div>
      )}

      {/* Two columns from 900px (the desktop window is never narrower); a phone
          browser gets one column. */}
      <div className="grid grid-cols-1 items-start gap-4 min-[900px]:grid-cols-[minmax(0,1fr)_minmax(320px,380px)]">
        <Section
          title={kind === "income" ? "Loại thu" : "Loại chi tiêu"}
          hint={`Tự thêm, đổi tên hoặc xóa loại. Không xóa được loại đang có ${side.record}.`}
        >
          <SideSwitch
            value={kind}
            onChange={(next) => {
              setEditing(null);
              setKind(next);
            }}
            label="Danh sách loại"
            className="mb-2"
          />
          <ul className="-mx-2">{rows}</ul>

          <form onSubmit={addCategory} className="mt-3 flex gap-2">
            <Input
              value={newIcon}
              onChange={(e) => setNewIcon(e.target.value)}
              maxLength={4}
              placeholder={DEFAULT_CATEGORY_ICON}
              aria-label="Biểu tượng loại mới"
              aria-describedby="new-icon-hint"
              title="Biểu tượng: gõ hoặc dán một emoji (Windows: phím Win + .)"
              className="w-12 px-2 text-center"
            />
            <Input
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder={`Tên ${side.category} mới`}
              aria-label="Tên loại mới"
              className="flex-1"
            />
            <Button type="submit" disabled={!newName.trim()}>
              Thêm
            </Button>
          </form>
          <p id="new-icon-hint" className="mt-1.5 text-xs text-ink-muted">
            Ô nhỏ bên trái là biểu tượng: gõ hoặc dán một emoji (Windows: phím Win + .). Để trống sẽ
            dùng {DEFAULT_CATEGORY_ICON}.
          </p>
        </Section>


        <div className="space-y-4">
          <AccountSection user={user} onLoggedOut={onLoggedOut} announce={announce} report={report} />
          <McpTokensSection announce={announce} report={report} />
          <Section
            title="Đối chiếu sao kê"
            hint="Mỗi tháng, từ ngày chọn dưới đây, ứng dụng nhắc tải sao kê tháng trước từ ngân hàng để so với sổ chi tiêu."
          >
            <SwitchRow
              id="statement-on"
              label="Nhắc đối chiếu hằng tháng"
              checked={statementOn}
              onChange={toggleStatement}
            />
            <form
              className="mt-4 flex items-center justify-between gap-3"
              onSubmit={(e) => {
                e.preventDefault();
                void saveStatementDay();
              }}
            >
              <Label htmlFor="statement-day" className="text-sm font-normal text-ink">
                Nhắc từ ngày (1–28)
              </Label>
              <Input
                id="statement-day"
                type="number"
                inputMode="numeric"
                min={1}
                max={28}
                disabled={!statementOn}
                value={statementDay}
                onChange={(e) => setStatementDay(e.target.value)}
                onBlur={() => void saveStatementDay()}
                className="money w-20 text-right"
              />
            </form>
          </Section>
          {user.isAdmin && <UsersSection self={user} announce={announce} report={report} />}
          {user.isAdmin && <AuditLogSection report={report} />}
          {!api.inDesktopApp && (
            <Section title="Tải ứng dụng" hint="Bản cho máy tính: nhập nhanh bằng Ctrl+Alt+N và nhắc khi chưa ghi khoản nào.">
              <Downloads isAdmin={user.isAdmin} />
            </Section>
          )}
          {api.inDesktopApp && (
            <>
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
                  label={`Khởi động cùng ${SYSTEM_NAME}`}
                  checked={autostart}
                  onChange={toggleAutostart}
                />
              </Section>

            </>
          )}
        </div>
      </div>

      <Footer />
    </div>
  );
}
