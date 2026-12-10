// Runs on plain Node (`pnpm test`): the pure navigation and focus helpers.
import { test } from "node:test";
import assert from "node:assert/strict";
import { firstMissing, hashForView, neighbourIndex, viewFromHash } from "./navigation.ts";

test("settings and stats have their own hash so Back can return from them", () => {
  assert.equal(hashForView("settings"), "#cai-dat");
  assert.equal(hashForView("stats"), "#thong-ke");
  assert.equal(hashForView("calendar"), "");
});

test("a hash maps back to its view, anything else is the calendar", () => {
  assert.equal(viewFromHash("#cai-dat"), "settings");
  assert.equal(viewFromHash("#thong-ke"), "stats");
  assert.equal(viewFromHash(""), "calendar");
  assert.equal(viewFromHash("#"), "calendar");
  assert.equal(viewFromHash("#something-else"), "calendar");
});

test("view and hash round-trip", () => {
  for (const view of ["calendar", "stats", "settings"]) assert.equal(viewFromHash(hashForView(view)), view);
});

test("the first missing field is the first one in form order", () => {
  assert.equal(
    firstMissing([
      ["server", false],
      ["username", false],
      ["password", true],
    ]),
    "server",
  );
  assert.equal(
    firstMissing([
      ["server", true],
      ["username", true],
      ["password", false],
    ]),
    "password",
  );
  assert.equal(firstMissing([["username", true]]), null);
  assert.equal(firstMissing([]), null);
});

test("Tab moves one element forward, Shift+Tab one back", () => {
  assert.equal(neighbourIndex(5, 2, false), 3);
  assert.equal(neighbourIndex(5, 2, true), 1);
});

test("Tab off either end leaves the move to the browser", () => {
  assert.equal(neighbourIndex(5, 4, false), null);
  assert.equal(neighbourIndex(5, 0, true), null);
  assert.equal(neighbourIndex(5, -1, false), null);
  assert.equal(neighbourIndex(0, 0, false), null);
});

test("moving to another month selects a day of that month, never the old one", async () => {
  const { selectionForMonth } = await import("./navigation.ts");
  // The month holding today selects today.
  assert.equal(selectionForMonth(2026, 11, "2026-11-25"), "2026-11-25");
  // Any other month selects its first day, so the day card matches the calendar.
  assert.equal(selectionForMonth(2026, 10, "2026-11-25"), "2026-10-01");
  assert.equal(selectionForMonth(2027, 1, "2026-11-25"), "2027-01-01");
  assert.equal(selectionForMonth(2025, 11, "2026-11-25"), "2025-11-01");
});
