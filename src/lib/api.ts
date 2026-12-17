import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { NETWORK_ERROR, apiPath, errorFromResponse } from "./http";

/** Which side of the book: money out (Chi) or money in (Thu). A record is on the side of its category. */
export type Kind = "expense" | "income";

export type Category = {
  id: number;
  name: string;
  icon: string;
  sortOrder: number;
  kind: Kind;
};

/** The categories of each side, in display order. */
export type Categories = Record<Kind, Category[]>;

/** One record: an expense, or an income when its category is one. */
export type Expense = {
  id: number;
  amount: number;
  categoryId: number;
  categoryName: string;
  categoryIcon: string;
  spentOn: string;
  note: string;
  kind: Kind;
};

export type MonthData = {
  /** Spending only, like the two totals below. */
  expenses: Expense[];
  /** `"YYYY-MM-DD"` -> total spent that day. */
  dayTotals: Record<string, number>;
  monthTotal: number;
  incomes: Expense[];
  /** `"YYYY-MM-DD"` -> total received that day. */
  incomeDayTotals: Record<string, number>;
  incomeTotal: number;
};

export type User = {
  id: number;
  username: string;
  isAdmin: boolean;
};

export type DownloadEntry = { name: string; size: number };

/** An amount this account keeps logging in one category (server: `FrequentAmount`). */
export type FrequentAmount = { amount: number; categoryId: number; count: number };

/** Total of one day (`YYYY-MM-DD`) or one month (`YYYY-MM`). */
export type PeriodTotal = { period: string; total: number };

export type CategoryTotal = {
  categoryId: number;
  categoryName: string;
  categoryIcon: string;
  total: number;
};

/**
 * True inside the Tauri desktop app, false in a browser. Both talk to the same
 * server; desktop-only features (tray, autostart, the global shortcut, the
 * reminder) key off this.
 */
export const inDesktopApp = isTauri();

type Method = "GET" | "POST" | "PUT" | "DELETE";

// --- transport ----------------------------------------------------------------

const authListeners = new Set<() => void>();

/** Called whenever the server says the session is gone (401). */
export function onAuthRequired(handler: () => void): () => void {
  authListeners.add(handler);
  // The desktop app's Rust side reports a lost session (also from the reminder)
  // with an event rather than through a call this page made.
  const stop = inDesktopApp ? listen("auth-required", () => handler()) : null;
  return () => {
    authListeners.delete(handler);
    void stop?.then((unlisten) => unlisten());
  };
}

/**
 * Browser: `fetch` on the same origin; the session rides in the HttpOnly cookie the
 * server set at login, so page script never sees the token.
 */
async function http<T>(method: Method, path: string, body?: unknown, quietUnauthorized = false): Promise<T> {
  let res: Response;
  try {
    res = await fetch(path, {
      method,
      credentials: "same-origin",
      headers: body === undefined ? undefined : { "content-type": "application/json" },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw NETWORK_ERROR;
  }
  const text = await res.text();
  if (!res.ok) {
    if (res.status === 401 && !quietUnauthorized) authListeners.forEach((listener) => listener());
    throw errorFromResponse(res.status, text);
  }
  return (text ? JSON.parse(text) : undefined) as T;
}

/**
 * One call to the server's REST API. Desktop: the Rust side forwards it with the
 * stored bearer token (src-tauri/src/client.rs). Browser: `fetch`. Either way it
 * rejects with a plain Vietnamese string.
 */
function request<T>(method: Method, path: string, body?: unknown): Promise<T> {
  return inDesktopApp
    ? invoke<T>("api_request", { method, path, body: body ?? null })
    : http<T>(method, path, body);
}

// --- data ---------------------------------------------------------------------

export const listMonth = (year: number, month: number) =>
  request<MonthData>("GET", apiPath("months", year, month));

export const addExpense = async (args: {
  amount: number;
  categoryId: number;
  spentOn: string;
  note?: string;
}) => (await request<{ id: number }>("POST", apiPath("expenses"), args)).id;

/** Replaces every field of a saved expense. */
export const updateExpense = (
  id: number,
  args: { amount: number; categoryId: number; spentOn: string; note?: string },
) => request<void>("PUT", apiPath("expenses", id), args);

export const deleteExpense = (id: number) => request<void>("DELETE", apiPath("expenses", id));

/** Amounts logged at least 3 times in the last 60 days, most frequent first. */
export const frequentAmounts = () => request<FrequentAmount[]>("GET", apiPath("suggestions"));

/** A stats route of one side: spending keeps the routes it had before income existed. */
const statsPath = (kind: Kind, by: string, from: string, to: string) =>
  kind === "income" ? apiPath("stats", "income", by, from, to) : apiPath("stats", by, from, to);

/** One side's total per day over `from..=to` (`YYYY-MM-DD`, at most 366 days); empty days absent. */
export const dayTotals = (kind: Kind, from: string, to: string) =>
  request<PeriodTotal[]>("GET", statsPath(kind, "days", from, to));

/** One side's total per month over `from..=to`; empty months absent. */
export const monthTotals = (kind: Kind, from: string, to: string) =>
  request<PeriodTotal[]>("GET", statsPath(kind, "months", from, to));

/** One side's total per category over `from..=to`, largest first. */
export const categoryTotals = (kind: Kind, from: string, to: string) =>
  request<CategoryTotal[]>("GET", statsPath(kind, "categories", from, to));

/** The categories of both sides. */
export async function listCategories(): Promise<Categories> {
  const [expense, income] = await Promise.all([
    request<Category[]>("GET", apiPath("categories")),
    request<Category[]>("GET", apiPath("categories", "income")),
  ]);
  return { expense, income };
}

export const addCategory = async (name: string, icon: string, kind: Kind) =>
  (await request<{ id: number }>("POST", apiPath("categories"), { name, icon, kind })).id;

/** With `kind`, also puts the category, and every record in it, on that side. */
export const updateCategory = (id: number, name: string, icon: string, kind?: Kind) =>
  request<void>("PUT", apiPath("categories", id), { name, icon, kind });

export const deleteCategory = (id: number) => request<void>("DELETE", apiPath("categories", id));

export const getSettings = () => request<Record<string, string>>("GET", apiPath("settings"));

export const setSetting = (key: string, value: string) =>
  request<void>("PUT", apiPath("settings", key), { value });

// --- accounts -------------------------------------------------------------------

/** Where the desktop app connects; empty until the first sign-in. */
export type Connection = { serverUrl: string; user: User | null };

/**
 * Sign in. The desktop app also names the server (and remembers it); the web app
 * is already on it.
 */
export const login = async (username: string, password: string, serverUrl?: string) =>
  inDesktopApp
    ? invoke<User>("server_login", { serverUrl: serverUrl ?? "", username, password })
    : (await http<{ user: User }>("POST", apiPath("auth", "login"), { username, password }, true)).user;

export const logout = () =>
  inDesktopApp ? invoke<void>("server_logout") : http<void>("POST", apiPath("auth", "logout"), undefined, true);

/** The desktop app's stored server and session. */
export const connection = () => invoke<Connection>("connection_info");

/** The signed-in user, or null when there is no live session. */
export async function currentUser(): Promise<User | null> {
  if (inDesktopApp) return (await connection()).user;
  let res: Response;
  try {
    res = await fetch(apiPath("auth", "me"), { credentials: "same-origin" });
  } catch {
    throw NETWORK_ERROR;
  }
  if (res.status === 401) return null;
  const text = await res.text();
  if (!res.ok) throw errorFromResponse(res.status, text);
  return JSON.parse(text) as User;
}

export const changePassword = (current: string, next: string) =>
  request<void>("POST", apiPath("auth", "password"), { current, new: next });

export const listUsers = () => request<User[]>("GET", apiPath("admin", "users"));

export const createUser = async (username: string, password: string, isAdmin: boolean) =>
  (await request<{ id: number }>("POST", apiPath("admin", "users"), { username, password, isAdmin })).id;

export const resetUserPassword = (id: number, password: string) =>
  request<void>("POST", apiPath("admin", "users", id, "password"), { password });

/** A personal access token for `/mcp` (server: `AccessToken`); never the secret. */
export type AccessToken = {
  id: number;
  label: string;
  createdAt: string;
  lastUsedAt: string | null;
};

/** A token right after creation: the only time its secret is known. */
export type NewAccessToken = { id: number; label: string; token: string };

export const listAccessTokens = () => request<AccessToken[]>("GET", apiPath("account", "tokens"));

export const createAccessToken = (label: string) =>
  request<NewAccessToken>("POST", apiPath("account", "tokens"), { label });

export const revokeAccessToken = (id: number) =>
  request<void>("DELETE", apiPath("account", "tokens", id));

/** One change-log row (server: `AuditEntry`). */
export type AuditEntry = {
  id: number;
  /** Server local time, `YYYY-MM-DD HH:MM:SS`. */
  at: string;
  actorName: string;
  ownerName: string | null;
  action: string;
  summary: string;
  via: "api" | "cli" | "mcp";
};

/** Rows per page of the change log (server: `audit::PAGE_SIZE`). */
export const AUDIT_PAGE_SIZE = 100;

/** Admins only: the newest page of the change log, or the page older than `before`. */
export const listAudit = (before?: number) =>
  request<AuditEntry[]>(
    "GET",
    before === undefined ? apiPath("admin", "audit") : apiPath("admin", "audit", "before", before),
  );

export const listDownloads = () => http<DownloadEntry[]>("GET", apiPath("downloads"));

export const downloadUrl = (name: string) => `/downloads/${encodeURIComponent(name)}`;

// --- desktop only ----------------------------------------------------------------

/** Let a new reminder time fire today even if the old one already did. */
export const resetReminderToday = () => invoke<void>("reset_reminder_today");

/** True once, right after the reminder asked for the input form. */
export const takePendingInput = () =>
  inDesktopApp ? invoke<boolean>("take_pending_input") : Promise.resolve(false);

/** Put the window away to the tray, the same as its X button. No-op in a browser. */
export const hideWindow = () => (inDesktopApp ? invoke<void>("hide_window") : Promise.resolve());

export const isAutostart = () => invoke<boolean>("is_autostart");

export const setAutostart = (enabled: boolean) => invoke<void>("set_autostart", { enabled });

/**
 * The reminder, the tray and the global shortcut ask for the input form with an
 * `open-input` event. Returns the unsubscribe function, so a React effect can clean
 * up. A browser has none of those, so there it subscribes to nothing.
 */
export function onOpenInput(handler: () => void): () => void {
  if (!inDesktopApp) return () => {};
  const stop = listen("open-input", () => handler());
  return () => {
    void stop.then((unlisten) => unlisten());
  };
}

/** Commands and API calls reject with a plain Vietnamese string; anything else is a bug. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Đã xảy ra lỗi không xác định.";
}
