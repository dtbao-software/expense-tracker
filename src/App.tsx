import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import * as api from "./lib/api";
import type { Category, MonthData } from "./lib/api";
import { addMonths, todayKey } from "./lib/format";
import Calendar from "./components/Calendar";
import DayDetail from "./components/DayDetail";
import ExpenseForm from "./components/ExpenseForm";
import Footer from "./components/Footer";
import MonthSummary from "./components/MonthSummary";
import Settings from "./components/Settings";

const EMPTY: MonthData = { expenses: [], dayTotals: {}, monthTotal: 0 };

type View = "calendar" | "settings";

function TopBar({ view, onView }: { view: View; onView: (v: View) => void }) {
  const tab = (id: View) =>
    `cursor-pointer rounded-lg px-3 py-1.5 text-sm transition-colors duration-200 ${
      view === id ? "bg-primary-soft font-medium text-primary" : "text-ink-muted hover:text-ink"
    }`;
  return (
    <div className="flex shrink-0 items-center justify-between">
      <h1 className="text-sm font-semibold tracking-tight">Quản lý chi tiêu</h1>
      <nav className="flex gap-1" aria-label="Điều hướng">
        <button type="button" className={tab("calendar")} onClick={() => onView("calendar")}>
          Lịch chi tiêu
        </button>
        <button type="button" className={tab("settings")} onClick={() => onView("settings")}>
          Cài đặt
        </button>
      </nav>
    </div>
  );
}

export default function App() {
  const now = new Date();
  const [year, setYear] = useState(now.getFullYear());
  const [month, setMonth] = useState(now.getMonth() + 1);
  const [selected, setSelected] = useState(todayKey());
  const [categories, setCategories] = useState<Category[]>([]);
  const [data, setData] = useState<MonthData>(EMPTY);
  const [previousTotal, setPreviousTotal] = useState(0);
  const [focusTick, setFocusTick] = useState(0);
  const [error, setError] = useState("");
  const [view, setView] = useState<View>("calendar");

  const reloadCategories = useCallback(async () => {
    setCategories(await api.listCategories());
  }, []);

  const reload = useCallback(async () => {
    try {
      const previous = addMonths(year, month, -1);
      const [current, before] = await Promise.all([
        api.listMonth(year, month),
        api.listMonth(previous.year, previous.month),
      ]);
      setData(current);
      setPreviousTotal(before.monthTotal);
      setError("");
    } catch (e) {
      setError(api.errorText(e));
    }
  }, [year, month]);

  useEffect(() => {
    void reload();
  }, [reload]);

  useEffect(() => {
    api.listCategories().then(setCategories).catch((e) => setError(api.errorText(e)));
  }, []);

  // The reminder asks for the input form two ways: an event for a window that is
  // already up, and a latched flag for a cold autostart where the listener would
  // otherwise have attached too late.
  useEffect(() => {
    const openInput = () => {
      setView("calendar");
      setSelected(todayKey());
      setFocusTick((t) => t + 1);
    };
    api.takePendingInput().then((pending) => pending && openInput()).catch(() => {});
    const stop = listen("open-input", openInput);
    return () => {
      void stop.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setView("calendar");
        setFocusTick((t) => t + 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  function shiftMonth(delta: number) {
    const next = addMonths(year, month, delta);
    setYear(next.year);
    setMonth(next.month);
  }

  function goToday() {
    const today = new Date();
    setYear(today.getFullYear());
    setMonth(today.getMonth() + 1);
    setSelected(todayKey());
  }

  /** Selecting a day in another month follows the calendar to that month. */
  function selectDay(key: string) {
    setSelected(key);
    const [y, m] = key.split("-").map(Number);
    if (y !== year || m !== month) {
      setYear(y);
      setMonth(m);
    }
  }

  async function saveExpense(args: {
    amount: number;
    categoryId: number;
    spentOn: string;
    note: string;
  }) {
    await api.addExpense(args);
    await reload();
  }

  async function removeExpense(id: number) {
    try {
      await api.deleteExpense(id);
      await reload();
    } catch (e) {
      setError(api.errorText(e));
    }
  }

  const dayExpenses = data.expenses.filter((e) => e.spentOn === selected);
  const daysWithSpending = Object.keys(data.dayTotals).length;

  return (
    <div className="flex h-full flex-col gap-4 p-5">
      <TopBar view={view} onView={setView} />

      {error && (
        <p
          role="alert"
          className="rounded-xl px-4 py-2.5 text-sm"
          style={{ background: "color-mix(in srgb, var(--danger) 14%, transparent)", color: "var(--danger)" }}
        >
          {error}
        </p>
      )}

      {view === "settings" ? (
        <Settings categories={categories} onCategoriesChanged={reloadCategories} />
      ) : (
        <>
          <MonthSummary
            year={year}
            month={month}
            monthTotal={data.monthTotal}
            previousTotal={previousTotal}
            daysWithSpending={daysWithSpending}
            onShift={shiftMonth}
            onToday={goToday}
          />

          <main className="grid min-h-0 flex-1 gap-4 lg:grid-cols-[1fr_360px]">
            <div className="min-h-0 rounded-2xl border border-line bg-surface p-4">
              <Calendar
                year={year}
                month={month}
                dayTotals={data.dayTotals}
                selected={selected}
                onSelect={selectDay}
              />
            </div>

            <aside className="grid min-h-0 grid-rows-[auto_minmax(0,1fr)] gap-4">
              <ExpenseForm
                categories={categories}
                spentOn={selected}
                onSpentOnChange={selectDay}
                onSubmit={saveExpense}
                focusTick={focusTick}
              />
              <DayDetail dateKey={selected} expenses={dayExpenses} onDelete={removeExpense} />
            </aside>
          </main>
        </>
      )}

      <Footer />
    </div>
  );
}
