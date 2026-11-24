---
title: Packaging, Install, and Renderer Sandbox
category: architecture
order: 3
purpose: How the app is bundled, where it installs, and what the renderer is allowed to reach.
status: active
updated: 2026-11-24
source: electron-builder.yml, electron/main.js, electron/preload.cjs, electron/icons/, build/icon.ico, README.md
confidence: confirmed
verified_at: 2026-11-24
keywords: electron-builder, nsis, expense-tracker, com.dtbao.quanlychitieu, productName, perMachine false, asar, contextIsolation, sandbox, executableName
---

# Packaging, Install, and Renderer Sandbox

> One NSIS installer that needs no admin rights, installing into a folder the user picks — which is also where the database ends up.

## Bundle

Everything is in `electron-builder.yml`; `package.json` carries only `name`,
`version`, `description`, `author` and `main`, which electron-builder reads from
there.

| Key | Value |
|---|---|
| `appId` | `com.dtbao.quanlychitieu` (unchanged from the Tauri identifier) |
| `productName` | `expense-tracker` — Add/Remove Programs, Start menu, install folder |
| `win.executableName` | `expense-tracker` |
| `nsis.shortcutName` | `expense-tracker` |
| `win.target` | `nsis` — Windows only |
| `win.icon` | `build/icon.ico` |
| `directories.output` | `release/` |
| `directories.buildResources` | `build/` |
| copyright | "Copyright @ 2025 dtbao. All rights reserved." |

`files` is `dist/**`, `electron/**`, `package.json` — **no `node_modules`**. The
main process imports nothing but `electron` and Node built-ins, so there is
genuinely nothing else to ship. Everything listed goes into `app.asar`; nothing is
unpacked, because there is no native addon to unpack.

NSIS options: `oneClick: false`, `perMachine: false` (no UAC prompt),
`allowToChangeInstallationDirectory: true`, `deleteAppDataOnUninstall: false`,
`installerLanguages: [vi_VN, en_US]` with `displayLanguageSelector: true`,
`artifactName: ${name}-${version}-setup.${ext}`.

The installer lands at `release/expense-tracker-<version>-setup.exe`. The suggested
install folder is not set in this repo: it is electron-builder's per-user NSIS
default — the previous install location if the registry has one, otherwise the
user's per-user Programs folder (normally `%LOCALAPPDATA%\Programs`) plus the app
name. `allowToChangeInstallationDirectory` adds the page that lets the user choose
elsewhere.

**The Windows-facing name and the in-app name differ on purpose.** Windows sees
`expense-tracker` everywhere — shortcut, uninstall entry, folder, `.exe`. The
interface stays Vietnamese: the window title, the tray tooltip and the notification
title all read "Quản lý chi tiêu", hard-coded in `main.js` and `index.html`, and
none of them is derived from `productName`. Renaming one does not rename the other.

**The artifact name is a contract.** Both `docs/scripts/build-release.py` and the
`release.yml` workflow glob for `*-setup.exe`; renaming the pattern breaks both.

**Consequence worth knowing:** the SQLite file is written next to the installed
`.exe`, so an install into an admin-only folder such as `C:\Program Files` leaves
the app unable to write its data — reported as a Vietnamese dialog at startup, not
a silent crash. See [sqlite-schema](../data/sqlite-schema.md).

## Window

A single `BrowserWindow` titled "Quản lý chi tiêu" (the in-app name, not
`productName`), 1180×800 with a minimum of
960×640, centered, and **`show: false` at creation** — the app decides when to show
it. The application menu is removed entirely (`Menu.setApplicationMenu(null)`),
which matches the Tauri build having no menu; the side effect is that the default
accelerators (Ctrl+R, F12) are gone too. See
[tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md).

## Icon set

| File | Size | Used by |
|---|---|---|
| `build/icon.ico` | 6 sizes, 16–256 | the installer and the `.exe` resource |
| `electron/icons/icon.png` | 512×512 | `BrowserWindow.icon` and the notification |
| `electron/icons/tray.png` | 32×32 | the `Tray` |

The window/tray icons live under `electron/` and not `build/` on purpose:
`build/` is electron-builder's own resource directory and is **not** copied into
the app, so an icon the running app needs must ship inside `files`. See
[app-icon-regeneration](../rule/app-icon-regeneration.md).

## Renderer sandbox

There is no capability file to grant permissions in; the boundary is enforced by
`webPreferences` instead:

| Setting | Value | Effect |
|---|---|---|
| `contextIsolation` | `true` | page JS and preload JS get separate contexts |
| `nodeIntegration` | `false` | no `require` in the page |
| `sandbox` | `true` | the renderer runs in the OS sandbox |
| `preload` | `electron/preload.cjs` | the only bridge |

`sandbox: true` is why the preload is **CommonJS with a `.cjs` extension** even
though the package is `"type": "module"` — a sandboxed preload cannot be an ES
module.

The renderer's whole reachable surface is what `contextBridge.exposeInMainWorld`
puts on `window.api`: sixteen functions and nothing else. Notifications, autostart
and Explorer are all driven from the main process, exactly as they were driven from
Rust before; `revealDataFile` is the single channel that reaches the shell, and it
takes no argument — the main process supplies the path itself, so the renderer
cannot ask Explorer to open an arbitrary location. See
[ipc-contract](../interface/ipc-contract.md).

No Content-Security-Policy is set. This is the same deliberate relaxation the Tauri
config expressed as `csp: null`; a rebuild should either keep it consciously or
tighten it on purpose.

## See also

- [tech-stack-and-layout](tech-stack-and-layout.md)
- [settings-screen](../behavior/settings-screen.md) — the one caller of `revealDataFile`
