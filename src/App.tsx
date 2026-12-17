import { useCallback, useEffect, useState } from "react";
import { ChevronLeft, ChevronRight, CircleAlert } from "lucide-react";
import * as api from "@/lib/api";
import type { Categories, Expense, Kind, MonthData, User } from "@/lib/api";
import { addMonths, monthLabel, todayKey } from "@/lib/format";
import { hashForView, selectionForMonth, viewFromHash, type View } from "@/lib/navigation";
import Calendar from "@/components/Calendar";
import DayDetail, { type Removed } from "@/components/DayDetail";
import ExpenseForm from "@/components/ExpenseForm";
import Login from "@/components/Login";
import MonthSummary from "@/components/MonthSummary";
import Settings from "@/components/Settings";
import MonthCompare from "@/components/MonthCompare";
import StatementBanner from "@/components/StatementBanner";
import StatsView from "@/components/StatsView";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

const EMPTY: MonthData = {
  expenses: [],
  dayTotals: {},
  monthTotal: 0,
  incomes: [],
  incomeDayTotals: {},
  incomeTotal: 0,
};

const VIEWS: View[] = ["calendar", "stats", "settings"];

/** What the browser tab says for each view besides the calendar. */
const VIEW_TITLE: Partial<Record<View, string>> = { stats: "Thống kê", settings: "Cài đặt" };

/** The page title in index.html; a view prefixes its own name to it. */
const APP_TITLE = "Expense Tracker";

/** The page's address without a view hash. */
const baseUrl = () => window.location.pathname + window.location.search;

/** How long a just-saved row keeps its entrance class (longer than the animation). */
const JUST_ADDED_MS = 1600;

/**
 * How long a deleted expense can be brought back once the pointer and the focus
 * are off the undo line; while either rests on it, the line stays.
 */
const UNDO_MS = 8000;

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

/**
 * Both apps sign in to the server first (the desktop app remembers its session
 * across restarts). A 401 from any call (session expired, password changed
 * elsewhere) returns to sign-in.
 */
export default function App() {
  const [user, setUser] = useState<User | null | undefined>(undefined);

  useEffect(() => {
    api
      .currentUser()
      .then(setUser)
      .catch(() => setUser(null));
    return api.onAuthRequired(() => setUser(null));
  }, []);

  // Signed out: drop the view hash, so the next sign-in starts on the calendar.
  useEffect(() => {
    if (user === null && window.location.hash) window.history.replaceState(null, "", baseUrl());
  }, [user]);

  // Checking the session: render nothing rather than flash the login form.
  if (user === undefined) return null;
  if (user === null) return <Login onLoggedIn={setUser} />;
  // Keyed by account, so a different user never sees the previous one's state.
  return <Shell key={user.id} user={user} onLoggedOut={() => setUser(null)} />;
}

function Shell({ user, onLoggedOut }: { user: User; onLoggedOut: () => void }) {
  const now = new Date();
  const [year, setYear] = useState(now.getFullYear());
  const [month, setMonth] = useState(now.getMonth() + 1);
  const [selected, setSelected] = useState(todayKey());
  const [categories, setCategories] = useState<Categories>({ expense: [], income: [] });
  const [data, setData] = useState<MonthData>(EMPTY);
  const [previousTotal, setPreviousTotal] = useState(0);
  /** The side the Stats tab shows; the chart and the comparison switch together. */
  const [statsSide, setStatsSide] = useState<Kind>("expense");
  const [focusTick, setFocusTick] = useState(0);
  const [error, setError] = useState("");
  const [view, setView] = useState<View>(() => viewFromHash(window.location.hash));
  /** Which way the calendar last moved, so the new month slides in from that side. */
  const [direction, setDirection] = useState<-1 | 0 | 1>(0);
  const [justAddedId, setJustAddedId] = useState<number | null>(null);
  const [removed, setRemoved] = useState<Removed | null>(null);
  /** The pointer or the focus is on the undo line: its countdown waits. */
  const [undoHeld, setUndoHeld] = useState(false);
  const [restoring, setRestoring] = useState(false);
  /** The saved expense open in the entry form; null while the form adds new ones. */
  const [editing, setEditing] = useState<Expense | null>(null);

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

  /** A renamed or moved category changes the month too: its records carry its name and side. */
  const reloadCategories = useCallback(async () => {
    const [next] = await Promise.all([api.listCategories(), reload()]);
    setCategories(next);
  }, [reload]);

  useEffect(() => {
    void reload();
  }, [reload]);

  useEffect(() => {
    api.listCategories().then(setCategories).catch((e) => setError(api.errorText(e)));
  }, []);

  // The same account is edited from other places (web, phone, another PC); coming
  // back to this window or tab picks up what changed there.
  useEffect(() => {
    const refresh = () => {
      if (document.visibilityState !== "visible") return;
      void reload();
      api.listCategories().then(setCategories).catch(() => {});
    };
    window.addEventListener("focus", refresh);
    document.addEventListener("visibilitychange", refresh);
    return () => {
      window.removeEventListener("focus", refresh);
      document.removeEventListener("visibilitychange", refresh);
    };
  }, [reload]);

  /**
   * Entering a view starts the calendar still: only a month change slides it.
   * Each view change is a history entry, so a browser's Back (or a phone's back
   * gesture) returns to the previous view instead of leaving the app.
   */
  function showView(next: View) {
    setView(next);
    setDirection(0);
    const hash = hashForView(next);
    if (window.location.hash !== hash) window.history.pushState(null, "", hash || baseUrl());
  }

  // The browser tab names the view, so a tab left on Settings reads as such.
  useEffect(() => {
    const name = VIEW_TITLE[view];
    document.title = name ? `${name} — ${APP_TITLE}` : APP_TITLE;
    return () => {
      document.title = APP_TITLE;
    };
  }, [view]);

  useEffect(() => {
    const onPop = () => {
      setView(viewFromHash(window.location.hash));
      setDirection(0);
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);

  // The reminder asks for the input form two ways: a message for a window that is
  // already up, and a latched flag for a cold autostart where the listener would
  // otherwise have attached too late.
  useEffect(() => {
    const openInput = () => {
      showView("calendar");
      setEditing(null);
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
        // Ctrl+N means a new expense: an open edit gives way to it.
        setEditing(null);
        setFocusTick((t) => t + 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (removed === null || undoHeld) return;
    const timer = window.setTimeout(() => setRemoved(null), UNDO_MS);
    return () => window.clearTimeout(timer);
  }, [removed, undoHeld]);

  // A new delete (or none) starts with a fresh, running countdown.
  useEffect(() => setUndoHeld(false), [removed]);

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

  /**
   * ‹ and › move the selection into the month they show (today, or the 1st), so
   * the day card and the entry form never stay on a day of another month. Browsing
   * months is not a way to move the expense being edited, so it stops the edit.
   */
  function shiftMonth(delta: -1 | 1) {
    const next = addMonths(year, month, delta);
    setEditing(null);
    goToMonth(next.year, next.month);
    setSelected(selectionForMonth(next.year, next.month, todayKey()));
  }

  function goToday() {
    const today = new Date();
    setEditing(null);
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

  /** Opens a saved expense in the entry form; its day is already the selected one. */
  function startEdit(expense: Expense) {
    setEditing(expense);
    setSelected(expense.spentOn);
  }

  async function updateExpense(
    id: number,
    args: { amount: number; categoryId: number; spentOn: string; note: string },
  ) {
    await api.updateExpense(id, args);
    setEditing(null);
    await reload();
    setJustAddedId(id);
  }

  async function removeExpense(target: Removed) {
    // Deleting the expense being edited ends the edit: there is nothing left to save.
    if (editing?.id === target.expense.id) setEditing(null);
    try {
      await api.deleteExpense(target.expense.id);
      setRemoved(target);
      await reload();
    } catch (e) {
      setError(api.errorText(e));
    }
  }

  /** Brings the deleted expense back as a new one with the same fields. */
  async function undoRemove() {
    if (removed === null) return;
    const { amount, categoryId, spentOn, note } = removed.expense;
    setRestoring(true);
    try {
      const id = await api.addExpense({ amount, categoryId, spentOn, note });
      setRemoved(null);
      await reload();
      setJustAddedId(id);
    } catch (e) {
      setError(api.errorText(e));
    } finally {
      setRestoring(false);
    }
  }

  // The deleted row leaves at once, even before the reload confirms it.
  // Both sides of the day in one list, newest first, the order each already has.
  const dayRecords = [...data.expenses, ...data.incomes]
    .filter((e) => e.spentOn === selected && e.id !== removed?.expense.id)
    .sort((a, b) => b.id - a.id);
  const daysWithSpending = Object.keys(data.dayTotals).length;

  return (
    <Tabs
      value={view}
      onValueChange={(v) => showView(v as View)}
      className="gap-4 p-4 min-[900px]:h-full min-[900px]:p-5"
    >
      {/* One header row: where you are on the left, where you can go on the right.
          The app name already sits in the window's title bar. */}
      <header className="flex min-h-9 shrink-0 flex-wrap items-center justify-between gap-x-4 gap-y-2">
        {view !== "settings" ? (
          <MonthNav year={year} month={month} onShift={shiftMonth} onToday={goToday} />
        ) : (
          <h1 className="font-display text-xl font-semibold">Cài đặt</h1>
        )}
        <TabsList segment={VIEWS.indexOf(view)} segments={VIEWS.length} aria-label="Điều hướng">
          <TabsTrigger value="calendar">Lịch chi tiêu</TabsTrigger>
          <TabsTrigger value="stats">Thống kê</TabsTrigger>
          <TabsTrigger value="settings">Cài đặt</TabsTrigger>
        </TabsList>
      </header>

      <StatementBanner refreshKey={view} />

      {error && (
        <Alert variant="destructive" className="shrink-0">
          <CircleAlert />
          <AlertDescription>{error}</AlertDescription>
        </Alert>
      )}

      {/* The desktop window cannot get narrower than 960px (tauri.conf.json
          minWidth), so it always gets two columns; a phone browser gets one, with
          the entry form first and the page scrolling as a whole. */}
      <TabsContent
        value="calendar"
        tabIndex={-1}
        className="grid grid-cols-1 gap-4 min-[900px]:min-h-0 min-[900px]:flex-1 min-[900px]:grid-cols-[minmax(0,1fr)_minmax(340px,380px)]"
      >
        <Card className="order-2 gap-4 min-[900px]:order-none min-[900px]:min-h-0">
          <MonthSummary
            monthTotal={data.monthTotal}
            incomeTotal={data.incomeTotal}
            previousTotal={previousTotal}
            daysWithSpending={daysWithSpending}
          />
          <Calendar
            year={year}
            month={month}
            dayTotals={data.dayTotals}
            incomeDayTotals={data.incomeDayTotals}
            selected={selected}
            onSelect={selectDay}
            direction={direction}
          />
        </Card>

        {/* The day list keeps at least 11rem (8rem on a short screen, where the form
            also tightens); below that the whole column scrolls instead of crushing
            the list to nothing. The
            negative margin + padding pair keeps the cards' shadows unclipped. */}
        <aside className="order-1 grid gap-4 min-[900px]:order-none min-[900px]:-mx-4 min-[900px]:-mt-1 min-[900px]:-mb-4 min-[900px]:min-h-0 min-[900px]:grid-rows-[auto_minmax(11rem,1fr)] short:grid-rows-[auto_minmax(8rem,1fr)] min-[900px]:overflow-y-auto min-[900px]:px-4 min-[900px]:pt-1 min-[900px]:pb-4">
          <ExpenseForm
            categories={categories}
            spentOn={selected}
            onSpentOnChange={selectDay}
            onSubmit={saveExpense}
            editing={editing}
            onUpdate={updateExpense}
            onCancelEdit={() => setEditing(null)}
            focusTick={focusTick}
          />
          <DayDetail
            dateKey={selected}
            records={dayRecords}
            onDelete={removeExpense}
            onEdit={startEdit}
            editingId={editing?.id ?? null}
            justAddedId={justAddedId}
            removed={removed}
            onUndoHold={setUndoHeld}
            onUndo={undoRemove}
            restoring={restoring}
          />
        </aside>
      </TabsContent>

      <TabsContent value="stats" tabIndex={-1} className="min-[900px]:min-h-0 min-[900px]:flex-1 min-[900px]:overflow-y-auto">
        <StatsView year={year} month={month} today={todayKey()} side={statsSide} onSideChange={setStatsSide}>
          <MonthCompare year={year} month={month} today={todayKey()} side={statsSide} />
        </StatsView>
      </TabsContent>

      <TabsContent value="settings" tabIndex={-1} className="flex flex-col min-[900px]:min-h-0 min-[900px]:flex-1">
        <Settings
          categories={categories}
          onCategoriesChanged={reloadCategories}
          user={user}
          onLoggedOut={onLoggedOut}
        />
      </TabsContent>
    </Tabs>
  );
}
