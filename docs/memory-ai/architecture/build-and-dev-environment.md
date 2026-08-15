---
title: Build and Dev Environment
category: architecture
order: 2
purpose: How the frontend is built and served, and which knobs the dev loop depends on.
status: active
updated: 2026-08-15
source: package.json, vite.config.ts, tsconfig.json, tsconfig.node.json, index.html, .gitignore, src-tauri/.gitignore, src-tauri/tauri.conf.json, src-tauri/build.rs
confidence: confirmed
keywords: port 1430, strictPort, TAURI_DEV_HOST, beforeDevCommand, frontendDist, noEmit
---

# Build and Dev Environment

> Vite serves the UI on a fixed port 1430 that Tauri hard-codes, `tsc` runs as a pure type-check gate, and the Rust side is compiled separately by cargo.

## Environment requirements

Rust stable + Visual Studio 2022 Build Tools (MSVC); Node.js 22+ and pnpm 10+.
Neither is pinned by a file — there is no `rust-toolchain.toml`, no `.nvmrc`, and
no `engines` field; the versions live only as prose in `README.md`.

## npm scripts

| Script | Runs | Note |
|---|---|---|
| `dev` | `vite` | frontend only; not the normal entry point |
| `build` | `tsc && vite build` | `tsc` is a type-check gate (`noEmit`), Vite does the transpile |
| `preview` | `vite preview` | serves the built bundle standalone |
| `tauri` | the `@tauri-apps/cli` binary | `pnpm tauri dev` / `build` / `icon` |

## The port contract

`vite.config.ts` sets `port: 1430` with `strictPort: true`, and
`src-tauri/tauri.conf.json` sets `devUrl` to `http://localhost:1430`. The two must
stay in sync by hand. 1430 was chosen over Tauri's usual 1420 because 1420 was
already taken on the dev machine. `strictPort` means Vite **fails** rather than
silently moving to another port — which is exactly what keeps Tauri from pointing
at a dead URL, and why `docs/scripts/build-run-dev.py` probes the port before
starting. HMR uses port 1431 when an explicit host is set.

`TAURI_DEV_HOST` (env var) switches the dev server to bind that host and enables an
explicit `ws` HMR channel; unset, the server binds loopback with default HMR.

Two other Vite settings matter:

- `clearScreen: false` — so Vite does not wipe Rust compiler errors from the same
  terminal.
- the watcher ignores `**/src-tauri/**` — Rust changes are cargo's job, and
  watching them would trigger pointless page reloads.

## Tauri build hooks

`beforeDevCommand: pnpm dev`, `beforeBuildCommand: pnpm build`,
`frontendDist: ../dist` (i.e. `<repo-root>/dist`). `src-tauri/build.rs` only calls
`tauri_build::build()` — no custom codegen, no injected Windows resource.

## TypeScript strictness

`tsconfig.json` covers `src/` only: target ES2020, `module: ESNext` with
`moduleResolution: bundler`, `jsx: react-jsx`, `isolatedModules`, `noEmit`. On top
of `strict: true` it enables `noUnusedLocals`, `noUnusedParameters` and
`noFallthroughCasesInSwitch` — an unused local is a build failure, not a warning,
so `pnpm build` in CI catches dead code.

`tsconfig.node.json` is a separate composite project governing `vite.config.ts`
itself; it is deliberately **not** strict. Config-file code is held to a lower bar
than `src/`.

## Document shell

`index.html` declares `lang="vi"`, `charset="UTF-8"` and a responsive viewport,
titles the page "Quản lý chi tiêu", and contains exactly one mount node
(`<div id="root">`) plus one module script pointing at `/src/main.tsx`. There is no
favicon link, no description meta, and no `<noscript>` fallback — the page only ever
runs inside the app's own webview.

## Version

Not here — `src-tauri/Cargo.toml` owns it, and `tauri.conf.json` carries no
`version` key at all. See [release-process](../rule/release-process.md).

## What is not tracked

The root `.gitignore` covers logs, `node_modules`, `dist`/`dist-ssr`, `*.local`,
editor and Visual Studio cruft, and the local `skill-support-commit` state
(`.claude/gitconfig.yml`, `.claude/commit-backup.json`). The Rust build output is
ignored by a **separate** `src-tauri/.gitignore` (`/target/` and `/gen/schemas`),
not by the root file.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md) — which command to run when
- [build-scripts](../behavior/build-scripts.md) — what the Python helpers do
- [ci-pipeline](../rule/ci-pipeline.md)
