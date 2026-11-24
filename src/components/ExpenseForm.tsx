import { useEffect, useRef, useState } from "react";
import * as api from "../lib/api";
import type { Category } from "../lib/api";
import { categoryHue, formatVnd, groupDigits, parseDigits, shortDate, todayKey } from "../lib/format";
import { openPicker, openPickerOnKey } from "../lib/picker";
import { LAST_CATEGORY_KEY, categoryAtShortcut, defaultCategoryId, scaleAmount } from "../lib/quick-entry";

function CalendarIcon() {
  return (
    <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden className="shrink-0 text-ink-muted">
      <rect x="3" y="5" width="18" height="16" rx="2" />
      <path d="M8 3v4M16 3v4M3 10h18" />
    </svg>
  );
}

function CheckIcon() {
  return (
    <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden className="shrink-0 text-accent">
      <path d="M5 12.5l4.5 4.5L19 7.5" />
    </svg>
  );
}

function Kbd({ children }: { children: React.ReactNode }) {
  return <kbd className="rounded border border-line px-1 font-sans">{children}</kbd>;
}

type Props = {
  categories: Category[];
  /** The day the calendar has selected; the form follows it. */
  spentOn: string;
  onSpentOnChange: (key: string) => void;
  onSubmit: (args: { amount: number; categoryId: number; spentOn: string; note: string }) => Promise<void>;
  /** Bumped by Ctrl+N and by the reminder — focuses the amount field. */
  focusTick: number;
};

const QUICK_AMOUNTS = [20_000, 50_000, 100_000, 200_000];

/** How long the "saved" line replaces the shortcut hint. */
const SAVED_MS = 3000;

export default function ExpenseForm({
  categories,
  spentOn,
  onSpentOnChange,
  onSubmit,
  focusTick,
}: Props) {
  const [amountText, setAmountText] = useState("");
  const [categoryId, setCategoryId] = useState<number | null>(null);
  const [note, setNote] = useState("");
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);
  /** Last-used category from the settings table; `undefined` until it has loaded. */
  const [remembered, setRemembered] = useState<number | null | undefined>(undefined);
  /** Shortcut badges show only while Alt is held, so the form stays clean. */
  const [altHeld, setAltHeld] = useState(false);
  const formRef = useRef<HTMLFormElement>(null);
  const amountRef = useRef<HTMLInputElement>(null);
  const chipRefs = useRef<(HTMLButtonElement | null)[]>([]);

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

  useEffect(() => {
    if (saved === null) return;
    const timer = window.setTimeout(() => setSaved(null), SAVED_MS);
    return () => window.clearTimeout(timer);
  }, [saved]);

  // Alt+1..9 picks a category from anywhere on this view; Esc clears the form, and
  // on an empty form puts the window away to the tray, like its X button.
  useEffect(() => {
    const dirty = amountText !== "" || note !== "" || error !== "";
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
        if (dirty) {
          setAmountText("");
          setNote("");
          setError("");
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
  }, [categories, amountText, note, error]);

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
      setError("Nhập số tiền lớn hơn 0.");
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
      await onSubmit({ amount, categoryId: category.id, spentOn, note });
      setAmountText("");
      setNote("");
      setError("");
      const day = spentOn === todayKey() ? "" : ` · ${shortDate(spentOn)}`;
      setSaved(`Đã lưu ${formatVnd(amount)} · ${category.icon} ${category.name}${day}`);
      // Remembering the category is a convenience; a failure must not block the save.
      api.setSetting(LAST_CATEGORY_KEY, String(category.id)).catch(() => {});
      amountRef.current?.focus();
    } catch (err) {
      setError(api.errorText(err));
    } finally {
      setSaving(false);
    }
  }

  const selectedIndex = categories.findIndex((c) => c.id === categoryId);

  return (
    <form ref={formRef} onSubmit={submit} className="rounded-2xl border border-line bg-surface p-4">
      <h3 className="text-sm font-semibold">Thêm khoản chi</h3>

      <div className="mt-3 flex items-baseline justify-between gap-2">
        <label htmlFor="amount" className="text-xs font-medium text-ink-muted">
          Số tiền
        </label>
        <span id="amount-hint" className="text-xs text-ink-muted">
          <Kbd>k</Kbd> nghìn · <Kbd>tr</Kbd> triệu
        </span>
      </div>
      <div className="relative mt-1">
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
          aria-describedby="amount-hint"
          className="money w-full rounded-xl border border-line bg-surface-2 py-2.5 pl-3 pr-9 text-right text-xl font-semibold tabular-nums outline-none transition-colors duration-200 focus:border-primary"
        />
        <span aria-hidden className="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 text-ink-muted">
          ₫
        </span>
      </div>
      {/* Pointer shortcuts only: the keyboard path is the k/tr suffix, and keeping
          these out of the tab order puts the category group one Tab away. */}
      <div className="mt-2 flex flex-wrap gap-1.5">
        {QUICK_AMOUNTS.map((q) => (
          <button
            key={q}
            type="button"
            tabIndex={-1}
            onClick={() => setAmountText(groupDigits(String(parseDigits(amountText) + q)))}
            className="cursor-pointer rounded-lg border border-line px-2 py-1 text-xs text-ink-muted transition-colors duration-200 hover:border-primary hover:text-ink"
          >
            +{q / 1000}k
          </button>
        ))}
      </div>

      <div className="mt-4 flex items-baseline justify-between gap-2">
        <p id="category-label" className="text-xs font-medium text-ink-muted">
          Loại chi tiêu
        </p>
        <span className="text-xs text-ink-muted">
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
              className={`relative flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-sm transition-colors duration-200 ${
                active ? "border-transparent font-medium text-on-primary" : "border-line text-ink hover:border-primary"
              }`}
              style={active ? { background: `hsl(${categoryHue(c.id)} 65% 42%)` } : undefined}
            >
              {shortcut && (
                <span
                  aria-hidden
                  className={`pointer-events-none absolute -left-1.5 -top-1.5 grid size-4 place-items-center rounded-full bg-ink text-[10px] font-semibold text-canvas transition-opacity duration-150 ${
                    altHeld ? "opacity-100" : "opacity-0"
                  }`}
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

      <div className="mt-4 grid grid-cols-2 gap-3">
        <div>
          <label htmlFor="spent-on" className="block text-xs font-medium text-ink-muted">
            Ngày
          </label>
          {/* A native date input renders its text in the webview's locale, which is
              not Vietnamese here (it shows 08/14/2026). Keep the native picker for
              the interaction but lay it transparently over a Vietnamese label, and
              open the picker explicitly - see lib/picker.ts. */}
          <div className="relative mt-1 rounded-xl border border-line bg-surface-2 transition-colors duration-200 focus-within:border-primary">
            <span aria-hidden className="flex items-center justify-between gap-2 px-3 py-2 text-sm">
              {shortDate(spentOn)}
              <CalendarIcon />
            </span>
            <input
              id="spent-on"
              type="date"
              value={spentOn}
              aria-label="Ngày chi"
              onChange={(e) => e.target.value && onSpentOnChange(e.target.value)}
              onClick={openPicker}
              onKeyDown={openPickerOnKey}
              className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
            />
          </div>
        </div>
        <div>
          <label htmlFor="note" className="block text-xs font-medium text-ink-muted">
            Ghi chú <span className="font-normal">(không bắt buộc)</span>
          </label>
          <input
            id="note"
            value={note}
            onChange={(e) => setNote(e.target.value)}
            maxLength={120}
            placeholder="cơm trưa…"
            className="mt-1 w-full rounded-xl border border-line bg-surface-2 px-3 py-2 text-sm outline-none transition-colors duration-200 focus:border-primary"
          />
        </div>
      </div>

      {error && (
        <p role="alert" className="mt-3 rounded-lg px-3 py-2 text-sm" style={{ background: "color-mix(in srgb, var(--danger) 14%, transparent)", color: "var(--danger)" }}>
          {error}
        </p>
      )}

      <button
        type="submit"
        disabled={saving}
        className="mt-4 w-full cursor-pointer rounded-xl bg-primary py-2.5 text-sm font-semibold text-on-primary transition-opacity duration-200 hover:opacity-90 disabled:cursor-wait disabled:opacity-60"
      >
        {saving ? "Đang lưu…" : "Lưu khoản chi"}
      </button>
      {/* The saved line takes the hint's place instead of pushing the button down. */}
      <div className="relative mt-2 h-5 text-center text-xs">
        <p
          aria-hidden={saved !== null}
          className={`absolute inset-0 text-ink-muted transition-opacity duration-150 ${saved ? "opacity-0" : "opacity-100"}`}
        >
          <Kbd>Enter</Kbd> lưu · <Kbd>Esc</Kbd> đóng · <Kbd>Ctrl+Alt+N</Kbd> mở từ mọi nơi
        </p>
        <p
          role="status"
          className={`absolute inset-0 flex items-center justify-center gap-1.5 truncate font-medium text-ink transition-opacity duration-200 ${saved ? "opacity-100" : "opacity-0"}`}
        >
          {saved && (
            <>
              <CheckIcon />
              {saved}
            </>
          )}
        </p>
      </div>
    </form>
  );
}
