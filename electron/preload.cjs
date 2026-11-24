/**
 * The whole renderer-visible surface, exposed as `window.api`.
 *
 * CommonJS on purpose: a sandboxed preload cannot be an ES module.
 *
 * Every call comes back as `{ ok, value }` or `{ ok, error }`; the rejection is
 * rebuilt here so the UI keeps receiving an `Error` carrying the plain Vietnamese
 * message, exactly as it did from Tauri's `invoke`.
 */

const { contextBridge, ipcRenderer } = require("electron");

async function call(channel, ...args) {
  const result = await ipcRenderer.invoke(channel, ...args);
  if (!result.ok) throw new Error(result.error);
  return result.value;
}

contextBridge.exposeInMainWorld("api", {
  listMonth: (year, month) => call("list-month", year, month),
  addExpense: (args) => call("add-expense", args),
  deleteExpense: (id) => call("delete-expense", id),

  listCategories: () => call("list-categories"),
  addCategory: (name, icon) => call("add-category", name, icon),
  updateCategory: (id, name, icon) => call("update-category", id, name, icon),
  deleteCategory: (id) => call("delete-category", id),

  getSettings: () => call("get-settings"),
  setSetting: (key, value) => call("set-setting", key, value),

  dataFilePath: () => call("data-file-path"),
  revealDataFile: () => call("reveal-data-file"),

  takePendingInput: () => call("take-pending-input"),
  hideWindow: () => call("hide-window"),
  isAutostart: () => call("is-autostart"),
  setAutostart: (enabled) => call("set-autostart", enabled),

  /** @returns an unsubscribe function, so a React effect can clean up. */
  onOpenInput: (handler) => {
    const listener = () => handler();
    ipcRenderer.on("open-input", listener);
    return () => ipcRenderer.off("open-input", listener);
  },
});
