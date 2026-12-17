// Runs on plain Node (`pnpm test`): Node 22.18+ strips the types from the imported
// .ts module, so the pure entry helpers are tested without a bundler or a DOM.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  MAX_AMOUNT,
  SUGGESTION_LIMIT,
  categoryAtShortcut,
  defaultCategoryId,
  scaleAmount,
  sideForKey,
  usableSuggestions,
} from "./quick-entry.ts";

test("k multiplies by a thousand", () => {
  assert.equal(scaleAmount(50, "k"), 50_000);
  assert.equal(scaleAmount(50, "K"), 50_000);
});

test("t and m multiply by a million", () => {
  assert.equal(scaleAmount(2, "t"), 2_000_000);
  assert.equal(scaleAmount(2, "T"), 2_000_000);
  assert.equal(scaleAmount(2, "m"), 2_000_000);
  assert.equal(scaleAmount(1500, "k"), 1_500_000);
});

test("other keys are not multipliers", () => {
  for (const key of ["r", "n", "0", "Enter", "Backspace", "", "kk"]) {
    assert.equal(scaleAmount(50, key), null, `key ${JSON.stringify(key)}`);
  }
});

test("an empty amount cannot be scaled", () => {
  assert.equal(scaleAmount(0, "k"), null);
});

test("a result beyond the cap is refused instead of overflowing", () => {
  assert.equal(scaleAmount(MAX_AMOUNT, "k"), null);
  assert.equal(scaleAmount(1_000_000, "m"), null);
  assert.equal(scaleAmount(999_999, "m"), 999_999_000_000);
  assert.ok(Number.isSafeInteger(MAX_AMOUNT));
});

test("+ and - pick the side, nothing else does", () => {
  assert.equal(sideForKey("+"), "income");
  assert.equal(sideForKey("-"), "expense");
  for (const key of ["5", "k", "t", "=", "Enter", "", "++"]) {
    assert.equal(sideForKey(key), null, `key ${JSON.stringify(key)}`);
  }
});

const CATS = [{ id: 3 }, { id: 7 }, { id: 9 }];

test("the remembered category wins when it still exists", () => {
  assert.equal(defaultCategoryId(CATS, null, 7), 7);
});

test("a deleted remembered category falls back to the first", () => {
  assert.equal(defaultCategoryId(CATS, null, 42), 3);
  assert.equal(defaultCategoryId(CATS, null, null), 3);
});

test("a current selection that still exists is kept", () => {
  assert.equal(defaultCategoryId(CATS, 9, 7), 9);
});

test("a current selection that was deleted is replaced", () => {
  assert.equal(defaultCategoryId(CATS, 42, 7), 7);
  assert.equal(defaultCategoryId(CATS, 42, null), 3);
});

test("no categories means no default", () => {
  assert.equal(defaultCategoryId([], null, 7), null);
});

test("Alt+digit maps 1-9 onto the category order", () => {
  assert.equal(categoryAtShortcut(CATS, "1"), 3);
  assert.equal(categoryAtShortcut(CATS, "3"), 9);
});

test("Alt+digit outside the list does nothing", () => {
  for (const key of ["0", "4", "9", "a", "10", ""]) {
    assert.equal(categoryAtShortcut(CATS, key), null, `key ${JSON.stringify(key)}`);
  }
});

const cats = [
  { id: 1, name: "Ăn uống", icon: "🍜" },
  { id: 2, name: "Cà phê", icon: "☕" },
];

test("a suggestion carries its category", () => {
  const got = usableSuggestions([{ amount: 23_000, categoryId: 2, count: 3 }], cats);
  assert.equal(got.length, 1);
  assert.equal(got[0].amount, 23_000);
  assert.equal(got[0].category.name, "Cà phê");
});

test("a suggestion whose category was deleted is dropped", () => {
  const got = usableSuggestions(
    [
      { amount: 23_000, categoryId: 9, count: 5 },
      { amount: 35_000, categoryId: 1, count: 3 },
    ],
    cats,
  );
  assert.deepEqual(
    got.map((s) => s.amount),
    [35_000],
  );
});

test("suggestions keep the server's order and stop at the limit", () => {
  const many = Array.from({ length: SUGGESTION_LIMIT + 3 }, (_, i) => ({
    amount: (i + 1) * 1000,
    categoryId: 1,
    count: 3,
  }));
  const got = usableSuggestions(many, cats);
  assert.equal(SUGGESTION_LIMIT, 10);
  assert.equal(got.length, SUGGESTION_LIMIT);
  assert.equal(got[0].amount, 1000);
});

test("no history means no suggestions", () => {
  assert.deepEqual(usableSuggestions([], cats), []);
});

test("the missing-amount error lasts only while the amount is still missing", async () => {
  const { AMOUNT_MISSING, formError } = await import("./quick-entry.ts");
  assert.equal(formError({ amountTried: true, amount: 0, other: "" }), AMOUNT_MISSING);
  // A chip, a suggestion or typing fixes the amount: the error goes with it.
  assert.equal(formError({ amountTried: true, amount: 20_000, other: "" }), "");
  // Before the first save attempt an empty amount is not an error.
  assert.equal(formError({ amountTried: false, amount: 0, other: "" }), "");
  // Any other error (from the server) stays until the next action clears it.
  assert.equal(formError({ amountTried: false, amount: 20_000, other: "Mất kết nối." }), "Mất kết nối.");
  assert.equal(formError({ amountTried: true, amount: 0, other: "Mất kết nối." }), AMOUNT_MISSING);
});

test("a category saved without an icon gets the default one", async () => {
  const { DEFAULT_CATEGORY_ICON, categoryIcon } = await import("./quick-entry.ts");
  assert.equal(categoryIcon(""), DEFAULT_CATEGORY_ICON);
  assert.equal(categoryIcon("   "), DEFAULT_CATEGORY_ICON);
  assert.equal(categoryIcon(" ☕ "), "☕");
});
