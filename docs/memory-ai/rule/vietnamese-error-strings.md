---
title: Errors Are Vietnamese Sentences
category: rule
order: 1
purpose: Every failure that can reach a user is a finished Vietnamese sentence, not a code.
status: active
updated: 2026-11-24
source: src-tauri/src/db.rs, src-tauri/src/reminder.rs:198-226, src-tauri/src/lib.rs:35-69, src/lib/api.ts:85-90, src/App.tsx, src/components/ExpenseForm.tsx:194-223, src/components/Settings.tsx:84-92
confidence: confirmed
verified_at: 2026-11-24
keywords: errorText, Result String, sql_err, with_conn, role alert, setSetting, hideWindow
---

# Errors Are Vietnamese Sentences

> Every Rust command returns `Result<_, String>` where the error is a finished Vietnamese sentence meant for direct display; anything else arriving at the webview is a bug.

## The convention

Every error `db.rs` and `reminder.rs` return to the webview is a `String` holding a
complete sentence a user can act on — never an error code, never an enum, never
English. Where it helps, the message names the offending value or path and
suggests the fix (the database-open failure names the folder and suggests
reinstalling somewhere writable).

Internal failures are wrapped the same way: `sql_err` formats any rusqlite error as
*"Lỗi cơ sở dữ liệu: {e}"*; a poisoned connection mutex becomes *"Cơ sở dữ liệu
đang bị khóa."* (`with_conn!`); plugin failures in `hide_window`, `is_autostart`
and `set_autostart` are prefixed with a Vietnamese sentence before the detail.

## Carrying the message across IPC

Tauri rejects the `invoke` promise with the command's `Err` value itself, so the
webview receives the bare Vietnamese string — no wrapper, no `Error:` prefix.
Observed on 2026-11-24 for a duplicate category name (`typeof e === "string"`).
There is no envelope to maintain; see [ipc-contract](../interface/ipc-contract.md).

One failure never reaches the webview at all: a database that will not open (or
settings that cannot be seeded) fails in `run()` before the builder exists. `fatal`
shows that Vietnamese message in a native message box and exits — a release build
has no console — see [app-startup](../behavior/app-startup.md).

## The frontend gate

`api.errorText(e)` is the one place a rejection is turned into display text. A
`string` rejection *is* the message; an `Error` object contributes its `.message`;
anything else falls back to a generic Vietnamese "unknown error".

`App.tsx` routes its load and delete failures through it into an `error` string
rendered with `role="alert"`. `Settings.tsx` routes every failure through a local
`report()` helper that calls `errorText`, and renders the result in a shared
error/notice line with `role="status"`. `ExpenseForm.tsx` keeps its own `error`
string, rendered with `role="alert"`, and fills it with `api.errorText(err)` when a
save is rejected.

Do not format a backend error inside a component — add it in Rust, or route the
rejection through `errorText`.

**Exception: checks made before any call.** A component may set its own Vietnamese
message when it refuses input without calling Rust at all: the amount and category
checks in `ExpenseForm` and the blank-name check when adding a category in
`Settings`. Those strings are written in the component.

## Deliberately silent

Not violations, but worth knowing:

- after a successful save the form writes the remembered category with
  `setSetting` and swallows a failure — a convenience write must not turn a saved
  expense into an error; the same for `hideWindow()` on Esc. See
  [expense-entry-form](../behavior/expense-entry-form.md);
- `App.tsx` calls `takePendingInput()` on mount with an empty `catch`, so a failure
  there shows nothing;
- the reminder thread prints a failed tick to stderr in English
  (`reminder tick failed: …`), and a global-shortcut registration failure likewise
  — developer signals with no user-facing surface.

## Consequences to keep in mind

- **Some messages are load-bearing for tests.** The Rust tests match substrings for
  the delete guard (`"Không thể xóa"`) and duplicate names (`"đã tồn tại"`), so
  rewording those fails `cargo test`. That is intentional — see
  [testing-conventions](testing-conventions.md).
- **Rewording is a user-visible change.** Treat a message edit as a UI change, not
  a refactor.
- **There is no i18n layer.** The app is Vietnamese-only; the NSIS installer offers
  Vietnamese and English (`languages`), but the application itself does not.

## See also

- [ipc-contract](../interface/ipc-contract.md) — the exact strings per command
- [expense-and-category-rules](../behavior/expense-and-category-rules.md)
