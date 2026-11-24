---
title: Dev and Release Commands
category: rule
order: 4
purpose: Which command to run for which job, and when to prefer the Python helper.
status: active
updated: 2026-11-24
source: package.json, src-tauri/tauri.conf.json, docs/scripts/build-release.py, docs/scripts/build-run-dev.py, docs/scripts/bump-version.py
confidence: confirmed
verified_at: 2026-11-24
keywords: pnpm tauri dev, pnpm tauri build, pnpm build, pnpm test, cargo test, cargo fmt, cargo clippy, build-release.py, build-run-dev.py, --cdp
---

# Dev and Release Commands

> The raw commands work, but the two Python helpers are the sanctioned path — they add the guards that turn a cryptic failure into a sentence.

## Raw commands

```
pnpm install                     # frontend dependencies
pnpm tauri dev                   # run the whole app in dev (starts Vite itself)
pnpm build                       # tsc + vite build — frontend check only, not an app build
pnpm test                        # node --test over src/lib/*.test.js
cd src-tauri && cargo test       # the Rust tests
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings
pnpm tauri build                 # release build + NSIS installer
pnpm tauri icon app-icon.svg     # regenerate the icon set
```

`pnpm dev` alone starts only Vite — useful almost never; use `pnpm tauri dev`.
Rust must be on PATH for anything that compiles (`~/.cargo/bin` on the owner's
machine is not on every shell's default PATH).

## Preferred: the helpers

```
python docs/scripts/build-release.py              # cargo test + pnpm test -> frontend -> NSIS
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # run dev
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev DB, start from empty
python docs/scripts/build-run-dev.py --remind-now --autostart
python docs/scripts/build-run-dev.py --cdp        # DevTools / CDP at http://127.0.0.1:9222
```

Use `--remind-now --autostart` to reproduce the awkward case by hand: logged into
Windows, reminder time already passed, nothing entered yet. `--remind-now` needs an
existing dev database — with none it only prints a warning, so run once first.
`--reset-db` and `--remind-now` cannot be combined.

What the helpers add over the raw commands is in
[build-scripts](../behavior/build-scripts.md).

## Where the artifacts land

| Thing | Path |
|---|---|
| Installer | `src-tauri/target/release/bundle/nsis/Quản lý chi tiêu_<version>_x64-setup.exe` |
| Dev exe | `src-tauri/target/debug/quan-ly-chi-tieu.exe` |
| Dev database | `src-tauri/target/debug/data.db` |
| Installed database | next to the installed `.exe` |

All of `src-tauri/target/` is ignored by `src-tauri/.gitignore`.

## Debugging and driving the webview

There is no menu and therefore no F12. `build-run-dev.py --cdp` sets
`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`; attach a
Chromium DevTools client to `http://127.0.0.1:9222`, or drive the page over CDP
(real key events via `Input.dispatchKeyEvent`, state via `Runtime.evaluate`). That
is how the Tauri build was verified on 2026-11-24. In dev, `import('/src/lib/api.ts')`
from the page reaches the same bridge the components use. For an OS-level check of
the global shortcut, send the keys with Win32 `keybd_event` and read the window by
its title — see [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md).

## Version numbers

The version lives in `src-tauri/Cargo.toml` and nowhere else. Set it with
`python docs/scripts/bump-version.py <version>`, which also writes `Cargo.lock`,
the README badge and the changelog section (dry-run on a scratch copy 2026-11-24:
all four updated). Full flow in [release-process](release-process.md). Dependency
versions follow [dependency-pinning](dependency-pinning.md).

## See also

- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
- [ci-pipeline](ci-pipeline.md)
- [release-process](release-process.md)
