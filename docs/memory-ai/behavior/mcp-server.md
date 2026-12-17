---
title: MCP Endpoint and Bank Statement Reconciliation
category: behavior
order: 19
purpose: How /mcp lets an AI assistant (Claude) read and fix an account's book with a personal access token, and how reconcile_statement matches a bank statement against it.
status: active
updated: 2026-12-17
source: crates/expense-server/src/mcp.rs, crates/expense-server/src/auth.rs, crates/expense-server/src/api.rs, crates/expense-server/src/lib.rs, crates/expense-server/tests/mcp.rs, crates/expense-core/src/reconcile.rs, crates/expense-core/src/store.rs, crates/expense-core/src/audit.rs, crates/expense-server/Cargo.toml, src/components/McpTokens.tsx, src/lib/mcp.ts, src/lib/mcp.test.js
confidence: confirmed
verified_at: 2026-12-10
keywords: /mcp, rmcp, StreamableHttpService, NeverSessionManager, ExpenseMcp, require_token, McpUser, access_tokens, access_token_user, new_access_token, ACCESS_TOKEN_PREFIX, qlct_, bearer_token, /api/account/tokens, list_categories, list_expenses, daily_totals, monthly_totals, reconcile_statement, add_expense, update_expense, delete_expense, Actor::mcp, VIA_MCP, StatementLine, ReconcileReport, day_window, MAX_DAY_WINDOW, statement_range, expenses_in_range, mcpAddCommand, McpTokensSection, list_incomes, kind
---

# MCP Endpoint and Bank Statement Reconciliation

> `POST /mcp` speaks the Model Context Protocol (Streamable HTTP, stateless, JSON
> responses) for the owner of a personal access token; Claude reads the bank
> statement file itself and sends its debit lines to `reconcile_statement`.

Asked for by the owner on 2026-12-10 ("AI hỗ trợ so sánh với sao kê" → "dùng MCP";
HTTP endpoint on the server; full read/add/edit/delete rights; no in-app statement
upload). Sample statement format (Techcombank-style xlsx): header row
`NGAY | DIEN GIAI | CHI TIET | NO | CO | SO DU`, dates `dd/mm/yyyy`, amounts as
`58,250,000` strings; NO = money out. The server never parses or stores it.

## Access tokens

- Table `access_tokens` (schema v3, [sqlite-schema](../data/sqlite-schema.md)):
  only the SHA-256 of the secret, a label (1–64 chars, trimmed), `created_at`,
  `last_used_at` (stamped by every successful lookup). No expiry.
- Secret: `qlct_` + 64 hex (`auth::new_access_token`), shown once by
  `POST /api/account/tokens {label}` → `{ id, label, token }`.
  `GET /api/account/tokens` lists without secrets; `DELETE /api/account/tokens/{id}`
  revokes (another user's id → 404). Create/revoke write `token.create` /
  `token.revoke` to the [audit log](../data/audit-log.md).
- `store::set_password_hash` deletes the account's tokens with its sessions, so a
  password change or reset ends them.
- **Separation:** sessions and tokens live in different tables. `/api` looks only
  at `sessions` (`AuthUser`), `/mcp` only at `access_tokens` (`require_token`,
  Bearer header only, never the cookie). Tested by
  `mcp_needs_an_access_token_not_a_session`.

## Endpoint

`mcp::router(state)` is merged into the app beside `/api`:
`route_service("/mcp", StreamableHttpService)` behind the `require_token`
middleware, which puts `McpUser(User)` into the request extensions; tools read it
from `RequestContext` → `http::request::Parts`. Missing/unknown token → 401 JSON
error + `WWW-Authenticate: Bearer`. Config: `NeverSessionManager`,
`legacy_session_mode(false)`, `json_response(true)`, no SSE keep-alive, and
`disable_allowed_hosts()` — rmcp's Host allow-list (anti DNS-rebinding for
unauthenticated local servers) is off because the server is reached as localhost,
`chitieu.local` and the tunnel hostname, and every request needs a token a
rebinding page cannot know. Server info: `expense-tracker` / crate version.

## Tools (all JSON text results, the owner's data only)

| Tool | Args | Effect |
|---|---|---|
| `list_categories` | — | `Category[]` of both sides, expense ones first, each with `kind` |
| `list_expenses` | `from, to` (≤ 366 days) | `Expense[]` oldest first, spending only |
| `list_incomes` | same | the same for income |
| `daily_totals` / `monthly_totals` | `from, to` | `PeriodTotal[]` (empty periods absent) |
| `reconcile_statement` | `lines[{date, amount, description?}]`, `day_window` (0–7, default 1) | `ReconcileReport`, read-only |
| `add_expense` | `amount, category_id, spent_on, note?` | `audit::add_expense`, returns the saved row |
| `update_expense` | `id` + any of `amount, category_id, spent_on, note` | merges with the stored row, `audit::update_expense` |
| `delete_expense` | `id` | `audit::remove_expense` |

The three write tools work on both sides: the category decides
([income-side](../data/income-side.md)). Totals and `reconcile_statement` read spending
only, so an income equal to a bank debit in amount and day is never matched with it
(`an_income_never_matches_a_bank_debit`).

A store refusal comes back as a tool error (`isError: true`) carrying the store's
Vietnamese sentence. Writes log with `Actor::mcp(user)` (via `mcp`), shown in the
admin log as "trợ lý AI (MCP)". The server instructions tell the assistant to send
only debit lines, normalise dates/amounts, and ask the owner before changing data.

## Reconciliation algorithm (`expense_core::reconcile`, pure)

1. `statement_range` validates (non-empty, ≤ 5000 lines, valid dates,
   0 < amount ≤ `MAX_AMOUNT`, window 0–7, span ≤ 366 days) and returns the
   first/last bank day.
2. The tool loads the owner's expenses for that range widened by `day_window`
   on both sides (`store::expenses_in_range`, uncapped).
3. One-to-one match by **equal amount**. Candidates per line come from a
   `(day, amount)` index in preference order. Greedy: pass 0 = same day; then
   offsets −1, +1, −2, +2 … up to the window (ledger day before the bank day
   first: card payments post late), lines visited by date. Then an
   augmenting-path pass (Kuhn) for lines still unmatched, so the matching is
   maximum: lines on days 10 and 12 with expenses on 11 and 13 both pair up
   instead of leaving a false pair (review finding, fixed in `1e39c6f`).
4. Report: `matched` (line, expense, `dayOffset` = expense day − bank day),
   `missingInLedger` (bank lines with no expense), `missingInStatement`
   (unmatched expenses **inside** the statement range: cash, another card, a
   typo), `dayDiffs` (days in range whose bank and book totals differ,
   `diff = bank − ledger`), `bankTotal`, `ledgerTotal`.

Day arithmetic uses `day_number` / `date_of` (civil-day algorithm, no chrono).

## UI

Settings → "Kết nối Claude (MCP)" (`McpTokensSection`): create with a label, the
secret and `claude mcp add --transport http chitieu <origin>/mcp --header
"Authorization: Bearer …"` (`mcpAddCommand`; origin = page origin, or the desktop
app's server URL) shown once with copy buttons; list with last use; revoke needs a
second press ("Bấm lần nữa để thu hồi").

## Verified (2026-12-10)

`cargo test -p expense-server --test mcp` (6 tests) and the reconcile unit tests.
Against a real local server with curl: `initialize`, `tools/list` (8 tools), 401
without token; the 31 debit lines of the sample statement reconciled (3 matched,
one at −1 day; a cash expense reported missing from the statement); after revoking
in the UI the token got 401. Not yet tried from a real Claude Code client.

## See also

- [rest-api](../interface/rest-api.md), [auth-and-sessions](auth-and-sessions.md)
- [statement-reminder](statement-reminder.md)
