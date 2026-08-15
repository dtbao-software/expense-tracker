---
title: Dev and Release Commands
category: rule
order: 4
purpose: Which command to run for which job, and when to prefer the Python helper.
status: active
updated: 2026-08-15
source: README.md, package.json, docs/scripts/build-release.py, docs/scripts/build-run-dev.py, docs/scripts/bump-version.py
confidence: confirmed
keywords: pnpm tauri dev, pnpm tauri build, cargo test, build-release.py, build-run-dev.py
---

# Dev and Release Commands

> The raw commands work, but the two Python helpers are the sanctioned path — they add the guards that turn a cryptic failure into a sentence.

## Raw commands

```
pnpm install                  # frontend dependencies
pnpm tauri dev                # run the whole app in dev
pnpm build                    # tsc + vite build — frontend check only, not an app build
cd src-tauri && cargo test    # the Rust tests
pnpm tauri build              # release build + NSIS installer
pnpm tauri icon app-icon.svg  # regenerate the icon set
```

`pnpm dev` alone starts only Vite — useful almost never; use `pnpm tauri dev`.

## Preferred: the helpers

```
python docs/scripts/build-release.py              # cargo test -> frontend -> NSIS
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # run dev
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev DB, start from empty
python docs/scripts/build-run-dev.py --remind-now --autostart
python docs/scripts/build-run-dev.py --cdp        # DevTools at http://127.0.0.1:9222
```

Use `--remind-now --autostart` to reproduce the awkward case by hand: logged into
Windows, reminder time already passed, nothing entered yet.

What the helpers add over the raw commands, and why it is worth the indirection, is
in [build-scripts](../behavior/build-scripts.md).

## Where the artifacts land

Installer:
`src-tauri/target/release/bundle/nsis/Quản lý chi tiêu_<version>_x64-setup.exe`.
Dev database: `src-tauri/target/debug/data.db`.

## Version numbers

The version lives in `src-tauri/Cargo.toml` and nowhere else. Set it with
`python docs/scripts/bump-version.py <version>`, which also writes `Cargo.lock`,
the README badge and the changelog section. Full flow in
[release-process](release-process.md).

## See also

- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
- [ci-pipeline](ci-pipeline.md)
- [release-process](release-process.md)
