---
title: IPC Contract
category: interface
order: 1
purpose: Every command the webview may invoke, with arguments, return type and error strings, and the api.ts function that wraps it.
status: active
updated: 2026-11-24
source: src-tauri/src/lib.rs:118-133, src-tauri/src/db.rs:387-479, src-tauri/src/reminder.rs:189-226, src/lib/api.ts:30-90
confidence: confirmed
verified_at: 2026-11-24
keywords: invoke, generate_handler, list_month, add_expense, delete_expense, list_categories, add_category, update_category, delete_category, get_settings, set_setting, data_file_path, take_pending_input, hide_window, is_autostart, set_autostart, revealItemInDir, revealDataFile, onOpenInput, errorText
---

# IPC Contract

> Fourteen `#[tauri::command]`s registered in one `generate_handler!` call, every fallible one returning `Result<_, String>` where the error is a finished Vietnamese sentence; `src/lib/api.ts` is their only caller.

Registration order in `lib.rs`: the ten `db::` commands, then the four
`reminder::` ones (`take_pending_input`, `hide_window`, `is_autostart`,
`set_autostart`). Plus one Rust → webview event, `open-input`, covered in
[renderer-events](renderer-events.md). No capability entry is needed for the app's
own commands — see [packaging-and-install](../architecture/packaging-and-install.md).

## Expenses

| Command | `api.ts` | Arguments | Returns |
|---|---|---|---|
| `list_month` | `listMonth` | `year: i32, month: u32` | `MonthData` |
| `add_expense` | `addExpense` | `amount: i64, category_id: i64, spent_on: String, note: Option<String>` | `i64` — the new row id |
| `delete_expense` | `deleteExpense` | `id: i64` | `()` |

Errors: `list_month` rejects a month outside 1..=12 with
*"Tháng \"{month}\" không hợp lệ."* `add_expense` rejects a non-positive amount
(*"Số tiền phải lớn hơn 0."*), a malformed or non-existent date (*"Ngày \"{date}\"
không hợp lệ (định dạng YYYY-MM-DD)."*) and an unknown category (*"Loại chi tiêu
không tồn tại."*); a missing `note` becomes `""` in the wrapper and is trimmed in
`insert_expense`. `delete_expense` reports *"Không tìm thấy khoản chi cần xóa."*
when no row was affected.

## Categories

| Command | `api.ts` | Arguments | Returns |
|---|---|---|---|
| `list_categories` | `listCategories` | — | `Vec<Category>`, ordered by `sort_order, id` |
| `add_category` | `addCategory` | `name: String, icon: Option<String>` | `i64` |
| `update_category` | `updateCategory` | `id: i64, name: String, icon: Option<String>` | `()` |
| `delete_category` | `deleteCategory` | `id: i64` | `()` |

`add_category` trims the name, rejects an empty one (*"Tên loại chi tiêu không được
để trống."*) and a duplicate (*"Loại chi tiêu \"{name}\" đã tồn tại."* — observed
through the real bridge on 2026-11-24, arriving as a plain string with no `Error:`
prefix), and assigns `sort_order = max + 1`. `update_category` applies the same
validation and reports *"Không tìm thấy loại chi tiêu cần sửa."* for an unknown id.
`delete_category` refuses while expenses still reference the category
(*"Không thể xóa: còn {n} khoản chi thuộc loại này…"*) and reports *"Không tìm thấy
loại chi tiêu cần xóa."* for an unknown id. See
[expense-and-category-rules](../behavior/expense-and-category-rules.md).

## Settings and paths

| Command | `api.ts` | Arguments | Returns |
|---|---|---|---|
| `get_settings` | `getSettings` | — | `BTreeMap<String, String>` → `Record<string, string>` |
| `set_setting` | `setSetting` | `key: String, value: String` | `()` — upsert |
| `data_file_path` | `dataFilePath` | — | `String` — the resolved `data.db` path |

`set_setting` is the **only** settings writer; there is no reminder-specific
setter, so the frontend must know the literal key strings. See
[settings-store](../data/settings-store.md). `data_file_path` is the one command
that takes no `Db` state.

`revealDataFile` is **not** a command: `api.ts` resolves the path with
`dataFilePath()` and hands it to the opener plugin's `revealItemInDir`, which
Explorer opens on the file. That is the one plugin call the webview makes, hence
the `opener:default` capability.

## Window, reminder and autostart

| Command | `api.ts` | Arguments | Returns |
|---|---|---|---|
| `take_pending_input` | `takePendingInput` | — | `bool` |
| `hide_window` | `hideWindow` | — | `()`; error *"Không ẩn được cửa sổ: …"* |
| `is_autostart` | `isAutostart` | — | `bool` |
| `set_autostart` | `setAutostart` | `enabled: bool` | `()` |

`take_pending_input` atomically swaps a flag to `false` and returns its previous
value — a one-shot "was an input request pending" read. See
[renderer-events](renderer-events.md). `hide_window` hides the `main` window, the
same effect as its X button; the entry form calls it on Esc over an empty form (the
frontend never closes the window itself — see
[tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md)). Verified on
2026-11-24: the window disappears while the page stays loaded. `is_autostart` /
`set_autostart` wrap the autostart plugin's `autolaunch()` handle and map its errors
to Vietnamese strings.

Every `db::` command takes the shared connection through `with_conn!`, whose only
own error is *"Cơ sở dữ liệu đang bị khóa."* (a poisoned mutex).

## Argument naming and errors across the boundary

Tauri maps camelCase JS argument keys onto snake_case Rust parameters, so
`api.ts` passes `categoryId` and `spentOn` for `category_id` and `spent_on`. Getting
this wrong fails at runtime with a missing-argument error, not at compile time —
the command names and keys in `api.ts` are hand-written strings.

A rejected command rejects the `invoke` promise with the Rust `String` itself.
`errorText` returns a string error unchanged (and an `Error`'s message, or a
generic Vietnamese fallback, for anything else), so components display the sentence
as written. See [vietnamese-error-strings](../rule/vietnamese-error-strings.md).

## See also

- [db-module-api](db-module-api.md) — what sits behind the `db::` wrappers
- [renderer-events](renderer-events.md)
- [domain-types](../data/domain-types.md)
