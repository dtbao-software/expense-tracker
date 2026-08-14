import { useEffect, useRef, useState } from "react";
import type { Category } from "../lib/api";
import { categoryHue, groupDigits, parseDigits, shortDate } from "../lib/format";
import { openPicker, openPickerOnKey } from "../lib/picker";

function CalendarIcon() {
  return (
    <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden className="shrink-0 text-ink-muted">
      <rect x="3" y="5" width="18" height="16" rx="2" />
      <path d="M8 3v4M16 3v4M3 10h18" />
    </svg>
  );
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
  const amountRef = useRef<HTMLInputElement>(null);

  // Default to the first category once they load, so saving never needs two clicks.
  useEffect(() => {
    if (categoryId === null && categories.length > 0) setCategoryId(categories[0].id);
  }, [categories, categoryId]);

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

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    const amount = parseDigits(amountText);
    if (amount <= 0) {
      setError("Nhập số tiền lớn hơn 0.");
      amountRef.current?.focus();
      return;
    }
    if (categoryId === null) {
      setError("Chọn một loại chi tiêu.");
      return;
    }
    setSaving(true);
    try {
      await onSubmit({ amount, categoryId, spentOn, note });
      setAmountText("");
      setNote("");
      setError("");
      amountRef.current?.focus();
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  }

  return (
    <form onSubmit={submit} className="rounded-2xl border border-line bg-surface p-4">
      <h3 className="text-sm font-semibold">Thêm khoản chi</h3>

      <label htmlFor="amount" className="mt-3 block text-xs font-medium text-ink-muted">
        Số tiền
      </label>
      <div className="relative mt-1">
        <input
          id="amount"
          ref={amountRef}
          value={amountText}
          onChange={(e) => setAmountText(groupDigits(e.target.value))}
          inputMode="numeric"
          autoComplete="off"
          placeholder="0"
          aria-describedby="amount-help"
          className="money w-full rounded-xl border border-line bg-surface-2 py-2.5 pl-3 pr-9 text-right text-xl font-semibold tabular-nums outline-none transition-colors duration-200 focus:border-primary"
        />
        <span aria-hidden className="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 text-ink-muted">
          ₫
        </span>
      </div>
      <div id="amount-help" className="mt-2 flex flex-wrap gap-1.5">
        {QUICK_AMOUNTS.map((q) => (
          <button
            key={q}
            type="button"
            onClick={() => setAmountText(groupDigits(String(parseDigits(amountText) + q)))}
            className="cursor-pointer rounded-lg border border-line px-2 py-1 text-xs text-ink-muted transition-colors duration-200 hover:border-primary hover:text-ink"
          >
            +{q / 1000}k
          </button>
        ))}
      </div>

      <p className="mt-4 text-xs font-medium text-ink-muted">Loại chi tiêu</p>
      <div className="mt-1.5 flex flex-wrap gap-1.5" role="radiogroup" aria-label="Loại chi tiêu">
        {categories.map((c) => {
          const active = c.id === categoryId;
          return (
            <button
              key={c.id}
              type="button"
              role="radio"
              aria-checked={active}
              onClick={() => setCategoryId(c.id)}
              className={`flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-sm transition-colors duration-200 ${
                active ? "border-transparent font-medium text-on-primary" : "border-line text-ink hover:border-primary"
              }`}
              style={active ? { background: `hsl(${categoryHue(c.id)} 65% 42%)` } : undefined}
            >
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
      <p className="mt-2 text-center text-xs text-ink-muted">
        Phím tắt: <kbd className="rounded border border-line px-1">Ctrl</kbd> +{" "}
        <kbd className="rounded border border-line px-1">N</kbd>
      </p>
    </form>
  );
}
