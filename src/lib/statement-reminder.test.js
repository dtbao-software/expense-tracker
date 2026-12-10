// Runs on plain Node (`pnpm test`): when the app asks for last month's bank statement.
import { test } from "node:test";
import assert from "node:assert/strict";
import { reminderDay, statementDue } from "./statement-reminder.ts";

test("a new account is reminded from the 1st about last month", () => {
  assert.equal(statementDue({}, "2026-12-01"), "2026-11");
  assert.equal(statementDue({}, "2026-12-20"), "2026-11");
});

test("before the chosen day there is nothing to do yet", () => {
  const s = { statement_reminder_day: "5" };
  assert.equal(statementDue(s, "2026-12-04"), null);
  assert.equal(statementDue(s, "2026-12-05"), "2026-11");
});

test("once last month is marked reconciled, the reminder is quiet until next month", () => {
  const s = { statement_reconciled: "2026-11" };
  assert.equal(statementDue(s, "2026-12-15"), null);
  assert.equal(statementDue(s, "2027-01-01"), "2026-12");
});

test("January asks about December of the year before", () => {
  assert.equal(statementDue({ statement_reconciled: "2026-11" }, "2027-01-03"), "2026-12");
});

test("switched off, it never asks", () => {
  assert.equal(statementDue({ statement_reminder_enabled: "0" }, "2026-12-20"), null);
});

test("the day is clamped to 1-28 so every month has it; junk falls back to 1", () => {
  assert.equal(reminderDay({ statement_reminder_day: "31" }), 28);
  assert.equal(reminderDay({ statement_reminder_day: "0" }), 1);
  assert.equal(reminderDay({ statement_reminder_day: "abc" }), 1);
  assert.equal(reminderDay({}), 1);
  assert.equal(statementDue({ statement_reminder_day: "31" }, "2027-02-28"), "2027-01");
});
