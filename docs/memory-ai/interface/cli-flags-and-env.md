---
title: CLI Flags and Environment Variables
category: interface
order: 4
purpose: Every flag the app accepts and every env var that changes how it runs or builds.
status: active
updated: 2026-11-24
source: src-tauri/src/lib.rs:41-43, src-tauri/src/lib.rs:93-96, src-tauri/src/reminder.rs:25-27, vite.config.ts:5-6, docs/scripts/build-run-dev.py:34, docs/scripts/build-run-dev.py:101-105, docs/scripts/build-run-dev.py:129-136
confidence: confirmed
verified_at: 2026-11-24
keywords: --autostart, AUTOSTART_FLAG, TAURI_DEV_HOST, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS, --remote-debugging-port, --cdp
---

# CLI Flags and Environment Variables

> The app understands exactly one flag, `--autostart`; everything else here belongs to the dev loop.

## Application flags

| Flag | Effect |
|---|---|
| `--autostart` | The window is **not** shown at startup — the app comes up hidden in the tray. |

`run()` decides with `std::env::args().any(|a| a == AUTOSTART_FLAG)`. The autostart
plugin is initialised with `Some(vec![AUTOSTART_FLAG])`, so the login entry Windows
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

- [app-startup](../behavior/app-startup.md) — what `--autostart` changes
- [build-scripts](../behavior/build-scripts.md)
- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
