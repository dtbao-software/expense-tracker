// Runs on plain Node (`pnpm test`): the pure helpers behind the Stats tab.
import { test } from "node:test";
import assert from "node:assert/strict";
import { axisLabels, fillDays, fillMonths, niceMax, rangeFor, summarize } from "./stats.ts";

const TODAY = "2026-12-10";

test("one month is the month on screen: data up to today, drawn to the month's end", () => {
  assert.deepEqual(rangeFor("1m", 2026, 12, TODAY), { from: "2026-12-01", to: "2026-12-10", end: "2026-12-31", by: "day" });
  assert.deepEqual(rangeFor("1m", 2026, 11, TODAY), { from: "2026-11-01", to: "2026-11-30", end: "2026-11-30", by: "day" });
  assert.deepEqual(rangeFor("1m", 2024, 2, TODAY), { from: "2024-02-01", to: "2024-02-29", end: "2024-02-29", by: "day" });
});

test("3, 6 and 12 months are whole calendar months ending at the month on screen", () => {
  assert.deepEqual(rangeFor("3m", 2026, 12, TODAY), { from: "2026-10-01", to: "2026-12-10", end: "2026-12-31", by: "day" });
  assert.deepEqual(rangeFor("6m", 2026, 11, TODAY), { from: "2026-06-01", to: "2026-11-30", end: "2026-11-30", by: "day" });
  assert.deepEqual(rangeFor("3m", 2026, 2, TODAY), { from: "2025-12-01", to: "2026-02-28", end: "2026-02-28", by: "day" });
  // A leap year of days is 366, still inside the server's per-day limit.
  assert.deepEqual(rangeFor("12m", 2024, 12, TODAY), { from: "2024-01-01", to: "2024-12-31", end: "2024-12-31", by: "day" });
});

test("the year view is twelve months ending at the month on screen, per month", () => {
  assert.deepEqual(rangeFor("year", 2026, 12, TODAY), { from: "2026-01-01", to: "2026-12-10", end: "2026-12-31", by: "month" });
  assert.deepEqual(rangeFor("year", 2026, 3, TODAY), { from: "2025-04-01", to: "2026-03-31", end: "2026-03-31", by: "month" });
});

test("a month entirely after today is still shown whole (and empty)", () => {
  assert.deepEqual(rangeFor("1m", 2027, 1, TODAY), { from: "2027-01-01", to: "2027-01-31", end: "2027-01-31", by: "day" });
});

test("days with nothing spent are filled with 0, across a month end", () => {
  const filled = fillDays("2026-11-29", "2026-12-02", [
    { period: "2026-11-30", total: 50_000 },
    { period: "2026-12-02", total: 7_000 },
  ]);
  assert.deepEqual(filled, [
    { period: "2026-11-29", total: 0 },
    { period: "2026-11-30", total: 50_000 },
    { period: "2026-12-01", total: 0 },
    { period: "2026-12-02", total: 7_000 },
  ]);
  assert.equal(fillDays("2024-01-01", "2024-12-31", []).length, 366);
});

test("months with nothing spent are filled with 0, across a year end", () => {
  const filled = fillMonths("2025-11-01", "2026-02-10", [{ period: "2025-12", total: 9 }]);
  assert.deepEqual(
    filled.map((p) => [p.period, p.total]),
    [
      ["2025-11", 0],
      ["2025-12", 9],
      ["2026-01", 0],
      ["2026-02", 0],
    ],
  );
});

test("the axis top is a round number at or above the largest bar", () => {
  assert.equal(niceMax(0), 0);
  assert.equal(niceMax(87_000), 100_000);
  assert.equal(niceMax(132_000), 200_000);
  assert.equal(niceMax(230_000), 250_000);
  assert.equal(niceMax(400_000), 500_000);
  assert.equal(niceMax(1_000_000), 1_000_000);
  assert.equal(niceMax(58_250_000), 100_000_000);
});

test("the summary gives total, average per bar and the largest bar", () => {
  const s = summarize([
    { period: "2026-12-01", total: 10 },
    { period: "2026-12-02", total: 0 },
    { period: "2026-12-03", total: 50 },
  ]);
  assert.deepEqual(s, { total: 60, average: 20, peak: { period: "2026-12-03", total: 50 } });
  assert.deepEqual(summarize([]), { total: 0, average: 0, peak: null });
  assert.equal(summarize([{ period: "2026-12-01", total: 0 }]).peak, null);
});

test("axis labels: weekly marks for a month, month names for longer ranges", () => {
  const month = fillDays("2026-11-01", "2026-11-30", []);
  assert.deepEqual(
    axisLabels(month, "day").map((l) => [l.index, l.text]),
    [
      [0, "1/11"],
      [7, "8/11"],
      [14, "15/11"],
      [21, "22/11"],
      [28, "29/11"],
    ],
  );
  const quarter = fillDays("2026-10-01", "2026-12-10", []);
  assert.deepEqual(
    axisLabels(quarter, "day").map((l) => [l.index, l.text]),
    [
      [0, "T10"],
      [31, "T11"],
      [61, "T12"],
    ],
  );
  const year = fillDays("2026-01-01", "2026-12-31", []);
  // Every other month, so twelve labels do not crowd a phone.
  assert.deepEqual(
    axisLabels(year, "day").map((l) => l.text),
    ["T1", "T3", "T5", "T7", "T9", "T11"],
  );
  const months = fillMonths("2025-12-01", "2026-11-30", []);
  assert.deepEqual(
    axisLabels(months, "month").map((l) => l.text),
    ["T12/25", "T2", "T4", "T6", "T8", "T10"],
  );
});
