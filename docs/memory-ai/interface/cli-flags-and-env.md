---
title: CLI Flags and Environment Variables
category: interface
order: 4
purpose: The desktop app's one flag and every env var that changes how the app runs or builds; the server's CLI is a separate doc.
status: active
updated: 2026-11-24
source: src-tauri/src/lib.rs:40-42, src-tauri/src/lib.rs:58-61, src-tauri/src/reminder.rs:28-30, vite.config.ts:5-6, docs/scripts/build-run-dev.py:44, docs/scripts/build-run-dev.py:203-213
confidence: confirmed
verified_at: 2026-11-24
keywords: --autostart, AUTOSTART_FLAG, TAURI_DEV_HOST, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS, --remote-debugging-port, --cdp
---

# CLI Flags and Environment Variables

> The desktop app understands exactly one flag, `--autostart`; everything else here belongs to the dev loop. The server's subcommands and flags are in [server-cli](server-cli.md).

## Application flags

| Flag | Effect |
|---|---|
| `--autostart` | The window is **not** shown at startup — the app comes up hidden in the tray. |

`run()` decides with `std::env::args().any(|a| a == AUTOSTART_FLAG)`. The autostart
plugin is initialised with `Some(vec![AUTOSTART_FLAG])`, so the login entry the OS
runs carries the flag: "started by the OS" and "started by the user" are
distinguished by argv alone. No other flag is parsed anywhere in the binary.

Passing it by hand through the dev loop needs a double separator —
`tauri dev -- -- --autostart` — because `tauri dev` consumes the first `--` for
cargo. `docs/scripts/build-run-dev.py --autostart` does this for you.

## Environment variables

| Variable | Read by | Effect |
|---|---|---|
| `TAURI_DEV_HOST` | `vite.config.ts` | Binds the dev server to that host and switches HMR to an explicit `ws` channel on port 1431. Unset → loopback with default HMR. |
| `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` | WebView2 runtime | `build-run-dev.py --cdp[=PORT]` sets it to `--remote-debugging-port=<PORT>` (default 9222) so DevTools or a CDP script can attach to the running webview. Used for the 2026-11-24 verification runs. |

Neither is read by Rust code — both act on layers underneath it.

## See also

- [server-cli](server-cli.md) — `expense-server serve|create-user|reset-password|import-db`

- [app-startup](../behavior/app-startup.md) — what `--autostart` changes
- [build-scripts](../behavior/build-scripts.md)
- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
