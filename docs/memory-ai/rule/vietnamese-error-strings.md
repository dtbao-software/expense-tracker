---
title: Errors Are Vietnamese Sentences
category: rule
order: 1
purpose: Every failure that can reach a user is a finished Vietnamese sentence, not a code.
status: active
updated: 2026-08-15
source: src-tauri/src/db.rs, src-tauri/src/reminder.rs, src/lib/api.ts:63-68
confidence: confirmed
keywords: errorText, Result<_, String>, sql_err
---

# Errors Are Vietnamese Sentences

> Rust commands reject with a plain Vietnamese string meant for direct display; anything else arriving at the frontend is a bug.

## The convention

Every command returns `Result<_, String>`, and the `String` is a complete Vietnamese
sentence a user can act on — never an error code, never an enum, never English.
Where it helps, the message names the offending value or path and suggests the fix
(the database-open failure names the path and suggests reinstalling somewhere
writable).

Internal failures are wrapped the same way: `sql_err` formats any rusqlite error as
*"Lỗi cơ sở dữ liệu: {e}"*, and a poisoned mutex becomes *"Cơ sở dữ liệu đang bị
khóa."*.

## The single frontend gate

`api.errorText(e)` is the only place a rejection is turned into display text. Its
documented invariant is exactly the rule above: a `string` rejection *is* the
message; an `Error` object contributes its `.message`; anything else falls back to a
generic Vietnamese "unknown error". Every `catch` in `App.tsx` and `Settings.tsx`
funnels through it into one `error` state string rendered with `role="alert"`.

Do not format an error message inside a component — add it on the Rust side, or
route it through `errorText`.

## Consequences to keep in mind

- **The messages are load-bearing for tests.** Rust unit tests assert on message
  substrings (e.g. `.contains("đã tồn tại")`), so rewording a message can fail a
  test. That is intentional — see
  [testing-conventions](testing-conventions.md).
- **Rewording is a user-visible change.** Treat a message edit as a UI change, not a
  refactor.
- **There is no i18n layer.** The app is Vietnamese-only; the NSIS installer offers
  an English option, but the application itself does not.

## See also

- [tauri-commands](../interface/tauri-commands.md) — the exact strings per command
- [expense-and-category-rules](../behavior/expense-and-category-rules.md)
