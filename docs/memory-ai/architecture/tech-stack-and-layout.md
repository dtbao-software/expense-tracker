---
title: Tech Stack and Module Layout
category: architecture
order: 1
purpose: What the product is, which stack it runs on, and how the tree is layered.
status: active
updated: 2026-11-24
source: package.json, README.md, electron/main.js, electron/db.js, electron/reminder.js, electron/preload.cjs, src/main.tsx, src/App.tsx, src/lib/quick-entry.ts
confidence: confirmed
verified_at: 2026-11-24
keywords: expense-tracker, Electron, React 19, node:sqlite, preload, contextBridge, window.api, quick-entry.ts, pnpm
---

# Tech Stack and Module Layout

> A Windows-only desktop expense tracker: a React 19 renderer talking to an Electron main process over 15 invoke channels plus one push event, with SQLite as the only store.

## The product

`expense-tracker` (version 0.1.0), shown to the user as "Quản lý chi tiêu", tracks
personal spending on
Windows. A month calendar shows the total spent each day, a form logs an expense in
a few keystrokes, categories are user-defined, the app starts with Windows, and it
notifies the user at a chosen time if nothing was logged that day.

Originally built on Tauri v2 + Rust; converted to Electron with no change to the
UI or to the database file format. See
[platform-conversion](../rule/platform-conversion.md) for what moved where.

## Stack

| Layer | Choice |
|---|---|
| Shell | Electron 43 (Chromium + Node 24) |
| UI | React 19 + TypeScript 5.8 + Vite 7 + Tailwind CSS v4 |
| Store | SQLite through Node's built-in `node:sqlite` (`DatabaseSync`) |
| Package manager | pnpm (`pnpm-lock.yaml` is the only lockfile) |
| Packager | electron-builder 26, single NSIS target |
| Target OS | Windows only |

Runtime dependencies: `react` / `react-dom` ^19.1 — and nothing else. The main
process imports only `electron` and Node built-ins, which is why
`electron-builder.yml` ships no `node_modules` at all. Dev: `@vitejs/plugin-react`,
`tailwindcss` + `@tailwindcss/vite` ^4.1.11, `typescript` ~5.8.3, `vite` ^7.0.4,
`electron` ^43, `electron-builder` ^26. No router, no state-management library, no
component library, no ORM — plain hooks, hand-written components, hand-written SQL.

**`node:sqlite` is the load-bearing choice.** It removes the one thing that makes
Electron + SQLite painful: a native module (`better-sqlite3`, `node-sqlite3`) that
must be rebuilt against Electron's ABI and unpacked from the asar. Verified working
under Electron 43.4.0, whose bundled Node is 24.18.1: the whole `electron/*.test.js`
suite passes on it. Node does not yet mark the module Stable — its docs list it as
Stability 1.2, release candidate (since v24.15.0) — which is the risk that choice
carries.

## Tree

```
app-icon.svg              source of truth for the icon set
index.html                document shell, mounts #root
electron-builder.yml      packaging: NSIS, per-user, what ships
src/
  main.tsx                React root, imports index.css
  App.tsx                 the shell; owns view/month/selection and the category list
  components/             UI; ExpenseForm and Settings keep local state and call api.ts
  lib/api.ts              the ONLY IPC boundary; wraps window.api
  lib/format.ts           money + date pure helpers
  lib/quick-entry.ts      entry-form pure helpers (k/tr scaling, default category,
                          Alt+digit); no imports, so node --test runs it directly
  lib/quick-entry.test.js its node:test suite (plain JS importing the .ts file)
  lib/picker.ts           native date/time picker workaround
  vite-env.d.ts           declares window.api for TypeScript
  index.css               theme tokens + Tailwind v4 entry
electron/
  main.js                 composition root: window, tray, global shortcut, autostart,
                          scheduler, IPC
  preload.cjs             contextBridge; the whole renderer-visible surface
  db.js                   SQLite: schema, queries, validation, Vietnamese errors
  reminder.js             pure reminder decision + the settings keys
  db.test.js              node:test suite over an in-memory database
  reminder.test.js        node:test suite over the pure decision
  icons/                  icon.png (window/notification), tray.png
build/icon.ico            installer + exe resource icon (electron-builder resource dir)
docs/scripts/             Python helpers for dev and release
```

## Layering

```mermaid
flowchart TD
  UI[src/components/*] --> Shell[src/App.tsx]
  Shell --> Api[src/lib/api.ts]
  Api --> Bridge[window.api - preload.cjs]
  Bridge -->|ipcRenderer.invoke| Handlers[ipcMain.handle in main.js]
  Handlers --> DbFns[db.js plain functions]
  DbFns --> SQLite[(data.db)]
  Sched[scheduler setInterval in main.js] --> DbFns
  Sched -->|webContents.send open-input| Bridge
```

Rules the layering enforces:

- **One IPC boundary, twice over.** No component touches `window.api` directly;
  everything routes through `src/lib/api.ts`. And the renderer reaches the main
  process only through `preload.cjs` — `contextIsolation` and `sandbox` are both
  on, `nodeIntegration` is off. See [ipc-contract](../interface/ipc-contract.md).
- **`db.js` and `reminder.js` never import `electron`.** That is what lets
  `node --test` run them with no Electron binary and no display. `main.js` and
  `preload.cjs` are the only modules that import `electron`. See
  [db-module-api](../interface/db-module-api.md).
- **`src/lib/quick-entry.ts` imports nothing.** It holds the entry form's pure
  decisions so `node --test` can load it through type stripping; anything needing
  React, the DOM or `api.ts` stays in the component. See
  [testing-conventions](../rule/testing-conventions.md).
- **`main.js` holds the wiring and the scheduler, not the SQL.** See
  [app-startup](../behavior/app-startup.md).

## Naming

Two names, on purpose — one for Windows, one for the user:

| Where | Value | Set by |
|---|---|---|
| installer filename, npm package | `expense-tracker` | `package.json` `name` |
| Add/Remove Programs, Start menu, install folder | `expense-tracker` | `productName`, `shortcutName` |
| executable | `expense-tracker.exe` | `win.executableName` |
| window title, tray tooltip, notification title | `Quản lý chi tiêu` | hard-coded in `main.js` and `index.html` |
| Windows app identity (autostart, toasts) | `com.dtbao.quanlychitieu` | `appId` |

`appId` deliberately keeps the original identifier: Windows keys the autostart
registry entry and the toast identity off it, so changing it would orphan both. It
is never shown to anyone. See [platform-conversion](../rule/platform-conversion.md).

## See also

- [build-and-dev-environment](build-and-dev-environment.md)
- [packaging-and-install](packaging-and-install.md)
- [platform-conversion](../rule/platform-conversion.md)
