---
title: Packaging, Install, and Webview Permissions
category: architecture
order: 3
purpose: How the app is bundled, where it installs, and what the webview is allowed to call.
status: active
updated: 2026-11-24
source: src-tauri/tauri.conf.json, src-tauri/capabilities/default.json, src-tauri/icons/icon.ico, src-tauri/src/lib.rs:118-133, src/lib/api.ts
confidence: inferred
verified_at: 2026-11-24
keywords: nsis, productName, mainBinaryName, com.dtbao.quanlychitieu, installMode currentUser, capabilities, core:default, opener:default, csp null
---

# Packaging, Install, and Webview Permissions

> One NSIS installer of about 3 MB that needs no admin rights, installing into a folder the user picks — which is also where the database ends up.

## Bundle

| Key | Value |
|---|---|
| `productName` | `Quản lý chi tiêu` — the installer name, Start menu and Add/Remove Programs entry |
| `mainBinaryName` | `quan-ly-chi-tieu` (equal to the Cargo package name) |
| `identifier` | `com.dtbao.quanlychitieu` |
| `bundle.targets` | `["nsis"]` — Windows only, no msi/deb/dmg |
| publisher / copyright | dtbao / "Copyright @ 2025 dtbao. All rights reserved." |
| short / long description | Vietnamese, describing the calendar, reminder and data-next-to-exe |
| `bundle.icon` | `icons/32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.icns`, `icon.ico` |

NSIS options: `installMode: currentUser` (no UAC prompt), `languages:
["Vietnamese", "English"]` with `displayLanguageSelector: true`, `compression:
lzma`.

**The identity is the released v0.1.0's on purpose** (owner decision,
2026-11-24): the same product name, binary name and identifier mean a new installer
upgrades the existing install in place, so the `data.db` beside the old exe is kept.
Renaming any of them would install a second app into a new folder with an empty
database. 🟡 That in-place upgrade has not been run against a real v0.1.0 install;
it follows from Tauri's NSIS template keying the install on these values.

The installer lands at
`src-tauri/target/release/bundle/nsis/Quản lý chi tiêu_<version>_x64-setup.exe`
(2.9 MB for 0.1.0, built 2026-11-24). 🟡 It defaults to installing under
`%LOCALAPPDATA%\Quản lý chi tiêu` (Tauri's per-user NSIS default; not set in this
repo), with a page letting the user choose elsewhere.

**Consequence worth knowing:** the SQLite file is written next to the installed
`.exe`, so an install into an admin-only folder such as `C:\Program Files` leaves
the app unable to write its data; `db::open` then fails with a Vietnamese message
naming the folder. See [sqlite-schema](../data/sqlite-schema.md).

## Window

A single window labelled `main` (the default label), titled "Quản lý chi tiêu",
1180×800 with a minimum of 960×640, centered, and **`visible: false` at creation** —
the app decides when to show it. See
[tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md).

## Icon set

`src-tauri/icons/` holds the desktop set (`32x32.png`, `128x128.png`,
`128x128@2x.png`, `icon.png`, `icon.ico`, `icon.icns`) plus ten Windows Store tile
assets (`Square*Logo.png`, `StoreLogo.png`). Only the five listed in `bundle.icon`
are used by the NSIS target. `icon.ico` carries six sizes (16, 24, 32, 48, 64,
256 — read from its header 2026-11-24). The window and the tray both use the app's
default window icon. See [app-icon-regeneration](../rule/app-icon-regeneration.md).

## Webview permissions

`src-tauri/capabilities/` contains exactly one file, `default.json`. It applies to
`windows: ["main"]` and grants exactly two permissions:

| Permission | Allows |
|---|---|
| `core:default` | the default-safe bundle of core Tauri APIs, including `event` listen |
| `opener:default` | opening a path or URL with the OS handler — `revealItemInDir` |

The app's own 14 `#[tauri::command]`s need no capability entry; they are allowed by
being registered in `generate_handler!`. There is deliberately **no**
notification, autostart or global-shortcut grant: those plugins are driven from
Rust, never from the webview. A plugin only earns a capability entry when JS calls
it — here only `opener` (`src/lib/api.ts` `revealDataFile`). Verified at runtime on
2026-11-24: `revealDataFile` and `hideWindow` both succeed with this file.

`app.security.csp` is explicitly `null`, i.e. Content-Security-Policy is disabled
for the webview. This is a deliberate relaxation; a rebuild should either keep it
consciously or tighten it on purpose.

## See also

- [tech-stack-and-layout](tech-stack-and-layout.md)
- [settings-screen](../behavior/settings-screen.md) — the one JS caller of `opener`
- [release-process](../rule/release-process.md)
