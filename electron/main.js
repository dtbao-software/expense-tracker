/**
 * Main process: window, tray, autostart, the reminder scheduler and the IPC surface.
 *
 * The app is meant to sit in the tray: closing the window only hides it, so the
 * 30 s scheduler keeps running. When the reminder time passes and nothing has been
 * logged today, it raises a notification, shows the window and asks the UI to open
 * the input form.
 *
 * This is the only module allowed to import `electron`; `db.js` and `reminder.js`
 * stay plain Node so `node --test` can run them without an Electron binary.
 */

import {
  app,
  BrowserWindow,
  Menu,
  Notification,
  Tray,
  dialog,
  globalShortcut,
  ipcMain,
  shell,
} from "electron";
import path from "node:path";
import * as db from "./db.js";
import {
  AUTOSTART_FLAG,
  DEFAULT_TIME,
  KEY_ENABLED,
  KEY_LAST_FIRED,
  KEY_TIME,
  POLL_MS,
  dateKey,
  shouldRemind,
} from "./reminder.js";

const APP_ID = "com.dtbao.quanlychitieu";

/** System-wide: brings the entry form up from any app, even with the window hidden. */
const QUICK_ENTRY_SHORTCUT = "Control+Alt+N";
const DEV_URL = process.env.ELECTRON_RENDERER_URL ?? "http://localhost:1430";

/** @type {BrowserWindow | null} */
let win = null;
/** @type {Tray | null} */
let tray = null;
/** @type {import("node:sqlite").DatabaseSync} */
let conn;

/**
 * Set by the scheduler, consumed by the UI on mount.
 *
 * The IPC message alone is not enough: at a cold autostart the reminder can fire
 * before the renderer has attached its listener, and that reminder is exactly the
 * one that must not be lost.
 */
let pendingInput = false;

/** X hides the window; only this flag lets a close actually go through. */
let quitting = false;

/**
 * `<folder holding the executable>/data.db`, so a backup is a copy of the install
 * folder. Unpackaged runs keep their own file at the repo root instead of writing
 * into `node_modules`.
 */
function dbPath() {
  return app.isPackaged
    ? path.join(path.dirname(app.getPath("exe")), "data.db")
    : path.join(app.getAppPath(), "dev-data.db");
}

const asset = (name) => path.join(import.meta.dirname, "icons", name);

// --- window and tray --------------------------------------------------------

function createWindow() {
  win = new BrowserWindow({
    title: "Quản lý chi tiêu",
    width: 1180,
    height: 800,
    minWidth: 960,
    minHeight: 640,
    center: true,
    show: false,
    icon: asset("icon.png"),
    webPreferences: {
      preload: path.join(import.meta.dirname, "preload.cjs"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  // Closing the window would kill the scheduler, so X only hides it.
  // Quitting for real is the tray menu's "Thoát".
  win.on("close", (e) => {
    if (!quitting) {
      e.preventDefault();
      win?.hide();
    }
  });

  if (app.isPackaged) {
    void win.loadFile(path.join(import.meta.dirname, "..", "dist", "index.html"));
  } else {
    void win.loadURL(DEV_URL);
  }
}

function showWindow() {
  if (!win) return;
  if (win.isMinimized()) win.restore();
  win.show();
  win.focus();
}

/** Bring the window up on the input form. Used by the reminder and by the tray. */
function openInput() {
  pendingInput = true;
  showWindow();
  win?.webContents.send("open-input");
}

/** Tray icon: left click shows the window, the menu offers show / input / quit. */
function buildTray() {
  tray = new Tray(asset("tray.png"));
  tray.setToolTip("Quản lý chi tiêu");
  tray.setContextMenu(
    Menu.buildFromTemplate([
      { label: "Mở ứng dụng", click: showWindow },
      { label: "Nhập khoản chi", click: openInput },
      { type: "separator" },
      {
        label: "Thoát",
        click: () => {
          quitting = true;
          app.quit();
        },
      },
    ]),
  );
  tray.on("click", showWindow);
}

// --- autostart --------------------------------------------------------------

function isAutostart() {
  return app.getLoginItemSettings({ args: [AUTOSTART_FLAG] }).openAtLogin;
}

/** @param {boolean} enabled */
function setAutostart(enabled) {
  app.setLoginItemSettings({ openAtLogin: enabled, args: [AUTOSTART_FLAG] });
}

// --- reminder scheduler -----------------------------------------------------

/** First run has no settings rows yet; give the reminder sane defaults. */
function ensureDefaults() {
  if (db.setting(conn, KEY_TIME) === null) db.putSetting(conn, KEY_TIME, DEFAULT_TIME);
  if (db.setting(conn, KEY_ENABLED) === null) db.putSetting(conn, KEY_ENABLED, "1");
}

/**
 * One scheduler tick. No lock is needed where the Rust version held one: the main
 * process is single-threaded and every step here is synchronous, so two ticks can
 * never interleave between the decision and the write.
 */
function tick() {
  const now = new Date();
  const today = dateKey(now);

  if (db.setting(conn, KEY_ENABLED) !== "1") return;
  const at = db.setting(conn, KEY_TIME) ?? DEFAULT_TIME;
  const last = db.setting(conn, KEY_LAST_FIRED) ?? "";
  const hasEntry = db.dayTotal(conn, today) > 0;

  if (!shouldRemind(now, at, hasEntry, last)) return;
  db.putSetting(conn, KEY_LAST_FIRED, today);

  if (Notification.isSupported()) {
    new Notification({
      title: "Quản lý chi tiêu",
      body: "Hôm nay bạn chưa ghi khoản chi nào. Nhập ngay nhé!",
      icon: asset("icon.png"),
    }).show();
  }
  openInput();
}

/** The first check runs immediately, which covers "the reminder time already went by". */
function startScheduler() {
  const safeTick = () => {
    try {
      tick();
    } catch (e) {
      console.error("reminder tick failed:", e);
    }
  };
  safeTick();
  setInterval(safeTick, POLL_MS);
}

// --- IPC --------------------------------------------------------------------

/**
 * Wrap every handler in the same envelope. `ipcMain.handle` mangles a thrown error
 * into `Error invoking remote method '…'`, which would bury the Vietnamese text the
 * UI is meant to show; the preload unwraps this back into a plain `Error`.
 *
 * @param {string} channel
 * @param {(...args: any[]) => unknown} fn
 */
function handle(channel, fn) {
  ipcMain.handle(channel, (_event, ...args) => {
    try {
      return { ok: true, value: fn(...args) ?? null };
    } catch (e) {
      return { ok: false, error: e instanceof Error ? e.message : String(e) };
    }
  });
}

function registerHandlers() {
  handle("list-month", (year, month) => db.monthData(conn, year, month));
  handle("add-expense", ({ amount, categoryId, spentOn, note }) =>
    db.insertExpense(conn, amount, categoryId, spentOn, note ?? ""),
  );
  handle("delete-expense", (id) => db.removeExpense(conn, id));
  handle("list-categories", () => db.allCategories(conn));
  handle("add-category", (name, icon) => db.insertCategory(conn, name, icon ?? ""));
  handle("update-category", (id, name, icon) =>
    db.renameCategory(conn, id, name, icon ?? ""),
  );
  handle("delete-category", (id) => db.removeCategory(conn, id));
  handle("get-settings", () => db.allSettings(conn));
  handle("set-setting", (key, value) => db.putSetting(conn, key, value));
  handle("data-file-path", () => dbPath());
  handle("reveal-data-file", () => shell.showItemInFolder(dbPath()));
  handle("take-pending-input", () => {
    const was = pendingInput;
    pendingInput = false;
    return was;
  });
  handle("hide-window", () => win?.hide());
  handle("is-autostart", () => isAutostart());
  handle("set-autostart", (enabled) => setAutostart(enabled));
}

// --- startup ----------------------------------------------------------------

// Clicking the shortcut while the app sits in the tray must raise that instance,
// not start a second one holding the same database file.
if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on("second-instance", showWindow);

  // Windows shows notifications under this id; without it the toast is attributed
  // to "electron.app.Electron" and can be suppressed outright.
  app.setAppUserModelId(APP_ID);

  // A login launch carries --autostart and stays in the tray; only the reminder or
  // the user may pull the window up.
  const startedByAutostart = process.argv.includes(AUTOSTART_FLAG);

  app.whenReady().then(() => {
    try {
      conn = db.open(dbPath());
      ensureDefaults();
    } catch (e) {
      // Nothing works without the database, and there is no window yet to show the
      // message in — a dialog is the only place the user will ever read it.
      dialog.showErrorBox("Quản lý chi tiêu", e instanceof Error ? e.message : String(e));
      app.exit(1);
      return;
    }

    Menu.setApplicationMenu(null);
    registerHandlers();
    createWindow();
    buildTray();
    // Another app may already own the chord; the tray and Ctrl+N still work then.
    if (!globalShortcut.register(QUICK_ENTRY_SHORTCUT, openInput)) {
      console.warn(`global shortcut ${QUICK_ENTRY_SHORTCUT} is taken by another app`);
    }
    if (!startedByAutostart) showWindow();
    startScheduler();
  });

  app.on("will-quit", () => {
    globalShortcut.unregisterAll();
  });

  // A tray app outlives its window; quitting is the tray menu's job.
  app.on("window-all-closed", () => {});

  app.on("before-quit", () => {
    quitting = true;
  });
}
