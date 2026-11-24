---
title: IPC Contract
category: interface
order: 1
purpose: Every channel the renderer may call, with arguments, return type and error strings.
status: active
updated: 2026-11-24
source: electron/main.js:207-249, electron/preload.cjs, src/lib/api.ts, electron/db.js
confidence: confirmed
verified_at: 2026-11-24
keywords: window.api, list-month, add-expense, delete-expense, list-categories, add-category, update-category, delete-category, get-settings, set-setting, data-file-path, reveal-data-file, take-pending-input, hide-window, hideWindow, is-autostart, set-autostart, contextBridge
---

# IPC Contract

> Fifteen `ipcMain.handle` channels, every one returning the same `{ ok, value } | { ok, error }` envelope, where the error is a finished Vietnamese sentence; `window.api` exposes sixteen functions (fifteen invoke wrappers plus `onOpenInput`).

Three layers, each a thin wrapper on the one below:

| Layer | File | Names look like |
|---|---|---|
| React | `src/lib/api.ts` | `listMonth(year, month)` |
| bridge | `electron/preload.cjs` → `window.api` | `listMonth(year, month)` |
| main | `electron/main.js` → `ipcMain.handle` | `"list-month"` |

Channel ids are **kebab-case**; the JS functions on both sides are camelCase.
`src/lib/api.ts` is the only module in `src/` allowed to touch `window.api`.

## The envelope

`ipcMain.handle` mangles a thrown error into
`Error invoking remote method 'x': Error: <message>`, which would bury the
Vietnamese text the UI is meant to show. So every handler is wrapped by `handle()`
in `main.js`, which catches and returns `{ ok: false, error: e.message }`, and
`call()` in the preload rethrows it as a plain `Error`. The renderer therefore sees
exactly what Tauri's `invoke` used to reject with, and
`api.errorText(e)` needs no change.

The envelope normalises a handler's `undefined` result to `null` (`?? null` in
`handle()`, `main.js:218`), so a handler returning nothing resolves to `null`.

## Expenses

| Channel | `window.api` | Arguments | Returns |
|---|---|---|---|
| `list-month` | `listMonth` | `year: number, month: number` | `MonthData` |
| `add-expense` | `addExpense` | one object `{ amount, categoryId, spentOn, note? }` | `number` — the new row id |
| `delete-expense` | `deleteExpense` | `id: number` | `null` |

Errors: `list-month` rejects a month outside 1–12 with
*"Tháng \"{month}\" không hợp lệ."* `add-expense` rejects a non-positive or
non-integer amount (*"Số tiền phải lớn hơn 0."*), a malformed or impossible date
(*"Ngày \"{date}\" không hợp lệ (định dạng YYYY-MM-DD)."*) and an unknown category
(*"Loại chi tiêu không tồn tại."*); `note` defaults to `""` and is trimmed.
`delete-expense` reports *"Không tìm thấy khoản chi cần xóa."* when no row was
affected.

**`add-expense` takes a single object**, unlike every other multi-argument channel,
because `App.tsx` already builds that object. The others take positional arguments.

## Categories

| Channel | `window.api` | Arguments | Returns |
|---|---|---|---|
| `list-categories` | `listCategories` | — | `Category[]`, ordered by `sort_order, id` |
| `add-category` | `addCategory` | `name: string, icon?: string` | `number` |
| `update-category` | `updateCategory` | `id: number, name: string, icon?: string` | `null` |
| `delete-category` | `deleteCategory` | `id: number` | `null` |

`add-category` trims the name, rejects an empty one (*"Tên loại chi tiêu không được
để trống."*) and a duplicate (*"Loại chi tiêu \"{name}\" đã tồn tại."*), and
assigns `sort_order = max + 1`. `update-category` applies the same validation and
reports *"Không tìm thấy loại chi tiêu cần sửa."* for an unknown id.
`delete-category` refuses while expenses still reference the category:
*"Không thể xóa: còn {n} khoản chi thuộc loại này…"*, and reports *"Không tìm thấy
loại chi tiêu cần xóa."* for an unknown id. See
[expense-and-category-rules](../behavior/expense-and-category-rules.md).

## Settings and paths

| Channel | `window.api` | Arguments | Returns |
|---|---|---|---|
| `get-settings` | `getSettings` | — | `Record<string, string>` |
| `set-setting` | `setSetting` | `key: string, value: string` | `null` — upsert |
| `data-file-path` | `dataFilePath` | — | `string` — the resolved `data.db` path |
| `reveal-data-file` | `revealDataFile` | — | `null` |

`set-setting` is the **only** settings writer exposed; there is no reminder-specific
setter, so the renderer must know the literal key strings. See
[settings-store](../data/settings-store.md).

`reveal-data-file` deliberately **takes no path**. It calls
`shell.showItemInFolder(dbPath())` with the path the main process computes itself,
so the renderer cannot ask Explorer to open an arbitrary location. This is a
tightening over the Tauri build, where the Settings screen passed the path it had
been handed into `revealItemInDir`.

## Window, reminder and autostart

| Channel | `window.api` | Arguments | Returns |
|---|---|---|---|
| `take-pending-input` | `takePendingInput` | — | `boolean` |
| `hide-window` | `hideWindow` | — | `null` |
| `is-autostart` | `isAutostart` | — | `boolean` |
| `set-autostart` | `setAutostart` | `enabled: boolean` | `null` |

`take-pending-input` reads a flag and clears it — a one-shot "was an input request
pending" read. See [renderer-events](renderer-events.md).

`hide-window` calls `win?.hide()` — the same hide the window's X button gets, so
the app stays in the tray and the scheduler keeps running. The entry form calls it
on Esc over an empty form (see
[expense-entry-form](../behavior/expense-entry-form.md)). It exists because
`window.close()` from the renderer is **not** equivalent: verified on 2026-11-24, a
renderer-initiated `window.close()` destroyed the page instead of reaching the
hide-on-close handler — the CDP page target vanished and, after the window was shown
again, it had no live page. Never close the window from the renderer.

`is-autostart` /
`set-autostart` wrap `app.getLoginItemSettings` / `app.setLoginItemSettings` with
`args: ["--autostart"]`.

⚠️ Unlike the Rust versions, these two do not throw a Vietnamese message on
failure — Electron's login-item API does not report one. A registry failure is
silent.

## Not a channel: `onOpenInput`

`window.api.onOpenInput(handler)` is the one entry that is not an invoke. It
registers an `ipcRenderer.on("open-input", …)` listener and **returns the
unsubscribe function**, so a React effect can `return api.onOpenInput(cb)`
directly. See [renderer-events](renderer-events.md).

## See also

- [db-module-api](db-module-api.md) — what sits behind these handlers
- [vietnamese-error-strings](../rule/vietnamese-error-strings.md)
- [domain-types](../data/domain-types.md)
