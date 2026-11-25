import { useEffect, useRef, useState } from "react";
import { Check, CircleAlert } from "lucide-react";
import * as api from "@/lib/api";
import type { Category, Expense, FrequentAmount } from "@/lib/api";
import { compactVnd, dayLabel, formatVnd, groupDigits, parseDigits, todayKey } from "@/lib/format";
import {
  LAST_CATEGORY_KEY,
  categoryAtShortcut,
  defaultCategoryId,
  formError,
  scaleAmount,
  usableSuggestions,
} from "@/lib/quick-entry";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import DatePicker from "@/components/DatePicker";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Kbd } from "@/components/ui/kbd";
import { Label } from "@/components/ui/label";

type Fields = { amount: number; categoryId: number; spentOn: string; note: string };

type Props = {
  categories: Category[];
  /** The day the calendar has selected; the form follows it. */
  spentOn: string;
  onSpentOnChange: (key: string) => void;
  onSubmit: (args: Fields) => Promise<void>;
  /** A saved expense to change instead of adding a new one; null to add. */
  editing: Expense | null;
  onUpdate: (id: number, args: Fields) => Promise<void>;
  /** Leaves edit mode without saving (Hủy, Esc). */
  onCancelEdit: () => void;
  /** Bumped by Ctrl+N and by the reminder — focuses the amount field. */
  focusTick: number;
};

const QUICK_AMOUNTS = [20_000, 50_000, 100_000, 200_000];

/** How long the "saved" line replaces the shortcut hint. */
const SAVED_MS = 3000;

/** The amount is the hero; long figures step down a size instead of clipping. */
function amountSize(text: string): string {
  if (text.length <= 11) return "text-[32px]";
  if (text.length <= 15) return "text-2xl";
  return "text-xl";
}

export default function ExpenseForm({
  categories,
  spentOn,
  onSpentOnChange,
  onSubmit,
  editing,
  onUpdate,
  onCancelEdit,
  focusTick,
}: Props) {
  const [amountText, setAmountText] = useState("");
  const [categoryId, setCategoryId] = useState<number | null>(null);
  const [note, setNote] = useState("");
  /** An error the server sent back; the missing-amount one is derived below. */
  const [error, setError] = useState("");
  /** A save was tried with no amount: the amount error shows until one is typed. */
  const [amountTried, setAmountTried] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);
  /** Last-used category from the settings table; `undefined` until it has loaded. */
  const [remembered, setRemembered] = useState<number | null | undefined>(undefined);
  /** Shortcut badges show only while Alt is held, so the form stays clean. */
  const [altHeld, setAltHeld] = useState(false);
  /** Amounts this account keeps logging; they replace the fixed quick-add chips. */
  const [frequent, setFrequent] = useState<FrequentAmount[]>([]);
  const formRef = useRef<HTMLFormElement>(null);
  const amountRef = useRef<HTMLInputElement>(null);
  const chipRefs = useRef<(HTMLButtonElement | null)[]>([]);

  /** Suggestions are a convenience: a failed read keeps the fixed chips. */
  function loadFrequent() {
    api.frequentAmounts().then(setFrequent).catch(() => {});
  }

  useEffect(loadFrequent, []);

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        const id = Number(s[LAST_CATEGORY_KEY]);
        setRemembered(Number.isInteger(id) && id > 0 ? id : null);
      })
      .catch(() => setRemembered(null));
  }, []);

  // Start on the category used last time, and recover when the selected one is
  // deleted in Settings, so saving never needs a category click.
  useEffect(() => {
    if (remembered === undefined) return;
    const next = defaultCategoryId(categories, categoryId, remembered);
    if (next !== categoryId) setCategoryId(next);
  }, [categories, categoryId, remembered]);

  // The caret lives in the amount field: on open, and whenever the day changes
  // (a calendar click or the date picker), so the next keystroke is the amount.
  useEffect(() => {
    amountRef.current?.focus({ preventScroll: true });
  }, [spentOn]);

  useEffect(() => {
    if (focusTick === 0) return;
    const el = amountRef.current;
    if (!el) return;
    el.focus();
    el.classList.remove("call-attention");
    // Restart the animation even when the ring is already on screen.
    void el.offsetWidth;
    el.classList.add("call-attention");
  }, [focusTick]);

  // Opening an expense fills the form with it; leaving the edit (Hủy, Esc, another
  // month) empties the form again, so its numbers are never saved as a new expense.
  const wasEditing = useRef(false);
  /**
   * Bumped when an expense opens, so its amount is selected and typing replaces
   * it. The select has to wait for the render that puts the amount in the field:
   * selecting in the same effect that sets it selects the old, empty text, and the
   * new keystrokes are then appended to the old amount.
   */
  const [selectTick, setSelectTick] = useState(0);
  useEffect(() => {
    if (selectTick === 0) return;
    const el = amountRef.current;
    el?.focus({ preventScroll: true });
    el?.select();
  }, [selectTick]);
  useEffect(() => {
    if (editing) {
      setAmountText(groupDigits(String(editing.amount)));
      setCategoryId(editing.categoryId);
      setNote(editing.note);
      setError("");
      setAmountTried(false);
      setSaved(null);
      setSelectTick((t) => t + 1);
    } else if (wasEditing.current) {
      setAmountText("");
      setNote("");
      setError("");
      setAmountTried(false);
    }
    wasEditing.current = editing !== null;
  }, [editing]);

  useEffect(() => {
    if (saved === null) return;
    const timer = window.setTimeout(() => setSaved(null), SAVED_MS);
    return () => window.clearTimeout(timer);
  }, [saved]);

  // Alt+1..9 picks a category from anywhere on this view; Esc leaves an edit, else
  // clears the form, and on an empty form puts the desktop window away to the tray,
  // like its X button (a browser tab has no tray, so there it stops at clearing).
  useEffect(() => {
    const dirty = amountText !== "" || note !== "" || error !== "" || amountTried;
    const onKeyDown = (e: KeyboardEvent) => {
      // Badges are for Alt alone: Ctrl+Alt+N (the global shortcut) must not flash them.
      if (e.key === "Alt") {
        setAltHeld(!e.ctrlKey && !e.metaKey);
        return;
      }
      if (e.key === "Control" || e.key === "Meta") setAltHeld(false);
      if (e.altKey && !e.ctrlKey && !e.metaKey) {
        const id = categoryAtShortcut(categories, e.key);
        if (id !== null) {
          e.preventDefault();
          setCategoryId(id);
        }
        return;
      }
      if (e.key === "Escape" && !e.defaultPrevented && !e.ctrlKey && !e.altKey && !e.metaKey) {
        e.preventDefault();
        if (editing) {
          onCancelEdit();
          amountRef.current?.focus();
        } else if (dirty) {
          setAmountText("");
          setNote("");
          setError("");
          setAmountTried(false);
          amountRef.current?.focus();
        } else {
          api.hideWindow().catch(() => {});
        }
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      if (e.key === "Alt" || !e.altKey) setAltHeld(false);
    };
    const onBlur = () => setAltHeld(false);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("blur", onBlur);
    };
  }, [categories, amountText, note, error, amountTried, editing, onCancelEdit]);

  /** `k` = nghìn, `t`/`m` = triệu: `50k` -> 50.000, `2tr` -> 2.000.000. */
  function onAmountKeyDown(e: React.KeyboardEvent<HTMLInputElement>) {
    if (e.ctrlKey || e.altKey || e.metaKey || e.key.length !== 1) return;
    const scaled = scaleAmount(parseDigits(amountText), e.key);
    if (scaled !== null) {
      e.preventDefault();
      setAmountText(groupDigits(String(scaled)));
    }
  }

  /** Radio-group keys: arrows move and select, Enter saves straight away. */
  function onChipsKeyDown(e: React.KeyboardEvent<HTMLDivElement>) {
    const count = categories.length;
    if (count === 0) return;
    const at = Math.max(0, categories.findIndex((c) => c.id === categoryId));
    let next: number;
    switch (e.key) {
      case "ArrowRight":
      case "ArrowDown":
        next = (at + 1) % count;
        break;
      case "ArrowLeft":
      case "ArrowUp":
        next = (at - 1 + count) % count;
        break;
      case "Home":
        next = 0;
        break;
      case "End":
        next = count - 1;
        break;
      case "Enter":
        e.preventDefault();
        formRef.current?.requestSubmit();
        return;
      default:
        return;
    }
    e.preventDefault();
    setCategoryId(categories[next].id);
    chipRefs.current[next]?.focus();
  }

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    const amount = parseDigits(amountText);
    if (amount <= 0) {
      setAmountTried(true);
      amountRef.current?.focus();
      return;
    }
    const category = categories.find((c) => c.id === categoryId);
    if (!category) {
      setError("Chọn một loại chi tiêu.");
      return;
    }
    setSaving(true);
    try {
      const fields = { amount, categoryId: category.id, spentOn, note };
      if (editing) await onUpdate(editing.id, fields);
      else await onSubmit(fields);
      setAmountText("");
      setNote("");
      setError("");
      setAmountTried(false);
      const today = todayKey();
      const day = spentOn === today ? "" : ` · ${dayLabel(spentOn, today)}`;
      const verb = editing ? "Đã sửa" : "Đã lưu";
      setSaved(`${verb} ${formatVnd(amount)} · ${category.icon} ${category.name}${day}`);
      // Remembering the category is a convenience; a failure must not block the save.
      // An edit is a correction, not a new choice, so it leaves the remembered one.
      if (!editing) api.setSetting(LAST_CATEGORY_KEY, String(category.id)).catch(() => {});
      // This save may have just made an amount frequent.
      loadFrequent();
      amountRef.current?.focus();
    } catch (err) {
      setError(api.errorText(err));
    } finally {
      setSaving(false);
    }
  }

  const selectedIndex = categories.findIndex((c) => c.id === categoryId);
  const shownError = formError({ amountTried, amount: parseDigits(amountText), other: error });
  const suggestions = usableSuggestions(frequent, categories);

  /** A suggestion fills the exact amount and its category; Enter then saves. */
  function applySuggestion(amount: number, id: number) {
    setAmountText(groupDigits(String(amount)));
    setCategoryId(id);
    setSaved(null);
    setError("");
    amountRef.current?.focus();
  }

  return (
    <Card>
      <form
        ref={formRef}
        onSubmit={submit}
        aria-label={editing ? "Sửa khoản chi" : "Thêm khoản chi"}
        className="flex flex-col"
      >
        <div className="flex items-baseline justify-between gap-2">
          {/* The mode sits in the label row, so entering it moves nothing. */}
          <Label htmlFor="amount">
            Số tiền
            {editing && <span className="ml-1 font-semibold text-primary">· Đang sửa khoản đã lưu</span>}
          </Label>
          <span id="amount-hint" className="flex items-center gap-1 text-xs text-ink-muted">
            <Kbd>k</Kbd> nghìn · <Kbd>tr</Kbd> triệu
          </span>
        </div>
        <div className="relative mt-1.5">
          <input
            id="amount"
            ref={amountRef}
            value={amountText}
            onChange={(e) => {
              setAmountText(groupDigits(e.target.value));
              setSaved(null);
            }}
            onKeyDown={onAmountKeyDown}
            inputMode="numeric"
            autoComplete="off"
            placeholder="0"
            aria-describedby={shownError ? "amount-hint form-error" : "amount-hint"}
            aria-invalid={(amountTried && parseDigits(amountText) <= 0) || undefined}
            className={cn(
              "money h-16 w-full rounded-2xl short:h-12 bg-surface-2 pr-11 pl-4 text-right font-display leading-none font-semibold tracking-[-0.02em] text-ink placeholder:text-ink-muted",
              amountSize(amountText),
            )}
          />
          <span
            aria-hidden
            className="pointer-events-none absolute top-1/2 right-4 -translate-y-1/2 font-display text-xl font-medium text-ink-muted"
          >
            ₫
          </span>
        </div>
        {/* Pointer shortcuts only: the keyboard path is the k/tr suffix, and keeping
            these out of the tab order puts the category group one Tab away. Once the
            account has amounts it keeps logging, those replace the fixed "+20k"
            chips: no "+" because they set the amount (and its category) instead of
            adding to it. */}
        <div className="mt-2 flex flex-wrap gap-1.5">
          {suggestions.length > 0
            ? suggestions.map((s) => (
                <Button
                  key={`${s.amount}-${s.categoryId}`}
                  variant="secondary"
                  size="xs"
                  tabIndex={-1}
                  aria-label={`Điền ${formatVnd(s.amount)} · ${s.category.name}`}
                  title={`${formatVnd(s.amount)} · ${s.category.name} — đã ghi ${s.count} lần trong 60 ngày`}
                  onClick={() => applySuggestion(s.amount, s.categoryId)}
                  className="money text-ink-muted hover:text-ink"
                >
                  {compactVnd(s.amount)}
                  <span aria-hidden>{s.category.icon}</span>
                </Button>
              ))
            : QUICK_AMOUNTS.map((q) => (
                <Button
                  key={q}
                  variant="secondary"
                  size="xs"
                  tabIndex={-1}
                  onClick={() => setAmountText(groupDigits(String(parseDigits(amountText) + q)))}
                  className="money text-ink-muted hover:text-ink"
                >
                  +{q / 1000}k
                </Button>
              ))}
        </div>

        <div className="mt-4 flex items-baseline justify-between gap-2 short:mt-3">
          <p id="category-label" className="text-xs font-medium text-ink-muted">
            Loại chi tiêu
          </p>
          {/* A touch screen has no Alt, Enter or Esc to press: keyboard hints hide there. */}
          <span className="flex items-center gap-1 text-xs text-ink-muted pointer-coarse:hidden">
            <Kbd>Alt</Kbd> + số
          </span>
        </div>
        <div
          className="mt-1.5 flex flex-wrap gap-1.5"
          role="radiogroup"
          aria-labelledby="category-label"
          onKeyDown={onChipsKeyDown}
        >
          {categories.map((c, i) => {
            const active = c.id === categoryId;
            const shortcut = i < 9 ? i + 1 : null;
            return (
              <button
                key={c.id}
                ref={(el) => {
                  chipRefs.current[i] = el;
                }}
                type="button"
                role="radio"
                aria-checked={active}
                aria-keyshortcuts={shortcut ? `Alt+${shortcut}` : undefined}
                tabIndex={active || (selectedIndex < 0 && i === 0) ? 0 : -1}
                onClick={() => setCategoryId(c.id)}
                className={cn(
                  "press relative flex h-8 cursor-pointer items-center pointer-coarse:h-11 gap-1.5 rounded-full px-3 text-sm select-none",
                  active ? "bg-primary font-medium text-on-primary" : "bg-fill text-ink hover:bg-fill-strong",
                )}
              >
                {shortcut && (
                  <span
                    aria-hidden
                    className={cn(
                      "pointer-events-none absolute -top-1.5 -left-1 grid size-4 place-items-center rounded-full bg-ink text-[10px] font-semibold text-canvas transition-opacity duration-150",
                      altHeld ? "opacity-100" : "opacity-0",
                    )}
                  >
                    {shortcut}
                  </span>
                )}
                <span aria-hidden>{c.icon}</span>
                {c.name}
              </button>
            );
          })}
        </div>

        <div className="mt-4 grid grid-cols-2 gap-3 short:mt-3">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="spent-on">Ngày</Label>
            <DatePicker id="spent-on" value={spentOn} onChange={onSpentOnChange} />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="note">
              Ghi chú <span className="font-normal">(không bắt buộc)</span>
            </Label>
            <Input
              id="note"
              value={note}
              onChange={(e) => setNote(e.target.value)}
              maxLength={120}
              placeholder="cơm trưa…"
            />
          </div>
        </div>

        {/* Edit mode splits the same row in two, so the form keeps its height. */}
        <div className="mt-4 flex gap-2 short:mt-3">
          <Button type="submit" size="lg" disabled={saving} aria-busy={saving} className="flex-1">
            {saving ? "Đang lưu…" : editing ? "Lưu thay đổi" : "Lưu khoản chi"}
          </Button>
          {editing && (
            <Button type="button" variant="secondary" size="lg" onClick={onCancelEdit}>
              Hủy
            </Button>
          )}
        </div>
        {/* The saved line and the error take the hint's place instead of pushing the
            button and the day list down. The hint lifts out as the confirmation rises
            in, and back on clear. Only an error longer than one line adds height. */}
        <div className="relative mt-2 min-h-5 overflow-hidden text-center text-xs">
          <p
            aria-hidden={saved !== null || shownError !== ""}
            className={cn(
              "absolute inset-0 flex items-center justify-center gap-1 text-ink-muted transition-[opacity,translate] duration-440 ease-spring pointer-coarse:hidden",
              saved || shownError ? "-translate-y-2 opacity-0" : "translate-y-0 opacity-100",
            )}
          >
            {editing ? (
              <>
                <Kbd>Enter</Kbd> lưu thay đổi · <Kbd>Esc</Kbd> hủy sửa
              </>
            ) : api.inDesktopApp ? (
              <>
                <Kbd>Enter</Kbd> lưu · <Kbd>Esc</Kbd> đóng · <Kbd>Ctrl+Alt+N</Kbd> mở từ mọi nơi
              </>
            ) : (
              <>
                <Kbd>Enter</Kbd> lưu · <Kbd>Esc</Kbd> làm trống
              </>
            )}
          </p>
          <p
            role="status"
            className={cn(
              "absolute inset-0 flex items-center justify-center gap-1.5 truncate font-medium text-ink transition-[opacity,translate] duration-440 ease-spring",
              saved && !shownError ? "translate-y-0 opacity-100" : "translate-y-2 opacity-0",
            )}
          >
            {saved && !shownError && (
              <>
                <Check className="size-3.5 shrink-0 text-accent" strokeWidth={2.5} />
                {saved}
              </>
            )}
          </p>
          <p id="form-error" role="alert" className="flex min-h-5 items-center justify-center gap-1.5 font-medium text-danger">
            {shownError && (
              <>
                <CircleAlert className="size-3.5 shrink-0" strokeWidth={2.5} />
                {shownError}
              </>
            )}
          </p>
        </div>
      </form>
    </Card>
  );
}
