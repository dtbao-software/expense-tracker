import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";

import {
  SEED_CATEGORIES,
  allCategories,
  allSettings,
  dayTotal,
  initSchema,
  insertCategory,
  insertExpense,
  monthData,
  putSetting,
  removeCategory,
  removeExpense,
  renameCategory,
  setting,
  validDate,
} from "./db.js";

function mem() {
  const db = new DatabaseSync(":memory:");
  initSchema(db);
  return db;
}

const categoryId = (db, name) => allCategories(db).find((c) => c.name === name).id;

test("seeds default categories once", () => {
  const db = mem();
  assert.equal(allCategories(db).length, SEED_CATEGORIES.length);
  // Re-running the schema init must not duplicate the seed.
  initSchema(db);
  assert.equal(allCategories(db).length, SEED_CATEGORIES.length);
});

test("month data totals per day and per month", () => {
  const db = mem();
  const food = categoryId(db, "Ăn uống");
  const ride = categoryId(db, "Đi lại");

  insertExpense(db, 50_000, food, "2026-08-14", "trưa");
  insertExpense(db, 30_000, ride, "2026-08-14", "");
  insertExpense(db, 120_000, food, "2026-08-20", "");
  // Another month must not leak into August.
  insertExpense(db, 999_000, food, "2026-09-01", "");

  const m = monthData(db, 2026, 8);
  assert.equal(m.monthTotal, 200_000);
  assert.equal(m.expenses.length, 3);
  assert.equal(m.dayTotals["2026-08-14"], 80_000);
  assert.equal(m.dayTotals["2026-08-20"], 120_000);
  assert.equal(m.dayTotals["2026-09-01"], undefined);
  assert.equal(dayTotal(db, "2026-08-14"), 80_000);
  assert.equal(dayTotal(db, "2026-08-15"), 0);
});

test("expense rows carry the joined category and keep the newest first", () => {
  const db = mem();
  const food = categoryId(db, "Ăn uống");
  insertExpense(db, 10_000, food, "2026-08-01", "  có khoảng trắng  ");
  insertExpense(db, 20_000, food, "2026-08-09", "");

  const [newest, oldest] = monthData(db, 2026, 8).expenses;
  assert.equal(newest.spentOn, "2026-08-09");
  assert.equal(oldest.note, "có khoảng trắng");
  assert.equal(oldest.categoryName, "Ăn uống");
  assert.equal(oldest.categoryIcon, "🍜");
  assert.equal(oldest.categoryId, food);
});

test("rejects bad amount, date and category", () => {
  const db = mem();
  const food = categoryId(db, "Ăn uống");
  assert.throws(() => insertExpense(db, 0, food, "2026-08-14", ""));
  assert.throws(() => insertExpense(db, -1, food, "2026-08-14", ""));
  assert.throws(() => insertExpense(db, 1000, food, "14/08/2026", ""));
  assert.throws(() => insertExpense(db, 1000, food, "2026-13-01", ""));
  assert.throws(() => insertExpense(db, 1000, 9999, "2026-08-14", ""));
  assert.throws(() => monthData(db, 2026, 13));
});

test("validDate rejects a day that month does not have", () => {
  assert.ok(validDate("2026-08-14"));
  assert.ok(validDate("2024-02-29")); // leap year
  assert.ok(!validDate("2026-02-31"));
  assert.ok(!validDate("2026-02-29")); // not a leap year
  assert.ok(!validDate("2026-04-31"));
  assert.ok(!validDate("2026-8-14"));
  assert.ok(!validDate(""));
});

test("delete category blocked while expenses remain", () => {
  const db = mem();
  const food = categoryId(db, "Ăn uống");
  const id = insertExpense(db, 45_000, food, "2026-08-14", "");

  assert.throws(() => removeCategory(db, food), /Không thể xóa/);
  assert.equal(allCategories(db).length, SEED_CATEGORIES.length);

  // Once the expense is gone the category can be removed.
  removeExpense(db, id);
  removeCategory(db, food);
  assert.equal(allCategories(db).length, SEED_CATEGORIES.length - 1);
});

test("deleting something that is not there says so", () => {
  const db = mem();
  assert.throws(() => removeExpense(db, 4242), /Không tìm thấy khoản chi/);
  assert.throws(() => removeCategory(db, 4242), /Không tìm thấy loại chi tiêu/);
  assert.throws(() => renameCategory(db, 4242, "X", ""), /Không tìm thấy loại chi tiêu/);
});

test("category names are unique and not blank", () => {
  const db = mem();
  assert.throws(() => insertCategory(db, "  ", ""));
  insertCategory(db, "Cà phê", "☕");
  assert.throws(() => insertCategory(db, "Cà phê", "☕"), /đã tồn tại/);

  const id = categoryId(db, "Cà phê");
  renameCategory(db, id, "Cafe sáng", "☕");
  assert.ok(allCategories(db).some((c) => c.name === "Cafe sáng"));

  // A rename onto an existing name is the same clash, reported the same way.
  assert.throws(() => renameCategory(db, id, "Ăn uống", ""), /đã tồn tại/);
});

test("settings round trip", () => {
  const db = mem();
  assert.equal(setting(db, "reminder_time"), null);
  putSetting(db, "reminder_time", "20:00");
  putSetting(db, "reminder_time", "21:30");
  assert.equal(setting(db, "reminder_time"), "21:30");
  assert.equal(Object.keys(allSettings(db)).length, 1);
});
