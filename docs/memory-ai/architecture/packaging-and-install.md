---
title: Desktop Packaging, Install, and Webview Permissions
category: architecture
order: 3
purpose: How the desktop app is bundled for Windows and Linux, where it installs and keeps its state, and what the webview is allowed to call.
status: active
updated: 2026-11-24
source: src-tauri/tauri.conf.json, src-tauri/tauri.linux.conf.json, src-tauri/capabilities/default.json, src-tauri/icons/icon.ico, src-tauri/src/lib.rs:55-93, src-tauri/src/client.rs:142-150, src/lib/api.ts, package.json
confidence: inferred
verified_at: 2026-11-24
keywords: nsis, deb, appimage, tauri.linux.conf.json, productName, mainBinaryName, com.dtbao.quanlychitieu, installMode currentUser, capabilities, core:default, opener:default, csp null, longDescription
---

# Desktop Packaging, Install, and Webview Permissions

> The desktop app ships as a per-user NSIS installer on Windows and as `.deb` + `.AppImage` on Linux; it keeps no data of its own, only a `client.json` connection file in the user's config folder.

The server's packaging is separate — see [server-deployment](server-deployment.md).

## Bundle

| Key | Value |
|---|---|
| `productName` | `Quản lý chi tiêu` — installer name, Start menu, Add/Remove Programs |
| `mainBinaryName` | `quan-ly-chi-tieu` |
| `identifier` | `com.dtbao.quanlychitieu` — also the config folder name for `client.json` |
| `bundle.targets` | `["nsis"]` in `tauri.conf.json`; `src-tauri/tauri.linux.conf.json` overrides it to `["deb", "appimage"]` (Tauri merges the platform file automatically on Linux) |
| publisher / copyright | dtbao / "Copyright @ 2025 dtbao. All rights reserved." |
| `bundle.icon` | `icons/32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.icns`, `icon.ico` |

NSIS options: `installMode: currentUser` (no UAC prompt), languages Vietnamese and
English with a selector, `lzma` compression. The installer lands at
`target/release/bundle/nsis/Quản lý chi tiêu_<version>_x64-setup.exe` (root
`target/` since the workspace move); Linux bundles at
`target/release/bundle/deb/*.deb` and `target/release/bundle/appimage/*.AppImage`.

`bundle.longDescription` says the data lives on the user's server and is shared with
the web app (updated in `ee28799`; 0.1.0 said "ngay trong thư mục cài đặt").

**The identity is the released v0.1.0's on purpose** (owner decision): the same
product name, binary name and identifier make a new installer upgrade the old
install in place. Since 0.2.0 that no longer carries the data: installing 0.2.0
leaves the old `data.db` beside the old exe untouched, and the operator imports it
into a server account with `expense-server import-db` (see
[legacy-import](../behavior/legacy-import.md)). 🟡 The in-place upgrade over a real
v0.1.0 install has not been run.

## Where the desktop app keeps state

Only `client.json` (server URL, session token, signed-in user, the reminder's
per-machine marker) at `<OS config dir>/com.dtbao.quanlychitieu/client.json` —
`%APPDATA%` on Windows, `$XDG_CONFIG_HOME` or `~/.config` on Linux. See
[client-config](../data/client-config.md). Nothing is written next to the
executable any more, so installing into a read-only folder is no longer a problem.

## Window

A single window labelled `main`, titled "Quản lý chi tiêu", 1180×800 with a
minimum of 960×640, centered, `visible: false` at creation — the app decides when
to show it. See [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md).

## Icon set

`src-tauri/icons/` holds the desktop set plus ten Windows Store tiles; only the
five in `bundle.icon` are used. `icon.ico` carries 16, 24, 32, 48, 64 and 256 px.
The window and the tray use the default window icon. See
[app-icon-regeneration](../rule/app-icon-regeneration.md).

## Webview permissions

`src-tauri/capabilities/default.json` applies to `windows: ["main"]` and grants
`core:default` (including `event` listen, used for `open-input` and
`auth-required`) and `opener:default`.

🟢 **`opener` is now unused by the frontend.** The 0.1.0 "open data folder" button
(`revealDataFile` → `revealItemInDir`) was removed with the Settings data section;
nothing in `src/` imports `@tauri-apps/plugin-opener` any more. The crate
(`tauri-plugin-opener`, still initialised in `lib.rs`), the npm package and the
`opener:default` grant were left in place. Removing them is a deliberate,
separate change (the npm package is part of the Tauri minor pinning — see
[dependency-pinning](../rule/dependency-pinning.md)).

The app's own nine commands need no capability entry; they are allowed by being
registered in `generate_handler!` (see [ipc-contract](../interface/ipc-contract.md)).
Notification, autostart and global-shortcut are driven from Rust and have no
grant.

`app.security.csp` is `null` for the webview — a deliberate relaxation; the page
only runs the app's own bundle and never fetches from the network (its API calls go
through Rust). The server-served web app, by contrast, gets a strict CSP header.

## See also

- [tech-stack-and-layout](tech-stack-and-layout.md)
- [server-deployment](server-deployment.md)
- [release-process](../rule/release-process.md)
