// Runs on plain Node (`pnpm test`), like quick-entry.test.js: Node 22.18+ strips the
// types from the imported .ts module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { auditTime, auditWho, dayLabel } from "./format.ts";

test("the selected day reads as today", () => {
  assert.equal(dayLabel("2026-11-24", "2026-11-24"), "Hôm nay");
});

test("the day before reads as yesterday", () => {
  assert.equal(dayLabel("2026-11-23", "2026-11-24"), "Hôm qua");
});

test("yesterday crosses month and year boundaries", () => {
  assert.equal(dayLabel("2026-02-28", "2026-03-01"), "Hôm qua");
  assert.equal(dayLabel("2025-12-31", "2026-01-01"), "Hôm qua");
});

test("any other day is written out as dd/mm/yyyy", () => {
  assert.equal(dayLabel("2026-11-22", "2026-11-24"), "22/11/2026");
  assert.equal(dayLabel("2026-11-25", "2026-11-24"), "25/11/2026");
});

test("a log time reads day/month/year hour:minute", () => {
  assert.equal(auditTime("2026-11-24 20:31:05"), "24/11/2026 20:31");
  assert.equal(auditTime("garbage"), "garbage");
});

test("a log row names who acted, and whose data when it was someone else's", () => {
  assert.equal(auditWho({ actorName: "an", ownerName: "an", via: "api" }), "an");
  assert.equal(auditWho({ actorName: "admin", ownerName: "binh", via: "api" }), "admin → binh");
  assert.equal(auditWho({ actorName: "admin", ownerName: null, via: "api" }), "admin");
  assert.equal(
    auditWho({ actorName: "CLI (máy chủ)", ownerName: "boss", via: "cli" }),
    "CLI (máy chủ) → boss",
  );
});

test("arrow keys in the date picker move by days across month and year ends", async () => {
  const { shiftDay } = await import("./format.ts");
  assert.equal(shiftDay("2026-11-25", 1), "2026-11-26");
  assert.equal(shiftDay("2026-11-25", -7), "2026-11-18");
  assert.equal(shiftDay("2026-11-30", 1), "2026-12-01");
  assert.equal(shiftDay("2026-12-31", 1), "2027-01-01");
  assert.equal(shiftDay("2026-03-01", -1), "2026-02-28");
  assert.equal(shiftDay("2028-03-01", -1), "2028-02-29");
});

test("compact amounts keep the zeros of whole tens of millions", async () => {
  const { compactVnd } = await import("./format.ts");
  assert.equal(compactVnd(10_000_000), "10tr");
  assert.equal(compactVnd(20_000_000), "20tr");
  assert.equal(compactVnd(100_000_000), "100tr");
  assert.equal(compactVnd(12_000_000), "12tr");
  assert.equal(compactVnd(1_000_000), "1tr");
  assert.equal(compactVnd(1_250_000), "1,25tr");
  assert.equal(compactVnd(2_500_000), "2,5tr");
  assert.equal(compactVnd(50_000), "50k");
  assert.equal(compactVnd(100_000), "100k");
  assert.equal(compactVnd(1_500), "1,5k");
});
