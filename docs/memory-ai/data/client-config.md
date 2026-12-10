---
title: Desktop Connection File (client.json)
category: data
order: 5
purpose: The shape, location and life cycle of the desktop app's only persisted state - the server URL, session token, user and reminder marker.
status: active
updated: 2026-12-10
source: src-tauri/src/client.rs:16-47, src-tauri/src/client.rs:142-194, src-tauri/src/client.rs:364-402, src-tauri/src/client.rs:473-496, src-tauri/src/lib.rs:36-38, docs/scripts/build-run-dev.py:91-100
confidence: confirmed
verified_at: 2026-11-24
keywords: client.json, ClientConfig, serverUrl, token, user, reminderLastFired, statementReminderFired, config_path, app_config_dir, dirs::config_dir, load_config, save_config, ConnectionInfo, com.dtbao.quanlychitieu
---

# Desktop Connection File (client.json)

> The desktop app persists exactly one file: a camelCase JSON `ClientConfig` with the server URL, the bearer token, the signed-in user and the reminder's per-machine marker.

## Location

`config_path(identifier)` = `dirs::config_dir()` / `<bundle identifier>` /
`client.json`, i.e. `%APPDATA%\com.dtbao.quanlychitieu\client.json` on Windows and
`$XDG_CONFIG_HOME` (or `~/.config`) `/com.dtbao.quanlychitieu/client.json` on Linux.
It is the folder Tauri's `app_config_dir()` names, computed with `dirs` so it is
known **before** the Tauri app exists (see [app-startup](../behavior/app-startup.md)).
If no config dir can be resolved it falls back to the temp dir.
`build-run-dev.py` derives the same path (reading `identifier` from
`tauri.conf.json`) to clear the marker for `--remind-now`.

## Shape

`ClientConfig`, `#[serde(rename_all = "camelCase", default)]` — every field is
optional on read:

| Field (JSON) | Type | Meaning |
|---|---|---|
| `serverUrl` | string | normalised base URL, no trailing slash (e.g. `https://chitieu.example.com`); `""` until the first sign-in |
| `token` | string \| null | the bearer session secret (64 hex chars); `null` when signed out |
| `user` | `{ id, username, isAdmin }` \| null | the account the token belongs to |
| `reminderLastFired` | string | `YYYY-MM-DD` of today's fire on this machine, or `""` |
| `statementReminderFired` | string | `YYYY-MM` of the last statement month this machine notified about, or `""`; absent in older files (serde default) — [statement-reminder](../behavior/statement-reminder.md) |

🟢 The token is stored in plain text in the user's profile; the server keeps only
its SHA-256. On Unix the file is written with mode `0600` (and an older, looser file
is tightened on the next write); on Windows the per-user config folder is already
private. Anyone who can read the file can act as that user until the session expires
or the password changes. The webview never sees the token.

## Life cycle

| Event | Change |
|---|---|
| start | `load_config`: missing or unparsable file → all defaults (no error) |
| `server_login` success | `serverUrl`, `token`, `user` written |
| an API call answers 401 | `token` and `user` cleared if the token is still the one that call sent (the URL stays) |
| `server_logout` | `token` and `user` cleared, URL kept so re-sign-in needs only the account |
| reminder fires | `reminderLastFired` = today |
| `reset_reminder_today` (reminder time changed) | `reminderLastFired` = `""` |
| statement notification shown | `statementReminderFired` = the due month |

Every change goes through `Client::update`, which mutates the in-memory copy under
a mutex and rewrites the whole file pretty-printed (`create_dir_all` first, `write_private`). Errors
are Vietnamese (*"Không lưu được cấu hình kết nối: …"*). There is no atomic
rename; a crash mid-write leaves a broken file that the next start reads as
defaults (signed out).

`connection_info` exposes `{ serverUrl, user }` to the frontend, with `user` only
when a token is present.

Tested by `config_round_trips_and_a_missing_or_broken_file_is_empty`.

## See also

- [desktop-server-connection](../behavior/desktop-server-connection.md)
- [settings-store](settings-store.md)
- [ipc-contract](../interface/ipc-contract.md)
