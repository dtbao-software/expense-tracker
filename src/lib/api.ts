import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { revealItemInDir } from "@tauri-apps/plugin-opener";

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

// Every call below is a `#[tauri::command]` in src-tauri/src (db.rs, reminder.rs).
// Tauri maps the camelCase argument keys onto the Rust snake_case parameters.

export const listMonth = (year: number, month: number) =>
  invoke<MonthData>("list_month", { year, month });

export const addExpense = (args: {
  amount: number;
  categoryId: number;
  spentOn: string;
  note?: string;
}) => invoke<number>("add_expense", args);

export const deleteExpense = (id: number) => invoke<void>("delete_expense", { id });

export const listCategories = () => invoke<Category[]>("list_categories");

export const addCategory = (name: string, icon?: string) =>
  invoke<number>("add_category", { name, icon });

export const updateCategory = (id: number, name: string, icon?: string) =>
  invoke<void>("update_category", { id, name, icon });

export const deleteCategory = (id: number) => invoke<void>("delete_category", { id });

export const getSettings = () => invoke<Record<string, string>>("get_settings");

export const setSetting = (key: string, value: string) =>
  invoke<void>("set_setting", { key, value });

export const dataFilePath = () => invoke<string>("data_file_path");

/** Open Explorer on the data file. */
export const revealDataFile = async () => revealItemInDir(await dataFilePath());

/** True once, right after the reminder asked for the input form. */
export const takePendingInput = () => invoke<boolean>("take_pending_input");

/** Put the window away to the tray, the same as its X button. */
export const hideWindow = () => invoke<void>("hide_window");

export const isAutostart = () => invoke<boolean>("is_autostart");

export const setAutostart = (enabled: boolean) => invoke<void>("set_autostart", { enabled });

/**
 * The reminder, the tray and the global shortcut ask for the input form with an
 * `open-input` event. Returns the unsubscribe function, so a React effect can clean up.
 */
export function onOpenInput(handler: () => void): () => void {
  const stop = listen("open-input", () => handler());
  return () => {
    void stop.then((unlisten) => unlisten());
  };
}

/** Rust commands reject with a plain Vietnamese string; anything else is a bug. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Đã xảy ra lỗi không xác định.";
}
