---
title: Tauri Command Surface
category: interface
order: 1
purpose: Every command the webview may invoke, with arguments, return type and error strings.
status: active
updated: 2026-08-15
source: src-tauri/src/lib.rs:55-69, src-tauri/src/db.rs:393-472, src-tauri/src/reminder.rs:193-216, src/lib/api.ts:27-61
confidence: confirmed
keywords: list_month, add_expense, delete_expense, list_categories, add_category, update_category, delete_category, get_settings, set_setting, data_file_path, take_pending_input, is_autostart, set_autostart
---

# Tauri Command Surface

> Thirteen commands, registered in one `invoke_handler` call, every one returning `Result<_, String>` where the error is a finished Vietnamese sentence.

Registration order in `lib.rs`: the ten `db::` commands first, then the three
`reminder::` ones. `src/lib/api.ts` is the only caller.

## Expenses

| Command | Arguments | Returns |
|---|---|---|
| `list_month` | `year: i32, month: u32` | `MonthData` |
| `add_expense` | `amount: i64, category_id: i64, spent_on: String, note: Option<String>` | `i64` — the new row id |
| `delete_expense` | `id: i64` | `()` |

Errors: `list_month` rejects a month outside 1..=12 with
*"Tháng \"{month}\" không hợp lệ."* `add_expense` rejects a non-positive amount
(*"Số tiền phải lớn hơn 0."*), a malformed date (*"Ngày \"{date}\" không hợp lệ
(định dạng YYYY-MM-DD)."*) and an unknown category (*"Loại chi tiêu không tồn
tại."*); `note` defaults to `""` and is trimmed. `delete_expense` reports
*"Không tìm thấy khoản chi cần xóa."* when no row was affected.

## Categories

| Command | Arguments | Returns |
|---|---|---|
| `list_categories` | — | `Vec<Category>`, ordered by `sort_order, id` |
| `add_category` | `name: String, icon: Option<String>` | `i64` |
| `update_category` | `id: i64, name: String, icon: Option<String>` | `()` |
| `delete_category` | `id: i64` | `()` |

`add_category` trims the name, rejects an empty one (*"Tên loại chi tiêu không được
để trống."*) and a duplicate (*"Loại chi tiêu \"{name}\" đã tồn tại."*), and
assigns `sort_order = max + 1`. `update_category` applies the same validation and
reports *"Không tìm thấy loại chi tiêu cần sửa."* for an unknown id.
`delete_category` refuses while expenses still reference the category:
*"Không thể xóa: còn {n} khoản chi thuộc loại này…"*. See
[expense-and-category-rules](../behavior/expense-and-category-rules.md).

## Settings and paths

| Command | Arguments | Returns |
|---|---|---|
| `get_settings` | — | `BTreeMap<String, String>` |
| `set_setting` | `key: String, value: String` | `()` — upsert |
| `data_file_path` | — | `String` — the resolved `data.db` path |

`set_setting` is the **only** settings writer exposed; there is no reminder-specific
setter, so the frontend must know the literal key strings. See
[settings-store](../data/settings-store.md). `data_file_path` is the one command
that takes no `Db` state.

## Reminder and autostart

| Command | Arguments | Returns |
|---|---|---|
| `take_pending_input` | — | `bool` |
| `is_autostart` | — | `bool` |
| `set_autostart` | `enabled: bool` | `()` |

`take_pending_input` atomically swaps a flag to `false` and returns its previous
value — a one-shot "was an input request pending" read. See
[tauri-events](tauri-events.md). `is_autostart` / `set_autostart` wrap the autostart
plugin's `autolaunch()` handle and map its errors to Vietnamese strings.

## Argument naming across the boundary

Tauri converts snake_case Rust parameters to camelCase on the JS side, so
`src/lib/api.ts` passes `categoryId` and `spentOn` for `category_id` and
`spent_on`. Getting this wrong fails at runtime with a missing-argument error, not
at compile time.

## See also

- [rust-db-module-api](rust-db-module-api.md) — what sits behind these wrappers
- [vietnamese-error-strings](../rule/vietnamese-error-strings.md)
- [domain-types](../data/domain-types.md)
