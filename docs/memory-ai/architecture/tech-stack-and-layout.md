---
title: Tech Stack and Module Layout
category: architecture
order: 1
purpose: What the product is, which stack it runs on, and how the tree is layered.
status: active
updated: 2026-11-24
source: package.json, components.json, src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/main.rs, src-tauri/src/db.rs, src-tauri/src/reminder.rs, src/main.tsx, src/App.tsx, src/lib/api.ts, src/lib/quick-entry.ts, src/lib/utils.ts, src/components/ui/button.tsx
confidence: confirmed
verified_at: 2026-11-24
keywords: quan-ly-chi-tieu, quan_ly_chi_tieu_lib, Tauri v2, React 19, rusqlite, invoke, quick-entry.ts, pnpm, shadcn/ui, radix-ui, lucide-react
---

# Tech Stack and Module Layout

> A Windows-only desktop expense tracker: a React 19 webview talking to a Rust/Tauri v2 host over 14 commands plus one event, with SQLite as the only store.

## The product

"Quản lý chi tiêu" (`quan-ly-chi-tieu`, version 0.1.0) tracks personal spending on
Windows. A month calendar shows the total spent each day, a keyboard-first form logs
an expense in a few keys (see [fast-entry-goal](../rule/fast-entry-goal.md)),
categories are user-defined, the app starts with Windows, and it notifies the user
at a chosen time if nothing was logged that day.

The app went Tauri → Electron → Tauri; the Electron build was never released. See
[platform-conversion](../rule/platform-conversion.md).

## Stack

| Layer | Choice |
|---|---|
| Shell | Tauri v2 (Rust, edition 2021); resolved `tauri` 2.11.5 |
| UI | React 19 + TypeScript 5.8 + Vite 7 + Tailwind CSS v4, components from a shadcn/ui kit (Radix primitives) |
| Store | SQLite through `rusqlite` 0.40 (`bundled` feature — no system SQLite) |
| Package manager | pnpm (`pnpm-lock.yaml`) for JS, Cargo (`src-tauri/Cargo.lock`) for Rust |
| Target OS | Windows only; the sole bundle target is an NSIS installer |

Rust dependencies (`src-tauri/Cargo.toml`): `tauri` 2 (feature `tray-icon`),
`tauri-plugin-opener` 2, `tauri-plugin-notification` 2.3.3,
`tauri-plugin-single-instance` 2.4.3, `tauri-plugin-autostart` 2.5.1,
`tauri-plugin-global-shortcut` ~2.3.1, `rusqlite` 0.40.2 (`bundled`), `chrono`
0.4.45 (default features off, `clock` only), `serde` 1 (`derive`), `serde_json` 1;
build-dependency `tauri-build` 2. No async runtime and no HTTP client — the app
never talks to a network.

JS dependencies (`package.json`): `react` / `react-dom` ^19.1, `@tauri-apps/api`
~2.11.1, `@tauri-apps/plugin-opener` ~2.5.4, and for the UI kit `radix-ui` ^1.8.1,
`class-variance-authority` ^0.7.1, `clsx` ^2.1.1, `tailwind-merge` ^3.7.1,
`lucide-react` ^1.79.0. Dev: `@vitejs/plugin-react`, `tailwindcss` +
`@tailwindcss/vite` ^4.1.11, `typescript` ~5.8.3, `vite` ^7.0.4, `@tauri-apps/cli`
~2.11.4. The Tauri packages are pinned to the Rust crate minors — see
[dependency-pinning](../rule/dependency-pinning.md). No router and no
state-management library — plain hooks. Styled elements come from the shadcn/ui
kit in `src/components/ui/`, copied into the repo and rewritten onto the app's
tokens (see [ui-kit](../rule/ui-kit.md)); imports use the `@/` alias for `src/`.

## Tree

```
app-icon.svg              source of truth for the icon set
index.html                document shell, mounts #root, title "Quản lý chi tiêu"
components.json           shadcn/ui CLI config (style, aliases, icon library)
src/
  main.tsx                React root (StrictMode), imports index.css
  App.tsx                 the shell; owns view/month/selection and the category list
  components/             screens; ExpenseForm and Settings keep local state and call api.ts
  components/ui/          the shadcn/ui kit (Button, Input, Label, Card, Switch, Tabs,
                          Kbd, Alert, Badge) on the app's tokens
  lib/utils.ts            cn(): clsx + tailwind-merge, used by the kit
  lib/api.ts              the ONLY IPC boundary: invoke / listen / revealItemInDir
  lib/format.ts           money + date pure helpers
  lib/format.test.js      node:test suite for dayLabel
  lib/quick-entry.ts      entry-form pure helpers (k/tr scaling, default category,
                          Alt+digit); no imports, so node --test runs it directly
  lib/quick-entry.test.js its node:test suite (plain JS importing the .ts file)
  lib/picker.ts           native date/time picker workaround
  index.css               theme tokens + Tailwind v4 entry
src-tauri/
  src/main.rs             thin binary: hides the console in release, calls run()
  src/lib.rs              composition root: plugins, managed state, setup, global
                          shortcut, command registry
  src/db.rs               SQLite: schema, queries, validation, the command wrappers
  src/reminder.rs         scheduler thread, tray, window show/hide, autostart commands
  capabilities/default.json  webview permission grants (core, opener)
  icons/                  generated icon set (icon.ico embeds into the exe/installer)
  tauri.conf.json         window, identity, NSIS bundle
docs/scripts/             Python helpers for dev and release
```

## Layering

```mermaid
flowchart TD
  Kit[src/components/ui/*] --> UI
  UI[src/components/*] --> Shell[src/App.tsx]
  UI --> Api
  Shell --> Api[src/lib/api.ts]
  Api -->|invoke| Cmd[#tauri::command wrappers]
  Cmd --> DbFns[db.rs plain functions]
  DbFns --> SQLite[(data.db)]
  Rem[reminder.rs scheduler thread] --> DbFns
  Rem -->|emit open-input| Api
  Hotkey[global shortcut Ctrl+Alt+N] --> Rem
```

Rules the layering enforces:

- **One IPC boundary.** No component calls `invoke` or `listen` directly;
  everything routes through `src/lib/api.ts`. See [ipc-contract](../interface/ipc-contract.md).
- **SQL functions take `&Connection`, commands take state.** Every query in
  `db.rs` is a plain function over a borrowed connection, which is what makes the
  in-memory `cargo test` suite possible; the `#[tauri::command]` wrappers only lock
  the mutex and forward. See [db-module-api](../interface/db-module-api.md).
- **`src/lib/quick-entry.ts` imports nothing.** It holds the entry form's pure
  decisions so `node --test` can load it through type stripping; anything needing
  React, the DOM or `api.ts` stays in the component. See
  [testing-conventions](../rule/testing-conventions.md).
- **`lib.rs` holds no business logic** — wiring and the shortcut registration only.
  See [app-startup](../behavior/app-startup.md).

## Naming

One identity everywhere, the same as the released v0.1.0 (owner decision, so an
upgrade installs into the same folder and keeps `data.db`):

| Where | Value | Set by |
|---|---|---|
| Add/Remove Programs, Start menu, installer name | `Quản lý chi tiêu` | `productName` in `tauri.conf.json` |
| executable | `quan-ly-chi-tieu.exe` | `mainBinaryName` |
| Windows app identity (autostart, toasts, single instance) | `com.dtbao.quanlychitieu` | `identifier` |
| window title, tray tooltip, notification title | `Quản lý chi tiêu` | `tauri.conf.json`, `reminder.rs` |
| Cargo package / npm package | `quan-ly-chi-tieu` | `Cargo.toml`, `package.json` |

The library target is renamed `quan_ly_chi_tieu_lib`; the `_lib` suffix is a
Windows workaround for a lib/bin name collision (rust-lang/cargo#8519, cited in
`Cargo.toml`). `crate-type` is `["staticlib", "cdylib", "rlib"]`. `main.rs` calls
`quan_ly_chi_tieu_lib::run()` and otherwise only suppresses the console window in
release builds.

## See also

- [build-and-dev-environment](build-and-dev-environment.md)
- [packaging-and-install](packaging-and-install.md)
- [platform-conversion](../rule/platform-conversion.md)
