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

/** What `electron/preload.cjs` puts on `window`. */
export type ExpenseApi = {
  listMonth(year: number, month: number): Promise<MonthData>;
  addExpense(args: {
    amount: number;
    categoryId: number;
    spentOn: string;
    note?: string;
  }): Promise<number>;
  deleteExpense(id: number): Promise<void>;

  listCategories(): Promise<Category[]>;
  addCategory(name: string, icon?: string): Promise<number>;
  updateCategory(id: number, name: string, icon?: string): Promise<void>;
  deleteCategory(id: number): Promise<void>;

  getSettings(): Promise<Record<string, string>>;
  setSetting(key: string, value: string): Promise<void>;

  dataFilePath(): Promise<string>;
  revealDataFile(): Promise<void>;

  takePendingInput(): Promise<boolean>;
  hideWindow(): Promise<void>;
  isAutostart(): Promise<boolean>;
  setAutostart(enabled: boolean): Promise<void>;

  /** Returns the unsubscribe function. */
  onOpenInput(handler: () => void): () => void;
};

const bridge = window.api;

export const listMonth: ExpenseApi["listMonth"] = (year, month) =>
  bridge.listMonth(year, month);

export const addExpense: ExpenseApi["addExpense"] = (args) => bridge.addExpense(args);

export const deleteExpense: ExpenseApi["deleteExpense"] = (id) => bridge.deleteExpense(id);

export const listCategories: ExpenseApi["listCategories"] = () => bridge.listCategories();

export const addCategory: ExpenseApi["addCategory"] = (name, icon) =>
  bridge.addCategory(name, icon);

export const updateCategory: ExpenseApi["updateCategory"] = (id, name, icon) =>
  bridge.updateCategory(id, name, icon);

export const deleteCategory: ExpenseApi["deleteCategory"] = (id) => bridge.deleteCategory(id);

export const getSettings: ExpenseApi["getSettings"] = () => bridge.getSettings();

export const setSetting: ExpenseApi["setSetting"] = (key, value) =>
  bridge.setSetting(key, value);

export const dataFilePath: ExpenseApi["dataFilePath"] = () => bridge.dataFilePath();

/** Open Explorer on the data file. */
export const revealDataFile: ExpenseApi["revealDataFile"] = () => bridge.revealDataFile();

/** True once, right after the reminder asked for the input form. */
export const takePendingInput: ExpenseApi["takePendingInput"] = () =>
  bridge.takePendingInput();

/**
 * Put the window away to the tray, the same as its X button. Not `window.close()`:
 * a renderer-initiated close destroys the page instead of reaching the hide handler.
 */
export const hideWindow: ExpenseApi["hideWindow"] = () => bridge.hideWindow();

export const isAutostart: ExpenseApi["isAutostart"] = () => bridge.isAutostart();

export const setAutostart: ExpenseApi["setAutostart"] = (enabled) =>
  bridge.setAutostart(enabled);

export const onOpenInput: ExpenseApi["onOpenInput"] = (handler) =>
  bridge.onOpenInput(handler);

/** The main process rejects with a plain Vietnamese message; anything else is a bug. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Đã xảy ra lỗi không xác định.";
}
