// Runs on plain Node (`pnpm test`): Node 22.18+ strips the types from the imported
// .ts module, so the pure entry helpers are tested without a bundler or a DOM.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  MAX_AMOUNT,
  categoryAtShortcut,
  defaultCategoryId,
  scaleAmount,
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
