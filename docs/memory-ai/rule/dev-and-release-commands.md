---
title: Dev and Release Commands
category: rule
order: 4
purpose: Which command to run for which job, and when to prefer the Python helper.
status: active
updated: 2026-11-24
source: README.md, package.json, docs/scripts/build-release.py, docs/scripts/build-run-dev.py, docs/scripts/bump-version.py
confidence: inferred
verified_at: 2026-11-24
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
pnpm dist        # pnpm build + electron-builder --win --publish never → release/
```

`pnpm dist` passes `--publish never`, so electron-builder never tries to upload
anything; the release workflow publishes with `gh` instead.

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
Windows, reminder time already passed, nothing entered yet. `--remind-now` sets the
reminder to 00:01 and deletes today's entries, and it needs an existing
`dev-data.db` — with no dev database yet it only prints a warning, so run once
first. `--reset-db` and `--remind-now` cannot be combined: the script refuses,
because the reminder settings live in the database `--reset-db` deletes.

`build-release.py` does **not** call `pnpm dist`. It runs `pnpm test` (unless
`--skip-tests`), `pnpm build`, then `pnpm exec electron-builder --win` directly —
without `--publish never`. It also refuses to start while `expense-tracker.exe` is
running, since the running copy locks its own `.exe` under `release/win-unpacked`.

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
`http://127.0.0.1:9222`. That also makes the renderer scriptable over CDP.
🟡 inferred: this is said to be how the Electron port was verified end to end; no
commit or file records that run.

## Version numbers

The version lives in `package.json` and nowhere else. Set it with
`python docs/scripts/bump-version.py <version>`, which also writes the README badge
and the changelog section. Full flow in [release-process](release-process.md).

## See also

- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
- [ci-pipeline](ci-pipeline.md)
- [release-process](release-process.md)
