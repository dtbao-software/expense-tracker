---
title: Build and Dev Environment
category: architecture
order: 2
purpose: How the frontend is built and served, and which knobs the dev loop depends on.
status: active
updated: 2026-11-24
source: package.json, vite.config.ts, tsconfig.json, tsconfig.node.json, index.html, .gitignore, electron/main.js
confidence: confirmed
verified_at: 2026-11-24
keywords: port 1430, strictPort, ELECTRON_RENDERER_URL, base ./, isPackaged, dev-data.db, noEmit
---

# Build and Dev Environment

> Vite serves the UI on a fixed port 1430 that the main process falls back to, `tsc` runs as a pure type-check gate, and the main process ships as plain JS with no build step of its own.

## Environment requirements

Node.js 22+ and pnpm 10+. **No compiler toolchain** — the conversion off Rust
removed the MSVC / Visual Studio Build Tools requirement, and `node:sqlite` means
there is no native addon to compile either. Neither version is pinned by a file —
there is no `.nvmrc` and no `engines` field; the versions live only as prose in
`README.md`.

## npm scripts

| Script | Runs | Note |
|---|---|---|
| `dev` | `vite` | renderer only; Electron is a separate process |
| `dev:app` | `electron .` | attaches to the running dev server |
| `build` | `tsc && vite build` | `tsc` is a type-check gate (`noEmit`), Vite does the transpile |
| `preview` | `vite preview` | serves the built bundle in a browser |
| `test` | `node --test "electron/*.test.js"` | main-process tests, no Electron binary needed |
| `start` | `electron .` | same as `dev:app` |
| `dist` | `pnpm build && electron-builder --win --publish never` | the installer |

`docs/scripts/build-run-dev.py` is the preferred entry point: it runs `dev` and
`dev:app` together and takes Vite down on exit.

**The test glob is quoted on purpose.** `node --test electron/` treats the
directory as a module to run and fails with `MODULE_NOT_FOUND`; the quoted glob
makes Node do the expansion, which also works when npm hands the script to
`cmd.exe`.

## The port contract

`vite.config.ts` sets `port: 1430` with `strictPort: true`. `electron/main.js`
resolves its dev URL as `process.env.ELECTRON_RENDERER_URL ?? "http://localhost:1430"`,
so the fallback is the one place that must stay in sync with the Vite config by
hand. 1430 was chosen over Tauri's old default 1420 because 1420 was already taken
on the dev machine. `strictPort` means Vite **fails** rather than silently moving
to another port — which is what keeps Electron from loading a dead URL, and why
`docs/scripts/build-run-dev.py` probes the port before starting and again after.

Three other Vite settings matter:

- **`base: "./"`** — the packaged app loads `dist/index.html` over `file://`, where
  an absolute `/assets/…` path resolves against the drive root and every asset
  404s. This one line is the difference between a working and a blank window.
- `clearScreen: false` — so Vite does not wipe main-process errors printed into the
  same terminal.
- the watcher ignores `**/electron/**` and `**/release/**` — reloading the renderer
  does nothing for a main-process edit.

## Which page the main process loads

`app.isPackaged` is the switch, nothing else:

| Packaged? | Loads | Database |
|---|---|---|
| yes | `loadFile(<app.asar>/dist/index.html)` | `<dir of the exe>/data.db` |
| no | `loadURL(ELECTRON_RENDERER_URL ?? :1430)` | `<repo root>/dev-data.db` |

The dev database is deliberately a *different file name* at the repo root, so an
unpackaged run can never write into an installed copy's data and `--reset-db` can
never delete real records.

## TypeScript strictness

`tsconfig.json` covers `src/` only: target ES2020, `module: ESNext` with
`moduleResolution: bundler`, `jsx: react-jsx`, `isolatedModules`, `noEmit`. On top
of `strict: true` it enables `noUnusedLocals`, `noUnusedParameters` and
`noFallthroughCasesInSwitch` — an unused local is a build failure, not a warning,
so `pnpm build` in CI catches dead code.

`tsconfig.node.json` is a separate composite project governing `vite.config.ts`
itself; it is deliberately **not** strict.

⚠️ `electron/` is **not** type-checked. It is plain ESM JavaScript with JSDoc
annotations, outside every tsconfig include. The `window.api` surface is typed once
in `src/lib/api.ts` (`ExpenseApi`) and declared on `Window` in `src/vite-env.d.ts`,
so the renderer side is checked — but nothing verifies that `preload.cjs` actually
implements that interface. A missing channel surfaces at runtime, not at build.

## Document shell

`index.html` declares `lang="vi"`, `charset="UTF-8"` and a responsive viewport,
titles the page "Quản lý chi tiêu", and contains exactly one mount node
(`<div id="root">`) plus one module script pointing at `/src/main.tsx`. There is no
`<meta http-equiv="Content-Security-Policy">` — the same deliberate relaxation the
Tauri config expressed as `csp: null`. The defence is the sandbox, not a CSP.

## Version

`package.json` owns it, and electron-builder reads it from there. See
[release-process](../rule/release-process.md).

## What is not tracked

The root `.gitignore` covers logs, `node_modules`, `dist`/`dist-ssr`, `*.local`,
the electron-builder output `release/`, the unpackaged run's `dev-data.db`, editor
and Visual Studio cruft, and the local `skill-support-commit` state. There is no
longer a second ignore file — `src-tauri/.gitignore` went with the crate.

## See also

- [dev-and-release-commands](../rule/dev-and-release-commands.md) — which command to run when
- [build-scripts](../behavior/build-scripts.md) — what the Python helpers do
- [ci-pipeline](../rule/ci-pipeline.md)
