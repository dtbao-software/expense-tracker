---
title: Build and Dev Environment
category: architecture
order: 2
purpose: How the frontend is built and served, and which knobs the dev loop depends on.
status: active
updated: 2026-11-24
source: package.json, vite.config.ts, tsconfig.json, tsconfig.node.json, src/vite-env.d.ts, index.html, .gitignore, src-tauri/.gitignore, src-tauri/tauri.conf.json, src-tauri/build.rs, src-tauri/src/db.rs:61-72
confidence: confirmed
verified_at: 2026-11-24
keywords: port 1430, strictPort, devUrl, TAURI_DEV_HOST, beforeDevCommand, frontendDist, noEmit, type stripping, target/debug/data.db
---

# Build and Dev Environment

> Vite serves the UI on a fixed port 1430 that Tauri hard-codes, `tsc` runs as a pure type-check gate, and the Rust side is compiled separately by cargo.

## Environment requirements

Rust stable + Visual Studio 2022 Build Tools (MSVC) + WebView2 (present on
Windows 11); Node.js 22.18+ and pnpm 10+. Node 22.18 is the floor because
`pnpm test` imports a `.ts` module and relies on Node's default type stripping.
None of this is pinned by a file — there is no `rust-toolchain.toml`, no `.nvmrc`
and no `engines` field. On the owner's machine Rust lives in `~/.cargo/bin`, which
is not on the default PATH of every shell.

## npm scripts

| Script | Runs | Note |
|---|---|---|
| `dev` | `vite` | frontend only; `tauri dev` starts it through `beforeDevCommand` |
| `build` | `tsc && vite build` | `tsc` is a type-check gate (`noEmit`), Vite does the transpile |
| `preview` | `vite preview` | serves the built bundle standalone |
| `test` | `node --test "src/lib/*.test.js"` | the pure frontend helpers; Rust tests run with `cargo test` |
| `tauri` | the `@tauri-apps/cli` binary | `pnpm tauri dev` / `build` / `icon` |

**The test glob is quoted on purpose.** `node --test src/lib/` treats the
directory as a module and fails with `MODULE_NOT_FOUND` (checked 2026-11-24); the
quoted glob lets Node expand it, which also works when pnpm hands the script to
`cmd.exe`.

## The port contract

`vite.config.ts` sets `port: 1430` with `strictPort: true`, and
`src-tauri/tauri.conf.json` sets `devUrl` to `http://localhost:1430`. The two must
stay in sync by hand. 1430 was chosen over Tauri's usual 1420 because 1420 was
already taken on the dev machine. `strictPort` means Vite **fails** rather than
silently moving to another port — which keeps Tauri from pointing at a dead URL,
and is why `docs/scripts/build-run-dev.py` probes the port before starting.

`TAURI_DEV_HOST` (env var) switches the dev server to bind that host and enables an
explicit `ws` HMR channel on port 1431; unset, the server binds loopback with
default HMR.

Three other Vite settings matter:

- `resolve.alias` maps `@/` to `/src/` (a root-relative replacement, so the config
  needs no Node import). It mirrors `paths: { "@/*": ["./src/*"] }` in
  `tsconfig.json`; the shadcn/ui kit and the screens import through it. Change both
  together.

- `clearScreen: false` — so Vite does not wipe Rust compiler errors from the same
  terminal.
- the watcher ignores `**/src-tauri/**` — Rust changes are `tauri dev`'s job (it
  rebuilds and restarts the app on a `src-tauri` edit), and watching them from Vite
  would only trigger pointless page reloads.

## Tauri build hooks

`beforeDevCommand: pnpm dev`, `beforeBuildCommand: pnpm build`,
`frontendDist: ../dist` (i.e. `<repo-root>/dist`). `src-tauri/build.rs` only calls
`tauri_build::build()` — no custom codegen.

## Where the dev database lives

`db_path()` is `<folder of the running exe>/data.db` with no dev/prod switch. Under
`tauri dev` the exe is `src-tauri/target/debug/quan-ly-chi-tieu.exe`, so a dev run
uses `src-tauri/target/debug/data.db` — inside the ignored build output, never the
installed copy's data. `cargo clean` therefore also wipes the dev database.

## TypeScript strictness

`tsconfig.json` covers `src/` only: target ES2020, `module: ESNext` with
`moduleResolution: bundler`, `jsx: react-jsx`, `isolatedModules`, `noEmit`,
`allowImportingTsExtensions`. On top of `strict: true` it enables `noUnusedLocals`,
`noUnusedParameters` and `noFallthroughCasesInSwitch` — an unused local is a build
failure, so `pnpm build` in CI catches dead code. `allowJs` is off, so the
`src/lib/*.test.js` files are invisible to `tsc`.

`tsconfig.node.json` is a separate composite project governing `vite.config.ts`
itself; it is deliberately **not** strict.

`src/vite-env.d.ts` holds only the `vite/client` type reference. It declares no
`Window` globals: the frontend reaches Rust through imported `@tauri-apps/api`
functions, not a global bridge.

## Document shell

`index.html` declares `lang="vi"`, `charset="UTF-8"` and a responsive viewport,
titles the page "Quản lý chi tiêu", and contains exactly one mount node
(`<div id="root">`) plus one module script pointing at `/src/main.tsx`. There is no
CSP meta tag; `tauri.conf.json` sets `security.csp` to `null` — the page only ever
runs the app's own bundle inside its own webview.

## Version

Not here — `src-tauri/Cargo.toml` owns it; neither `tauri.conf.json` nor
`package.json` carries a `version`. See [release-process](../rule/release-process.md).

## What is not tracked

The root `.gitignore` covers logs, `node_modules`, `dist`/`dist-ssr`, `*.local`,
editor and Visual Studio cruft, and the local `skill-support-commit` state
(`.claude/gitconfig.yml`, `.claude/commit-backup.json`). The Rust build output is
ignored by a **separate** `src-tauri/.gitignore` (`/target/` and `/gen/schemas`).

⚠️ There is no `.gitattributes`. After a build, `src-tauri/Cargo.toml` and
`Cargo.lock` can show line-ending-only (LF/CRLF) changes in `git status` with an
empty content diff; they are noise, not edits.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md) — which command to run when
- [build-scripts](../behavior/build-scripts.md) — what the Python helpers do
- [ci-pipeline](../rule/ci-pipeline.md)
