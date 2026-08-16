---
title: Dev and Release Commands
category: rule
order: 4
purpose: Which command to run for which job, and when to prefer the Python helper.
status: active
updated: 2026-08-16
source: README.md, package.json, docs/scripts/build-release.py, docs/scripts/build-run-dev.py, docs/scripts/bump-version.py
confidence: confirmed
keywords: pnpm dev, pnpm dev:app, pnpm test, pnpm dist, build-release.py, build-run-dev.py
---

# Dev and Release Commands

> A dev run needs **two** processes now, which is exactly why `build-run-dev.py` is the sanctioned path — it starts both and adds the guards that turn a cryptic failure into a sentence.

## Raw commands

```
pnpm install     # dependencies (downloads Electron once, ~100 MB)
pnpm dev         # Vite dev server on :1430 — half of a dev run
pnpm dev:app     # Electron against that server — the other half, second terminal
pnpm build       # tsc + vite build — frontend check only, not an app build
pnpm test        # node --test over electron/*.test.js
pnpm dist        # pnpm build + electron-builder --win → release/
```

The Tauri CLI used to start Vite for you via `beforeDevCommand`. Nothing does that
now: `pnpm dev:app` against no dev server opens a window on a dead URL and shows a
blank page. Run both, or use the helper.

## Preferred: the helpers

```
python docs/scripts/build-release.py              # tests -> frontend -> NSIS
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # starts BOTH halves
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev DB, start from empty
python docs/scripts/build-run-dev.py --remind-now --autostart
python docs/scripts/build-run-dev.py --cdp        # DevTools at http://127.0.0.1:9222
```

Use `--remind-now --autostart` to reproduce the awkward case by hand: logged into
Windows, reminder time already passed, nothing entered yet.

What the helpers add over the raw commands, and why it is worth the indirection, is
in [build-scripts](../behavior/build-scripts.md).

## Where the artifacts land

| Thing | Path |
|---|---|
| Installer | `release/expense-tracker-<version>-setup.exe` |
| Unpacked app | `release/win-unpacked/` |
| Dev database | `dev-data.db` at the repo root |
| Installed database | next to the installed `.exe` |

`release/` and `dev-data.db` are both gitignored.

## Debugging the renderer

There is no menu and therefore no F12. Append `--remote-debugging-port=9222`
(or use `--cdp`) and attach a Chromium DevTools client to
`http://127.0.0.1:9222`. That also makes the renderer scriptable over CDP, which
is how the port was verified end to end.

## Version numbers

The version lives in `package.json` and nowhere else. Set it with
`python docs/scripts/bump-version.py <version>`, which also writes the README badge
and the changelog section. Full flow in [release-process](release-process.md).

## See also

- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
- [ci-pipeline](ci-pipeline.md)
- [release-process](release-process.md)
