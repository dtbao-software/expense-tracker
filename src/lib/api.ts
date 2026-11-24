import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { NETWORK_ERROR, apiPath, errorFromResponse } from "./http";

export type Category = {
  id: number;
  name: string;
  icon: string;
  sortOrder: number;
};

export type Expense = {
  id: number;
  amount: number;
  categoryId: number;
  categoryName: string;
  categoryIcon: string;
  spentOn: string;
  note: string;
};

export type MonthData = {
  expenses: Expense[];
  /** `"YYYY-MM-DD"` -> total spent that day. */
  dayTotals: Record<string, number>;
  monthTotal: number;
};

export type User = {
  id: number;
  username: string;
  isAdmin: boolean;
};

export type DownloadEntry = { name: string; size: number };

/**
 * True inside the Tauri desktop app, false in a browser talking to the server.
 * Desktop-only features (tray, autostart, the global shortcut, the reminder) key
 * off this.
 */
export const inDesktopApp = isTauri();

// --- browser transport --------------------------------------------------------

const authListeners = new Set<() => void>();

/** Called whenever the server says the session is gone (401). */
export function onAuthRequired(handler: () => void): () => void {
  authListeners.add(handler);
  return () => authListeners.delete(handler);
}

type Method = "GET" | "POST" | "PUT" | "DELETE";

/**
 * One call to the server's REST API. The session rides in the HttpOnly cookie the
 * server set at login; page script never sees the token. Rejects with a plain
 * Vietnamese string, the same contract the desktop commands have.
 */
async function http<T>(
  method: Method,
  path: string,
  body?: unknown,
  options: { quietUnauthorized?: boolean } = {},
): Promise<T> {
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
    if (res.status === 401 && !options.quietUnauthorized) {
      authListeners.forEach((listener) => listener());
    }
    throw errorFromResponse(res.status, text);
  }
  return (text ? JSON.parse(text) : undefined) as T;
}

// --- data (both apps) -----------------------------------------------------------
// Desktop: a `#[tauri::command]` in src-tauri/src; Tauri maps the camelCase argument
// keys onto the Rust snake_case parameters. Browser: the server's REST API.

export const listMonth = (year: number, month: number) =>
  inDesktopApp
    ? invoke<MonthData>("list_month", { year, month })
    : http<MonthData>("GET", apiPath("months", year, month));

export const addExpense = async (args: {
  amount: number;
  categoryId: number;
  spentOn: string;
  note?: string;
}) =>
  inDesktopApp
    ? invoke<number>("add_expense", args)
    : (await http<{ id: number }>("POST", apiPath("expenses"), args)).id;

export const deleteExpense = (id: number) =>
  inDesktopApp
    ? invoke<void>("delete_expense", { id })
    : http<void>("DELETE", apiPath("expenses", id));

export const listCategories = () =>
  inDesktopApp
    ? invoke<Category[]>("list_categories")
    : http<Category[]>("GET", apiPath("categories"));

export const addCategory = async (name: string, icon?: string) =>
  inDesktopApp
    ? invoke<number>("add_category", { name, icon })
    : (await http<{ id: number }>("POST", apiPath("categories"), { name, icon })).id;

export const updateCategory = (id: number, name: string, icon?: string) =>
  inDesktopApp
    ? invoke<void>("update_category", { id, name, icon })
    : http<void>("PUT", apiPath("categories", id), { name, icon });

export const deleteCategory = (id: number) =>
  inDesktopApp
    ? invoke<void>("delete_category", { id })
    : http<void>("DELETE", apiPath("categories", id));

export const getSettings = () =>
  inDesktopApp
    ? invoke<Record<string, string>>("get_settings")
    : http<Record<string, string>>("GET", apiPath("settings"));

export const setSetting = (key: string, value: string) =>
  inDesktopApp
    ? invoke<void>("set_setting", { key, value })
    : http<void>("PUT", apiPath("settings", key), { value });

// --- accounts (server) ---------------------------------------------------------

export const login = async (username: string, password: string) =>
  (await http<{ user: User }>("POST", apiPath("auth", "login"), { username, password }, { quietUnauthorized: true }))
    .user;

export const logout = () => http<void>("POST", apiPath("auth", "logout"), undefined, { quietUnauthorized: true });

/** The signed-in user, or null when there is no live session. */
export async function currentUser(): Promise<User | null> {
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
  http<void>("POST", apiPath("auth", "password"), { current, new: next });

export const listUsers = () => http<User[]>("GET", apiPath("admin", "users"));

export const createUser = async (username: string, password: string, isAdmin: boolean) =>
  (await http<{ id: number }>("POST", apiPath("admin", "users"), { username, password, isAdmin })).id;

export const resetUserPassword = (id: number, password: string) =>
  http<void>("POST", apiPath("admin", "users", id, "password"), { password });

export const listDownloads = () => http<DownloadEntry[]>("GET", apiPath("downloads"));

export const downloadUrl = (name: string) => `/downloads/${encodeURIComponent(name)}`;

// --- desktop only ----------------------------------------------------------------

export const dataFilePath = () => invoke<string>("data_file_path");

/** Open Explorer on the data file. */
export const revealDataFile = async () => revealItemInDir(await dataFilePath());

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
