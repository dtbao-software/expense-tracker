---
title: Build and Dev Environment
category: architecture
order: 2
purpose: How the frontend is built and served, how the Cargo workspace builds, and which knobs the dev loop depends on.
status: active
updated: 2026-11-24
source: package.json, vite.config.ts, tsconfig.json, tsconfig.node.json, src/vite-env.d.ts, index.html, .gitignore, src-tauri/.gitignore, src-tauri/tauri.conf.json, src-tauri/build.rs, Cargo.toml, crates/expense-server/src/web.rs:13-20, docs/scripts/build-run-dev.py:46-53
confidence: confirmed
verified_at: 2026-11-24
keywords: port 1430, strictPort, devUrl, TAURI_DEV_HOST, beforeDevCommand, frontendDist, proxy /api, 127.0.0.1:8787, rust-embed, allow_missing, target/, target/dev-server, noEmit, type stripping
---

# Build and Dev Environment

> Vite serves the UI on a fixed port 1430 that Tauri hard-codes and proxies `/api` and `/downloads` to a local server on 8787; `tsc` is a pure type-check gate; the Rust side is one Cargo workspace building into the root `target/`, and the server embeds whatever `dist/` holds at compile time.

## Environment requirements

Rust stable + Visual Studio 2022 Build Tools (MSVC) + WebView2 on Windows; Node.js
22.18+ and pnpm 10+. Node 22.18 is the floor because `pnpm test` imports `.ts`
modules through Node's default type stripping. Nothing pins these — no
`rust-toolchain.toml`, no `.nvmrc`, no `engines`. On the owner's machine Rust lives
in `~/.cargo/bin`, which is not on every shell's PATH. A Linux build needs the
WebKitGTK packages listed in [ci-pipeline](../rule/ci-pipeline.md); no development
machine builds Linux locally.

## npm scripts

| Script | Runs | Note |
|---|---|---|
| `dev` | `vite` | frontend only; `tauri dev` starts it via `beforeDevCommand`; in a browser it needs a server on 8787 (proxy below) |
| `build` | `tsc && vite build` | `tsc` is a type-check gate (`noEmit`), Vite writes `dist/` |
| `preview` | `vite preview` | serves the built bundle standalone |
| `test` | `node --test "src/lib/*.test.js"` | the pure frontend helpers; Rust tests run with `cargo test --workspace` |
| `tauri` | the `@tauri-apps/cli` binary | `pnpm tauri dev` / `build` / `icon` |

The test glob is quoted on purpose: `node --test src/lib/` treats the directory as
a module and fails with `MODULE_NOT_FOUND`.

## The port contract

`vite.config.ts` sets `port: 1430` with `strictPort: true`, and `tauri.conf.json`
sets `devUrl` to `http://localhost:1430`; the two must stay in sync by hand (1420
was taken on the dev machine). `strictPort` makes Vite fail rather than drift, which
is why `build-run-dev.py` probes the port first. `TAURI_DEV_HOST` binds that host and
enables an explicit `ws` HMR channel on 1431.

Other Vite settings that matter:

- **`server.proxy`**: `/api` and `/downloads` → `http://127.0.0.1:8787`, the
  default `expense-server serve` address. The browser dev page is then
  same-origin with the API exactly as in production, so the `HttpOnly` session
  cookie works. The desktop webview does not use it — its calls go through Rust.
- `resolve.alias` maps `@/` to `/src/` (mirrors `paths` in `tsconfig.json`).
- `clearScreen: false` so Rust errors stay visible.
- the watcher ignores `**/src-tauri/**`, `**/crates/**` and `**/target/**` — Rust
  is cargo's job, and the root `target/` (including the dev server's data) must
  not trigger page reloads.

## The Cargo workspace

The root `Cargo.toml` lists the three members and holds `[workspace.package]`
(`version`, `authors`, `edition`), which every member inherits with
`version.workspace = true`. Consequences:

- **One `target/` at the repo root** (ignored by the root `.gitignore` `/target`).
  Tauri bundles land under `target/release/bundle/…`, not
  `src-tauri/target/…`; the dev exe is `target/debug/quan-ly-chi-tieu(.exe)`.
  `src-tauri/.gitignore` still ignores `/target/` and `/gen/schemas`.
- **One `Cargo.lock` at the root** (moved from `src-tauri/Cargo.lock`).
- `cargo test --workspace`, `cargo clippy --workspace --all-targets` and
  `cargo fmt --all` cover all three crates.

## Tauri build hooks

`beforeDevCommand: pnpm dev`, `beforeBuildCommand: pnpm build`,
`frontendDist: ../dist`. `src-tauri/build.rs` only calls `tauri_build::build()`.

## The server embeds `dist/`

`crates/expense-server/src/web.rs` embeds `../../dist/` with `rust-embed` and
`#[allow_missing = true]`: a checkout with no frontend build still compiles (the
API works) and the page answers 503 with *"Giao diện web chưa được build. Chạy
`pnpm build` rồi build lại máy chủ."* So **`pnpm build` must run before building or
testing the server** — the release workflow, CI and `build-release.py` all do it
first, and `tests/web.rs` serves the embedded app. A stale `dist/` silently ships a
stale web app.

## Where dev data lives

The desktop app keeps no data. `build-run-dev.py` starts `expense-server serve`
with `--data target/dev-server/data` and `--downloads target/dev-server/downloads`
and seeds the admin `dev` / `dev-password` on first run; the desktop dev run keeps
its connection in the real per-user `client.json` (see
[client-config](../data/client-config.md)). `cargo clean` wipes the dev server's
database too. See [build-scripts](../behavior/build-scripts.md).

## TypeScript strictness

`tsconfig.json` covers `src/` only: ES2020, `moduleResolution: bundler`,
`jsx: react-jsx`, `isolatedModules`, `noEmit`, `allowImportingTsExtensions`, plus
`strict`, `noUnusedLocals`, `noUnusedParameters`, `noFallthroughCasesInSwitch` — an
unused local fails `pnpm build`. `allowJs` is off, so `src/lib/*.test.js` is
invisible to `tsc`. `tsconfig.node.json` governs `vite.config.ts` and is not strict.
`src/vite-env.d.ts` holds only the `vite/client` reference.

## Document shell

`index.html`: `lang="vi"`, UTF-8, responsive viewport, title "Quản lý chi tiêu",
one `<div id="root">`, one module script `/src/main.tsx`. No CSP meta tag: the
desktop webview runs with `security.csp: null`, while the server sends its own CSP
header on every response (see [server-http-surface](../behavior/server-http-surface.md)).

## Version

`[workspace.package] version` in the root `Cargo.toml`; neither `tauri.conf.json`
nor `package.json` carries one. See [release-process](../rule/release-process.md).

## What is not tracked

The root `.gitignore` covers logs, `node_modules`, `dist`/`dist-ssr`, `/target`,
`*.local`, editor cruft and the local `skill-support-commit` state. There is no
`.gitattributes`, so after a build `Cargo.toml` / `Cargo.lock` can show LF/CRLF-only
changes with an empty content diff.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md)
- [build-scripts](../behavior/build-scripts.md)
- [ci-pipeline](../rule/ci-pipeline.md)
