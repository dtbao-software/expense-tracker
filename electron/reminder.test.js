import assert from "node:assert/strict";
import { test } from "node:test";

import { dateKey, parseHhmm, shouldRemind } from "./reminder.js";

/** Local time, so the test reads the same clock the scheduler does. */
function at(s) {
  const [date, time] = s.split(" ");
  const [y, m, d] = date.split("-").map(Number);
  const [hh, mm] = time.split(":").map(Number);
  return new Date(y, m - 1, d, hh, mm, 0);
}

test("silent before the reminder time", () => {
  assert.ok(!shouldRemind(at("2026-08-14 19:59"), "20:00", false, ""));
});

test("fires at the time when nothing logged today", () => {
  assert.ok(shouldRemind(at("2026-08-14 20:00"), "20:00", false, ""));
  assert.ok(shouldRemind(at("2026-08-14 23:30"), "20:00", false, ""));
  // Yesterday's fire must not block today's.
  assert.ok(shouldRemind(at("2026-08-14 20:01"), "20:00", false, "2026-08-13"));
});

test("silent when something was logged today", () => {
  assert.ok(!shouldRemind(at("2026-08-14 20:00"), "20:00", true, ""));
  assert.ok(!shouldRemind(at("2026-08-14 23:59"), "20:00", true, ""));
});

test("fires only once per day", () => {
  assert.ok(!shouldRemind(at("2026-08-14 20:05"), "20:00", false, "2026-08-14"));
});

test("malformed time never fires", () => {
  for (const bad of ["", "20", "20:", ":00", "aa:bb", "25:00", "20:61"]) {
    assert.ok(
      !shouldRemind(at("2026-08-14 23:59"), bad, false, ""),
      `should not fire for ${JSON.stringify(bad)}`,
    );
  }
});

test("parses boundary times", () => {
  assert.equal(parseHhmm("00:00"), 0);
  assert.equal(parseHhmm("23:59"), 23 * 60 + 59);
  assert.equal(parseHhmm(" 07:05 "), 7 * 60 + 5);
});

test("dateKey stays on the local day", () => {
  // 00:30 local is the previous day in UTC for Vietnam; the key must not slip.
  assert.equal(dateKey(at("2026-08-14 00:30")), "2026-08-14");
  assert.equal(dateKey(at("2026-01-05 23:59")), "2026-01-05");
});
