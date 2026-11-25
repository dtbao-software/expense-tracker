// Runs on plain Node (`pnpm test`): Node 22.18+ strips the types from the imported
// .ts module. Covers the pure half of the HTTP transport; the fetch itself is
// exercised against the real server.
import { test } from "node:test";
import assert from "node:assert/strict";
import { NETWORK_ERROR, apiPath, errorFromResponse } from "./http.ts";

test("paths are rooted at /api and every segment is encoded", () => {
  assert.equal(apiPath("months", 2026, 8), "/api/months/2026/8");
  assert.equal(apiPath("settings", "reminder time/x"), "/api/settings/reminder%20time%2Fx");
  assert.equal(apiPath("days", "2026-11-24", "total"), "/api/days/2026-11-24/total");
});

test("the server's own Vietnamese message wins", () => {
  assert.equal(
    errorFromResponse(400, JSON.stringify({ error: "Số tiền phải lớn hơn 0." })),
    "Số tiền phải lớn hơn 0.",
  );
  assert.equal(
    errorFromResponse(401, JSON.stringify({ error: "Sai tên tài khoản hoặc mật khẩu." })),
    "Sai tên tài khoản hoặc mật khẩu.",
  );
});

test("a dead origin behind Cloudflare reads as an unreachable server", () => {
  // 502/504 from a proxy, 530 from Cloudflare when the tunnel's origin is down;
  // their bodies are HTML pages, not our JSON.
  for (const status of [502, 503, 504, 530]) {
    assert.match(errorFromResponse(status, "<html>bad gateway</html>"), /Không kết nối được máy chủ/);
  }
});

test("an expired session without a body still says to log in again", () => {
  assert.match(errorFromResponse(401, ""), /đăng nhập lại/);
});

test("anything else names the status instead of showing raw HTML", () => {
  const text = errorFromResponse(500, "<html>oops</html>");
  assert.match(text, /500/);
  assert.doesNotMatch(text, /<html>/);
});

test("the network error is a plain Vietnamese sentence", () => {
  assert.match(NETWORK_ERROR, /^Không kết nối được máy chủ/);
});
