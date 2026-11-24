---
title: CLI Flags and Environment Variables
category: interface
order: 4
purpose: Every flag the app accepts and every env var that changes how it runs or builds.
status: active
updated: 2026-11-24
source: electron/main.js:41, electron/main.js:266, electron/reminder.js:20, vite.config.ts, docs/scripts/build-run-dev.py:37, docs/scripts/build-run-dev.py:120, docs/scripts/build-run-dev.py:149, docs/scripts/build-run-dev.py:152
confidence: confirmed
verified_at: 2026-11-24
keywords: --autostart, AUTOSTART_FLAG, ELECTRON_RENDERER_URL, --remote-debugging-port
---

# CLI Flags and Environment Variables

> The app understands exactly one flag of its own, `--autostart`; everything else here is either Chromium's or the dev loop's.

## Application flags

| Flag | Effect |
|---|---|
| `--autostart` | The window is **not** shown at startup — the app comes up hidden in the tray. |

`main.js` decides with `process.argv.includes(AUTOSTART_FLAG)`. The same flag is
registered with Windows via `app.setLoginItemSettings({ args: ["--autostart"] })`,
so "started by the OS at login" and "started by the user" are distinguished by
argv alone. No other flag is parsed by the app.

Passing it by hand is now plain — `electron . --autostart`, or
`docs/scripts/build-run-dev.py --autostart`. The Tauri build needed a double
separator (`tauri dev -- -- --autostart`); that quirk is gone.

## Chromium flags that pass through

Anything Electron/Chromium recognises works on the command line, because the app
parses argv only for its own flag. The one in routine use:

| Flag | Effect |
|---|---|
| `--remote-debugging-port=<PORT>` | Exposes CDP so DevTools (or a script) can attach to the renderer. `build-run-dev.py --cdp[=PORT]` appends it, default 9222. |

This replaces `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, which the WebView2-based
Tauri build needed as an environment variable.

## Environment variables

| Variable | Read by | Effect |
|---|---|---|
| `ELECTRON_RENDERER_URL` | `electron/main.js` | The dev-server URL to load when the app is not packaged. Unset → `http://localhost:1430`. Ignored entirely when `app.isPackaged` is true. |

`TAURI_DEV_HOST` is gone; `vite.config.ts` no longer reads any environment
variable.

## See also

- [app-startup](../behavior/app-startup.md) — what `--autostart` changes
- [build-scripts](../behavior/build-scripts.md)
- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
