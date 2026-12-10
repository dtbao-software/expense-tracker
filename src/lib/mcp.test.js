// Runs on plain Node (`pnpm test`), like the other src/lib tests.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mcpAddCommand, mcpUrl } from "./mcp.ts";

test("the MCP address is the server origin plus /mcp", () => {
  assert.equal(mcpUrl("https://chitieu.example.com"), "https://chitieu.example.com/mcp");
  assert.equal(mcpUrl("http://chitieu.local/"), "http://chitieu.local/mcp");
  assert.equal(mcpUrl("http://127.0.0.1:8787//"), "http://127.0.0.1:8787/mcp");
});

test("the Claude Code command carries the address and the bearer token", () => {
  assert.equal(
    mcpAddCommand("http://chitieu.local", "qlct_abc"),
    'claude mcp add --transport http chitieu http://chitieu.local/mcp --header "Authorization: Bearer qlct_abc"',
  );
});
