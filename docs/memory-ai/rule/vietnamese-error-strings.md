---
title: Errors Are Vietnamese Sentences
category: rule
order: 1
purpose: Every failure that can reach a user is a finished Vietnamese sentence, not a code.
status: active
updated: 2026-11-24
source: electron/db.js, electron/main.js:193-223, electron/main.js:268-278, electron/preload.cjs:13-17, src/lib/api.ts:103-108, src/App.tsx, src/components/ExpenseForm.tsx:194-223, src/components/Settings.tsx:84-92
confidence: confirmed
verified_at: 2026-11-24
keywords: errorText, ok error envelope, sqlErr, showErrorBox, role alert, setSetting
---

# Errors Are Vietnamese Sentences

> The main process throws an `Error` whose `message` is a finished Vietnamese sentence meant for direct display; anything else arriving at the renderer is a bug.

## The convention

Every error `electron/db.js` throws is `new Error(<Vietnamese sentence>)` — a
complete sentence a user can act on, never an error code, never an enum, never
English. Where it helps, the message names the offending value or path and suggests
the fix (the database-open failure names the path and suggests reinstalling
somewhere writable).

Internal failures are wrapped the same way: `sqlErr` formats any driver error as
*"Lỗi cơ sở dữ liệu: {e.message}"*. The Rust-era *"Cơ sở dữ liệu đang bị khóa."*
is gone with the mutex that produced it.

## Carrying the message across IPC

`ipcMain.handle` does **not** preserve a thrown message: it reaches the renderer as
`Error invoking remote method 'x': Error: <message>`, with the Vietnamese buried in
the middle. So the message is carried as data, not as a throw:

```
main.js   handle()  ->  { ok: false, error: e.message }
preload   call()    ->  throw new Error(result.error)
```

The renderer therefore sees exactly what Tauri's `invoke` used to reject with. This
envelope exists for this reason alone — it is not defensive plumbing to simplify
away. See [ipc-contract](../interface/ipc-contract.md).

One failure never reaches the renderer at all: a database that will not open
happens before any window exists, so it goes to `dialog.showErrorBox` and the app
exits with code 1.

## The renderer gate

`api.errorText(e)` is the one place a rejection is turned into display text.
Its documented invariant is exactly the rule above: a `string` rejection *is* the
message; an `Error` object contributes its `.message`; anything else falls back to a
generic Vietnamese "unknown error".

`App.tsx` routes its load and delete failures through it into an `error` string
rendered with `role="alert"`. `Settings.tsx` routes every failure through a local
`report()` helper that calls `errorText`, and renders the result in a shared
error/notice line with `role="status"`. `ExpenseForm.tsx` keeps its own `error`
string, rendered with `role="alert"`, and fills it with `api.errorText(err)` when a
save is rejected.

Do not format a main-process error inside a component — add it in `electron/db.js`,
or route the rejection through `errorText`.

**Exception: checks made before any call.** A component may set its own Vietnamese
message when it refuses input without calling the main process at all: the amount
and category checks in `ExpenseForm` and the blank-name check when adding a category
in `Settings`. Those strings are written in the component.

## Known violations

Fixed on 2026-11-24: `ExpenseForm` used to store `String(err)`, which rendered as
`"Error: <message>"`; it now goes through `errorText`.

Deliberately silent, not a violation: after a successful save the form writes the
remembered category with `setSetting` and swallows a failure — a convenience write
must not turn a saved expense into an error. The same goes for `hideWindow()` on
Esc. See [expense-entry-form](../behavior/expense-entry-form.md).

- 🟢 **The pending-input check is swallowed.** `App.tsx` calls `takePendingInput()`
  on mount with an empty `catch`, so a failure there shows nothing at all.
- 🟢 **Autostart reports no error of its own.** `setAutostart` / `isAutostart`
  surface no Vietnamese message on failure, because `app.setLoginItemSettings`
  reports none; the Settings screen's re-read is the only feedback.
- 🟢 **The reminder tick logs in English.** `safeTick` writes a failed tick to
  `console.error` — deliberately, since it is a developer signal with no
  user-facing surface.

## Consequences to keep in mind

- **Some messages are load-bearing for tests.** `electron/db.test.js` matches
  message substrings for the delete guard, missing rows and duplicate names (e.g.
  `/đã tồn tại/`), so rewording those can fail a test. That is intentional — see
  [testing-conventions](testing-conventions.md).
- **Rewording is a user-visible change.** Treat a message edit as a UI change, not a
  refactor.
- **There is no i18n layer.** The app is Vietnamese-only; the NSIS installer offers
  an English option (`installerLanguages` includes `en_US`), but the application
  itself does not.

## See also

- [ipc-contract](../interface/ipc-contract.md) — the exact strings per channel
- [expense-and-category-rules](../behavior/expense-and-category-rules.md)
