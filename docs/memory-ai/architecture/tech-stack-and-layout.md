---
title: Tech Stack and Module Layout
category: architecture
order: 1
purpose: What the product is, its three parts, which stack each runs on, and how the tree and the Cargo workspace are layered.
status: active
updated: 2026-11-24
source: Cargo.toml, crates/expense-core/Cargo.toml, crates/expense-core/src/lib.rs, crates/expense-server/Cargo.toml, crates/expense-server/src/lib.rs, src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/main.rs, src-tauri/src/client.rs, src-tauri/src/reminder.rs, package.json, components.json, src/main.tsx, src/App.tsx, src/lib/api.ts, src/lib/http.ts, src/lib/quick-entry.ts, src/lib/utils.ts
confidence: confirmed
verified_at: 2026-11-24
keywords: quan-ly-chi-tieu, expense-core, expense-server, Cargo workspace, workspace.package, quan_ly_chi_tieu_lib, Tauri v2, axum, React 19, rusqlite, reqwest, api_request, inDesktopApp, pnpm, shadcn/ui
---

# Tech Stack and Module Layout

> Since 0.2.0 one repo builds three parts released under one version: a Rust server (`expense-server`) that owns every account's data, the React web app it serves, and a Tauri v2 desktop app (Windows and Linux) that is a client of that server.

## The product

"Quản lý chi tiêu" tracks personal spending. A month calendar shows the total spent
each day, a keyboard-first form logs an expense in a few keys (see
[fast-entry-goal](../rule/fast-entry-goal.md)), categories are user-defined. Since
0.2.0 (`Cargo.toml:9-12`, version `0.2.0`) the data lives on a server with
accounts, so the same ledger is reachable from a browser (including a phone) and
from the desktop app; the desktop app adds the tray, autostart, the global
`Ctrl+Alt+N` and the daily reminder.

History: v0.1.0 was a single-user Windows app with SQLite next to the `.exe`; the
app also went Tauri → Electron → Tauri. See
[platform-conversion](../rule/platform-conversion.md).

| Part | Crate / folder | Runs where |
|---|---|---|
| Server | `crates/expense-server` (bin `expense-server`) | Linux or Windows, on `127.0.0.1:8787`, published through a Cloudflare Tunnel — see [server-deployment](server-deployment.md) |
| Shared core | `crates/expense-core` | linked into the server (store) and the desktop app (model types only) |
| Web app | `src/` built to `dist/` | embedded into the server binary at compile time |
| Desktop app | `src-tauri/` (package `quan-ly-chi-tieu`) + the same `src/` | Windows (NSIS) and Linux (`.deb`, `.AppImage`) |

## Stack

| Layer | Choice |
|---|---|
| Workspace | one Cargo workspace at the repo root (`Cargo.toml`, `resolver = "2"`), members `crates/expense-core`, `crates/expense-server`, `src-tauri`; one `Cargo.lock` and one `target/` at the root |
| Server | `axum` 0.8 on `tokio`; `argon2` 0.5, `sha2`, `rand`, `hex`; `clap` 4 (CLI), `rpassword`; `rust-embed` 8 (web assets); `rusqlite` 0.40 `bundled` |
| Core | `serde`, `chrono` (no default features); `rusqlite` only behind the default `sqlite` feature |
| Desktop shell | Tauri v2 (`tauri` 2.11.5 resolved, feature `tray-icon`); plugins notification, single-instance, autostart, global-shortcut ~2.3.1, opener; `reqwest` 0.12 with `rustls-tls` (no OpenSSL on Linux); `dirs` 6 |
| UI | React 19 + TypeScript 5.8 + Vite 7 + Tailwind CSS v4, shadcn/ui kit on Radix (`src/components/ui/`) |
| Package managers | pnpm (`pnpm-lock.yaml`) for JS, Cargo for Rust |

The desktop app no longer links SQLite: `rusqlite` and `windows-sys` were removed
from `src-tauri/Cargo.toml`, and it depends on nothing in `expense-core` either
(its `client.rs` declares its own `User`). `expense-core`'s `sqlite` feature is on
by default so `cargo test --workspace` exercises the store
(`crates/expense-core/Cargo.toml:8-12`).

JS dependencies (`package.json`) are unchanged by the split except for the UI kit
packages: `@tauri-apps/api` ~2.11.1, `@tauri-apps/plugin-opener` ~2.5.4 (now unused
by `src/`, see [packaging-and-install](packaging-and-install.md)), `radix-ui`,
`class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react`. Tauri
packages follow [dependency-pinning](../rule/dependency-pinning.md).

## Tree

```
Cargo.toml / Cargo.lock    workspace root; [workspace.package] version = the release version
crates/expense-core/       model.rs (wire types, input rules), store.rs (multi-user SQLite),
                           legacy.rs (import a v0.1.0 data.db)
crates/expense-server/     main.rs -> cli.rs; lib.rs app() router + security headers;
                           api.rs (REST), auth.rs, state.rs, error.rs, web.rs, downloads.rs;
                           tests/api.rs, tests/web.rs
src/                       React app shared by web and desktop
  App.tsx                  sign-in gate, then the Shell (calendar | settings)
  components/              screens; Login, Account (+Users), Downloads, Section are new in 0.2.0
  components/ui/           the shadcn/ui kit on the app's tokens
  lib/api.ts               the ONLY data boundary: one REST path table, two transports
  lib/http.ts              pure transport helpers (apiPath, errorFromResponse)
  lib/downloads.ts         pure installer labelling/sorting
  lib/format.ts, quick-entry.ts, picker.ts, utils.ts
src-tauri/
  src/lib.rs               composition root: Client state, plugins, setup, commands
  src/client.rs            server connection: client.json, api_request proxy, login/logout
  src/reminder.rs          scheduler thread (reads the server), tray, window, autostart
  tauri.conf.json          window, identity, NSIS; tauri.linux.conf.json -> deb + appimage
deploy/                    systemd unit, cloudflared config example
docs/deploy/server.md      the server operator's guide (shipped as README-server.md)
docs/scripts/              Python helpers for dev, release and version bumps
```

## Layering

```mermaid
flowchart TD
  UI[src/components/*] --> Api[src/lib/api.ts]
  Shell[src/App.tsx] --> Api
  Api -->|browser: fetch + HttpOnly cookie| Server
  Api -->|desktop: invoke api_request| Proxy[src-tauri client.rs]
  Proxy -->|HTTPS + Bearer| Server[expense-server /api]
  Rem[reminder.rs thread] --> Proxy
  Server --> Store[expense-core store.rs]
  Store --> DB[(server.db)]
  Server -->|fallback| Web[embedded dist/]
```

Rules the layering enforces:

- **One data boundary in the frontend.** No component calls `fetch`, `invoke` or
  `listen` directly; `src/lib/api.ts` holds one REST path table and picks the
  transport by `inDesktopApp` (`isTauri()`). See
  [ipc-contract](../interface/ipc-contract.md) and [rest-api](../interface/rest-api.md).
- **The webview never talks to the network.** On the desktop every call goes
  through the Rust `api_request` command, which adds the bearer token; no CORS and
  no token in page script. See
  [desktop-server-connection](../behavior/desktop-server-connection.md).
- **Store functions take `&Connection` plus the acting user's id.** Handlers in
  `api.rs` only extract, forward through `AppState::db` (blocking pool) and map the
  result; every store function is testable against an in-memory database. See
  [core-store-api](../interface/core-store-api.md).
- **`src/lib/quick-entry.ts`, `http.ts` and `downloads.ts` import nothing** so
  `node --test` loads them through type stripping. See
  [testing-conventions](../rule/testing-conventions.md).
- **`lib.rs` holds no business logic** — wiring only. See
  [app-startup](../behavior/app-startup.md).

## Naming

The desktop identity is still the released v0.1.0's (owner decision): product
`Quản lý chi tiêu`, binary `quan-ly-chi-tieu.exe`, identifier
`com.dtbao.quanlychitieu`, library target `quan_ly_chi_tieu_lib` (the `_lib` suffix
is the rust-lang/cargo#8519 workaround). The identifier also names the desktop
config folder that holds `client.json` (see [client-config](../data/client-config.md)).
The server binary is `expense-server`; its CLI `about` text and messages are
Vietnamese.

## See also

- [build-and-dev-environment](build-and-dev-environment.md)
- [packaging-and-install](packaging-and-install.md)
- [server-deployment](server-deployment.md)
