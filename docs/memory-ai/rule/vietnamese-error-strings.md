---
title: Errors Are Vietnamese Sentences
category: rule
order: 1
purpose: Every failure that can reach a user is a finished Vietnamese sentence, not a code.
status: active
updated: 2026-08-16
source: electron/db.js, electron/main.js:186-200, electron/preload.cjs:13-17, src/lib/api.ts
confidence: confirmed
keywords: errorText, ok error envelope, sqlErr, showErrorBox
---

# Errors Are Vietnamese Sentences

> The main process throws an `Error` whose `message` is a finished Vietnamese sentence meant for direct display; anything else arriving at the renderer is a bug.

## The convention

Every function in `electron/db.js` throws `new Error(<Vietnamese sentence>)` — a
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
exits.

## The single renderer gate

`api.errorText(e)` is the only place a rejection is turned into display text. Its
documented invariant is exactly the rule above: a `string` rejection *is* the
message; an `Error` object contributes its `.message`; anything else falls back to a
generic Vietnamese "unknown error". Every `catch` in `App.tsx` and `Settings.tsx`
funnels through it into one `error` state string rendered with `role="alert"`.

Do not format an error message inside a component — add it in `electron/db.js`, or
route it through `errorText`.

## Consequences to keep in mind

- **The messages are load-bearing for tests.** `electron/db.test.js` asserts on
  message substrings (e.g. `assert.throws(fn, /đã tồn tại/)`), so rewording a
  message can fail a test. That is intentional — see
  [testing-conventions](testing-conventions.md).
- **Rewording is a user-visible change.** Treat a message edit as a UI change, not a
  refactor.
- **There is no i18n layer.** The app is Vietnamese-only; the NSIS installer offers
  an English option, but the application itself does not.
- 🟡 **Two paths break the rule.** `setAutostart` / `isAutostart` surface no
  Vietnamese message on failure, because `app.setLoginItemSettings` reports none;
  the Settings screen's re-read is the only feedback. And `safeTick` logs a failed
  reminder tick to `console.error` in English — deliberately, since it is a
  developer signal with no user-facing surface.

## See also

- [ipc-contract](../interface/ipc-contract.md) — the exact strings per channel
- [expense-and-category-rules](../behavior/expense-and-category-rules.md)
