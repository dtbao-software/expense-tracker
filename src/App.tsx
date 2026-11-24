import { useCallback, useEffect, useState } from "react";
import { ChevronLeft, ChevronRight, CircleAlert } from "lucide-react";
import * as api from "@/lib/api";
import type { Category, MonthData } from "@/lib/api";
import { addMonths, monthLabel, todayKey } from "@/lib/format";
import Calendar from "@/components/Calendar";
import DayDetail from "@/components/DayDetail";
import ExpenseForm from "@/components/ExpenseForm";
import MonthSummary from "@/components/MonthSummary";
import Settings from "@/components/Settings";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

const EMPTY: MonthData = { expenses: [], dayTotals: {}, monthTotal: 0 };

type View = "calendar" | "settings";
const VIEWS: View[] = ["calendar", "settings"];

/** How long a just-saved row keeps its entrance class (longer than the animation). */
const JUST_ADDED_MS = 1600;

/** Month title with the Apple Calendar "‹ Hôm nay ›" cluster beside it. */
function MonthNav({
  year,
  month,
  onShift,
  onToday,
}: {
  year: number;
  month: number;
  onShift: (delta: -1 | 1) => void;
  onToday: () => void;
}) {
  return (
    <div className="flex items-center gap-3">
      <h1 className="min-w-44 font-display text-xl font-semibold">{monthLabel(year, month)}</h1>
      <div className="flex items-center gap-0.5">
        <Button variant="ghost" size="icon-sm" onClick={() => onShift(-1)} aria-label="Tháng trước">
          <ChevronLeft />
        </Button>
        <Button variant="secondary" size="sm" onClick={onToday}>
          Hôm nay
        </Button>
        <Button variant="ghost" size="icon-sm" onClick={() => onShift(1)} aria-label="Tháng sau">
          <ChevronRight />
        </Button>
      </div>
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
  /** Which way the calendar last moved, so the new month slides in from that side. */
  const [direction, setDirection] = useState<-1 | 0 | 1>(0);
  const [justAddedId, setJustAddedId] = useState<number | null>(null);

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

  /** Entering a view starts the calendar still: only a month change slides it. */
  function showView(next: View) {
    setView(next);
    setDirection(0);
  }

  // The reminder asks for the input form two ways: a message for a window that is
  // already up, and a latched flag for a cold autostart where the listener would
  // otherwise have attached too late.
  useEffect(() => {
    const openInput = () => {
      showView("calendar");
      setSelected(todayKey());
      setFocusTick((t) => t + 1);
    };
    api.takePendingInput().then((pending) => pending && openInput()).catch(() => {});
    return api.onOpenInput(openInput);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        showView("calendar");
        setFocusTick((t) => t + 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (justAddedId === null) return;
    const timer = window.setTimeout(() => setJustAddedId(null), JUST_ADDED_MS);
    return () => window.clearTimeout(timer);
  }, [justAddedId]);

  /** Moves the calendar to another month; the slide follows the direction of travel. */
  function goToMonth(y: number, m: number) {
    if (y === year && m === month) return;
    setDirection(y * 12 + m > year * 12 + month ? 1 : -1);
    setYear(y);
    setMonth(m);
  }

  function shiftMonth(delta: -1 | 1) {
    const next = addMonths(year, month, delta);
    goToMonth(next.year, next.month);
  }

  function goToday() {
    const today = new Date();
    goToMonth(today.getFullYear(), today.getMonth() + 1);
    setSelected(todayKey());
  }

  /** Selecting a day in another month follows the calendar to that month. */
  function selectDay(key: string) {
    setSelected(key);
    const [y, m] = key.split("-").map(Number);
    goToMonth(y, m);
  }

  async function saveExpense(args: {
    amount: number;
    categoryId: number;
    spentOn: string;
    note: string;
  }) {
    const id = await api.addExpense(args);
    await reload();
    setJustAddedId(id);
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
    <Tabs
      value={view}
      onValueChange={(v) => showView(v as View)}
      className="h-full gap-4 p-5"
    >
      {/* One header row: where you are on the left, where you can go on the right.
          The app name already sits in the window's title bar. */}
      <header className="flex h-9 shrink-0 items-center justify-between gap-4">
        {view === "calendar" ? (
          <MonthNav year={year} month={month} onShift={shiftMonth} onToday={goToday} />
        ) : (
          <h1 className="font-display text-xl font-semibold">Cài đặt</h1>
        )}
        <TabsList segment={VIEWS.indexOf(view)} segments={VIEWS.length} aria-label="Điều hướng">
          <TabsTrigger value="calendar">Lịch chi tiêu</TabsTrigger>
          <TabsTrigger value="settings">Cài đặt</TabsTrigger>
        </TabsList>
      </header>

      {error && (
        <Alert variant="destructive" className="shrink-0">
          <CircleAlert />
          <AlertDescription>{error}</AlertDescription>
        </Alert>
      )}

      {/* The window cannot get narrower than 960px (tauri.conf.json minWidth), so
          the two columns never need a stacked fallback. */}
      <TabsContent
        value="calendar"
        tabIndex={-1}
        className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(340px,380px)] gap-4"
      >
        <Card className="min-h-0 gap-4">
          <MonthSummary
            monthTotal={data.monthTotal}
            previousTotal={previousTotal}
            daysWithSpending={daysWithSpending}
          />
          <Calendar
            year={year}
            month={month}
            dayTotals={data.dayTotals}
            selected={selected}
            onSelect={selectDay}
            direction={direction}
          />
        </Card>

        {/* The day list keeps at least 11rem; on a short window (minHeight 640) the
            whole column scrolls instead of crushing the list to nothing. The
            negative margin + padding pair keeps the cards' shadows unclipped. */}
        <aside className="-mx-4 -mt-1 -mb-4 grid min-h-0 grid-rows-[auto_minmax(11rem,1fr)] gap-4 overflow-y-auto px-4 pt-1 pb-4">
          <ExpenseForm
            categories={categories}
            spentOn={selected}
            onSpentOnChange={selectDay}
            onSubmit={saveExpense}
            focusTick={focusTick}
          />
          <DayDetail
            dateKey={selected}
            expenses={dayExpenses}
            onDelete={removeExpense}
            justAddedId={justAddedId}
          />
        </aside>
      </TabsContent>

      <TabsContent value="settings" tabIndex={-1} className="flex min-h-0 flex-1 flex-col">
        <Settings categories={categories} onCategoriesChanged={reloadCategories} />
      </TabsContent>
    </Tabs>
  );
}
