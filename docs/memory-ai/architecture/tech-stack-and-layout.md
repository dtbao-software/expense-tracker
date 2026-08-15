---
title: Tech Stack and Module Layout
category: architecture
order: 1
purpose: What the product is, which stack it runs on, and how the tree is layered.
status: active
updated: 2026-08-15
source: package.json, README.md, src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/main.rs, src/main.tsx, src/App.tsx
confidence: confirmed
keywords: quan-ly-chi-tieu, quan_ly_chi_tieu_lib, Tauri v2, React 19, rusqlite, pnpm
---

# Tech Stack and Module Layout

> A Windows-only desktop expense tracker: a React 19 webview talking to a Rust/Tauri v2 host over ~13 commands, with SQLite as the only store.

## The product

"Quản lý chi tiêu" (`quan-ly-chi-tieu`, version 0.1.0) tracks personal spending on
Windows. A month calendar shows the total spent each day, a form logs an expense in
a few keystrokes, categories are user-defined, the app starts with Windows, and it
notifies the user at a chosen time if nothing was logged that day.

## Stack

| Layer | Choice |
|---|---|
| Shell | Tauri v2 (Rust, edition 2021) |
| UI | React 19 + TypeScript 5.8 + Vite 7 + Tailwind CSS v4 |
| Store | SQLite through `rusqlite` (`bundled` feature — no system SQLite) |
| Package manager | pnpm (`pnpm-lock.yaml` is the only lockfile) |
| Target OS | Windows only; the sole bundle target is an NSIS installer |

Rust dependencies: `tauri` 2 (feature `tray-icon`), `tauri-plugin-opener` 2,
`tauri-plugin-notification` 2.3.3, `tauri-plugin-single-instance` 2.4.3,
`tauri-plugin-autostart` 2.5.1, `rusqlite` 0.40.2 (`bundled`), `chrono` 0.4.45
(default features off, `clock` only), `serde` 1 (`derive`), `serde_json` 1;
build-dependency `tauri-build` 2. There is no async runtime and no HTTP client —
the app never talks to a network.

JS dependencies: `react` / `react-dom` ^19.1, `@tauri-apps/api` ^2,
`@tauri-apps/plugin-opener` ^2. Dev: `@vitejs/plugin-react`, `tailwindcss` +
`@tailwindcss/vite` ^4.1.11, `typescript` ~5.8.3, `vite` ^7.0.4,
`@tauri-apps/cli` ^2. No router, no state-management library, no component
library — plain hooks and hand-written components.

## Tree

```
app-icon.svg              source of truth for the icon set
index.html                document shell, mounts #root
src/
  main.tsx                React root, imports index.css
  App.tsx                 the only stateful shell; owns view/month/selection state
  components/             presentational, fully controlled by props
  lib/api.ts              the ONLY Tauri IPC boundary
  lib/format.ts           money + date pure helpers
  lib/picker.ts           native date/time picker workaround
  index.css               theme tokens + Tailwind v4 entry
src-tauri/
  src/main.rs             thin binary: hides the console on Windows release, calls run()
  src/lib.rs              composition root: plugins, managed state, setup, command registry
  src/db.rs               SQLite: schema, queries, and the command wrappers over them
  src/reminder.rs         scheduler thread, tray, window show/hide, autostart commands
  capabilities/           webview permission grants
  icons/                  generated icon set
docs/scripts/             Python helpers for dev and release
```

## Layering

```mermaid
flowchart TD
  UI[src/components/*] --> Shell[src/App.tsx]
  Shell --> Api[src/lib/api.ts]
  Api -->|invoke| Cmd[#tauri::command wrappers]
  Cmd --> DbFns[db.rs plain functions]
  DbFns --> SQLite[(data.db)]
  Rem[reminder.rs scheduler thread] --> DbFns
  Rem -->|emit open-input| Shell
```

Rules the layering enforces:

- **One IPC boundary.** No component calls `invoke` directly; everything routes
  through `src/lib/api.ts`. See [tauri-commands](../interface/tauri-commands.md).
- **SQL functions take `&Connection`, commands take state.** Every query in
  `db.rs` is a plain function over a borrowed connection, which is what makes the
  in-memory tests possible; the `#[tauri::command]` wrappers only lock the mutex
  and forward. See [rust-db-module-api](../interface/rust-db-module-api.md).
- **`lib.rs` holds no business logic** — it is wiring only. See
  [app-startup](../behavior/app-startup.md).

## Crate naming

The Cargo package and the binary are both `quan-ly-chi-tieu`; the library target is
renamed `quan_ly_chi_tieu_lib`. The `_lib` suffix is a Windows workaround for a
name collision between the lib and bin targets (a comment in `Cargo.toml` cites
rust-lang/cargo#8519). `crate-type` is `["staticlib", "cdylib", "rlib"]`.
`main.rs` calls `quan_ly_chi_tieu_lib::run()` and does nothing else beyond
suppressing the console window in Windows release builds.

## See also

- [build-and-dev-environment](build-and-dev-environment.md)
- [packaging-and-install](packaging-and-install.md)
