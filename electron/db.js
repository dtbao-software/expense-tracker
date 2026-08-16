/**
 * SQLite data layer.
 *
 * The database file lives next to the executable, i.e. inside the folder the user
 * picked in the installer, so a backup is just a copy of that folder. The path
 * itself is resolved in `main.js`, which is the only module that may touch Electron.
 *
 * Every function takes a `DatabaseSync` so it can be unit-tested against an
 * in-memory database; the IPC handlers in `main.js` only forward. Failures are
 * thrown as an `Error` whose message is the Vietnamese text shown to the user.
 *
 * `node:sqlite` is Node's own driver — synchronous, no native module to rebuild
 * for Electron, nothing to unpack from the asar.
 */

import { DatabaseSync } from "node:sqlite";

/**
 * @typedef {{ id: number, name: string, icon: string, sortOrder: number }} Category
 * @typedef {{ id: number, amount: number, categoryId: number, categoryName: string,
 *             categoryIcon: string, spentOn: string, note: string }} Expense
 * @typedef {{ expenses: Expense[], dayTotals: Record<string, number>, monthTotal: number }} MonthData
 */

/** Default categories, seeded once on a fresh database. */
const SEED_CATEGORIES = [
  ["Ăn uống", "🍜"],
  ["Đi lại", "🛵"],
  ["Nhà ở", "🏠"],
  ["Hóa đơn", "🧾"],
  ["Sức khỏe", "💊"],
  ["Mua sắm", "🛍️"],
  ["Giải trí", "🎬"],
  ["Khác", "📦"],
];

/** SQLite extended result code for a UNIQUE constraint violation. */
const SQLITE_CONSTRAINT_UNIQUE = 2067;

/**
 * Open (creating if needed) the database at `file` and make sure the schema is there.
 *
 * A read-only install folder (e.g. the user pointed the installer at
 * `C:\Program Files`) surfaces here as a plain Vietnamese message naming the
 * folder, instead of a silent crash on the first write.
 *
 * @param {string} file
 * @returns {DatabaseSync}
 */
export function open(file) {
  let db;
  try {
    db = new DatabaseSync(file);
    initSchema(db);
  } catch (e) {
    throw new Error(
      `Không mở được tệp dữ liệu tại "${file}". Thư mục này có thể không cho phép ghi ` +
        `(ví dụ C:\\Program Files cần quyền quản trị). Hãy cài lại ứng dụng vào một ` +
        `thư mục khác. Chi tiết: ${message(e)}`,
    );
  }
  return db;
}

/** @param {DatabaseSync} db */
export function initSchema(db) {
  db.exec(
    `PRAGMA foreign_keys = ON;
     CREATE TABLE IF NOT EXISTS categories (
         id         INTEGER PRIMARY KEY AUTOINCREMENT,
         name       TEXT    NOT NULL UNIQUE,
         icon       TEXT    NOT NULL DEFAULT '',
         sort_order INTEGER NOT NULL DEFAULT 0
     );
     CREATE TABLE IF NOT EXISTS expenses (
         id          INTEGER PRIMARY KEY AUTOINCREMENT,
         amount_vnd  INTEGER NOT NULL CHECK (amount_vnd > 0),
         category_id INTEGER NOT NULL REFERENCES categories(id),
         spent_on    TEXT    NOT NULL,
         note        TEXT    NOT NULL DEFAULT '',
         created_at  TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
     );
     CREATE INDEX IF NOT EXISTS idx_expenses_spent_on ON expenses(spent_on);
     CREATE TABLE IF NOT EXISTS settings (
         key   TEXT PRIMARY KEY,
         value TEXT NOT NULL
     );`,
  );

  const { n } = db.prepare("SELECT COUNT(*) AS n FROM categories").get();
  if (Number(n) === 0) {
    const insert = db.prepare(
      "INSERT INTO categories (name, icon, sort_order) VALUES (?, ?, ?)",
    );
    SEED_CATEGORIES.forEach(([name, icon], order) => insert.run(name, icon, order));
  }
}

/**
 * `YYYY-MM-DD`, rejecting anything the UI has no business sending.
 *
 * The round-trip through `Date` is what rejects an impossible day such as
 * `2026-02-31`, which a bare 1..31 range check would let through.
 *
 * @param {string} s
 */
export function validDate(s) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(s)) return false;
  return new Date(`${s}T00:00:00Z`).toISOString().startsWith(s);
}

/** @param {unknown} e */
function message(e) {
  return e instanceof Error ? e.message : String(e);
}

/** @param {unknown} e */
function sqlErr(e) {
  return new Error(`Lỗi cơ sở dữ liệu: ${message(e)}`);
}

// --- expenses ---------------------------------------------------------------

/**
 * @param {DatabaseSync} db
 * @param {number} amount
 * @param {number} categoryId
 * @param {string} spentOn
 * @param {string} note
 * @returns {number} the new row id
 */
export function insertExpense(db, amount, categoryId, spentOn, note) {
  if (!Number.isInteger(amount) || amount <= 0) {
    throw new Error("Số tiền phải lớn hơn 0.");
  }
  if (!validDate(spentOn)) {
    throw new Error(`Ngày "${spentOn}" không hợp lệ (định dạng YYYY-MM-DD).`);
  }
  try {
    const exists = db.prepare("SELECT id FROM categories WHERE id = ?").get(categoryId);
    if (!exists) {
      throw new Error("Loại chi tiêu không tồn tại.");
    }
    const info = db
      .prepare(
        `INSERT INTO expenses (amount_vnd, category_id, spent_on, note)
         VALUES (?, ?, ?, ?)`,
      )
      .run(amount, categoryId, spentOn, note.trim());
    return Number(info.lastInsertRowid);
  } catch (e) {
    throw e instanceof Error && !isSqliteError(e) ? e : sqlErr(e);
  }
}

/**
 * @param {DatabaseSync} db
 * @param {number} id
 */
export function removeExpense(db, id) {
  let info;
  try {
    info = db.prepare("DELETE FROM expenses WHERE id = ?").run(id);
  } catch (e) {
    throw sqlErr(e);
  }
  if (Number(info.changes) === 0) {
    throw new Error("Không tìm thấy khoản chi cần xóa.");
  }
}

/**
 * Every expense of `year`-`month` plus the per-day and month totals.
 *
 * @param {DatabaseSync} db
 * @param {number} year
 * @param {number} month
 * @returns {MonthData}
 */
export function monthData(db, year, month) {
  if (!Number.isInteger(month) || month < 1 || month > 12) {
    throw new Error(`Tháng "${month}" không hợp lệ.`);
  }
  const prefix = `${String(year).padStart(4, "0")}-${String(month).padStart(2, "0")}`;

  let rows;
  try {
    rows = db
      .prepare(
        `SELECT e.id            AS id,
                e.amount_vnd    AS amount,
                e.category_id   AS categoryId,
                c.name          AS categoryName,
                c.icon          AS categoryIcon,
                e.spent_on      AS spentOn,
                e.note          AS note
         FROM expenses e JOIN categories c ON c.id = e.category_id
         WHERE substr(e.spent_on, 1, 7) = ?
         ORDER BY e.spent_on DESC, e.id DESC`,
      )
      .all(prefix);
  } catch (e) {
    throw sqlErr(e);
  }

  /** @type {Record<string, number>} */
  const dayTotals = {};
  let monthTotal = 0;
  const expenses = rows.map((r) => {
    const amount = Number(r.amount);
    monthTotal += amount;
    dayTotals[r.spentOn] = (dayTotals[r.spentOn] ?? 0) + amount;
    return {
      id: Number(r.id),
      amount,
      categoryId: Number(r.categoryId),
      categoryName: r.categoryName,
      categoryIcon: r.categoryIcon,
      spentOn: r.spentOn,
      note: r.note,
    };
  });

  return { expenses, dayTotals, monthTotal };
}

/**
 * Total spent on one day — used by the reminder to decide "did I log anything today?".
 *
 * @param {DatabaseSync} db
 * @param {string} spentOn
 */
export function dayTotal(db, spentOn) {
  try {
    const { total } = db
      .prepare("SELECT COALESCE(SUM(amount_vnd), 0) AS total FROM expenses WHERE spent_on = ?")
      .get(spentOn);
    return Number(total);
  } catch (e) {
    throw sqlErr(e);
  }
}

// --- categories -------------------------------------------------------------

/**
 * @param {DatabaseSync} db
 * @returns {Category[]}
 */
export function allCategories(db) {
  try {
    return db
      .prepare(
        "SELECT id, name, icon, sort_order AS sortOrder FROM categories ORDER BY sort_order, id",
      )
      .all()
      .map((c) => ({
        id: Number(c.id),
        name: c.name,
        icon: c.icon,
        sortOrder: Number(c.sortOrder),
      }));
  } catch (e) {
    throw sqlErr(e);
  }
}

/**
 * @param {DatabaseSync} db
 * @param {string} name
 * @param {string} icon
 * @returns {number} the new row id
 */
export function insertCategory(db, name, icon) {
  name = name.trim();
  if (!name) {
    throw new Error("Tên loại chi tiêu không được để trống.");
  }
  try {
    const { next } = db
      .prepare("SELECT COALESCE(MAX(sort_order), -1) + 1 AS next FROM categories")
      .get();
    const info = db
      .prepare("INSERT INTO categories (name, icon, sort_order) VALUES (?, ?, ?)")
      .run(name, icon.trim(), Number(next));
    return Number(info.lastInsertRowid);
  } catch (e) {
    throw duplicateOrSqlErr(e, name);
  }
}

/**
 * @param {DatabaseSync} db
 * @param {number} id
 * @param {string} name
 * @param {string} icon
 */
export function renameCategory(db, id, name, icon) {
  name = name.trim();
  if (!name) {
    throw new Error("Tên loại chi tiêu không được để trống.");
  }
  let info;
  try {
    info = db
      .prepare("UPDATE categories SET name = ?, icon = ? WHERE id = ?")
      .run(name, icon.trim(), id);
  } catch (e) {
    throw duplicateOrSqlErr(e, name);
  }
  if (Number(info.changes) === 0) {
    throw new Error("Không tìm thấy loại chi tiêu cần sửa.");
  }
}

/**
 * Refuses while expenses still reference the category — deleting it would take
 * the user's records with it.
 *
 * @param {DatabaseSync} db
 * @param {number} id
 */
export function removeCategory(db, id) {
  let used;
  let info;
  try {
    used = Number(
      db.prepare("SELECT COUNT(*) AS n FROM expenses WHERE category_id = ?").get(id).n,
    );
    if (used > 0) {
      throw new Error(
        `Không thể xóa: còn ${used} khoản chi thuộc loại này. ` +
          `Hãy xóa hoặc đổi loại cho các khoản đó trước.`,
      );
    }
    info = db.prepare("DELETE FROM categories WHERE id = ?").run(id);
  } catch (e) {
    throw e instanceof Error && !isSqliteError(e) ? e : sqlErr(e);
  }
  if (Number(info.changes) === 0) {
    throw new Error("Không tìm thấy loại chi tiêu cần xóa.");
  }
}

/**
 * `node:sqlite` reports the extended result code, so a duplicate name is detected
 * by number rather than by matching the driver's English error text.
 *
 * @param {unknown} e
 * @param {string} name
 */
function duplicateOrSqlErr(e, name) {
  if (e && typeof e === "object" && e.errcode === SQLITE_CONSTRAINT_UNIQUE) {
    return new Error(`Loại chi tiêu "${name}" đã tồn tại.`);
  }
  return e instanceof Error && !isSqliteError(e) ? e : sqlErr(e);
}

/** @param {unknown} e */
function isSqliteError(e) {
  return Boolean(e && typeof e === "object" && "errcode" in e);
}

// --- settings ---------------------------------------------------------------

/**
 * @param {DatabaseSync} db
 * @returns {Record<string, string>}
 */
export function allSettings(db) {
  try {
    /** @type {Record<string, string>} */
    const map = {};
    for (const row of db.prepare("SELECT key, value FROM settings").all()) {
      map[row.key] = row.value;
    }
    return map;
  } catch (e) {
    throw sqlErr(e);
  }
}

/**
 * @param {DatabaseSync} db
 * @param {string} key
 * @returns {string | null}
 */
export function setting(db, key) {
  try {
    const row = db.prepare("SELECT value FROM settings WHERE key = ?").get(key);
    return row ? row.value : null;
  } catch (e) {
    throw sqlErr(e);
  }
}

/**
 * @param {DatabaseSync} db
 * @param {string} key
 * @param {string} value
 */
export function putSetting(db, key, value) {
  try {
    db.prepare(
      `INSERT INTO settings (key, value) VALUES (?, ?)
       ON CONFLICT(key) DO UPDATE SET value = excluded.value`,
    ).run(key, value);
  } catch (e) {
    throw sqlErr(e);
  }
}

export { SEED_CATEGORIES };
