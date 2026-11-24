---
title: Dev and Release Commands
category: rule
order: 4
purpose: Which command to run for which job - desktop, web, server - and when to prefer the Python helper.
status: active
updated: 2026-11-24
source: package.json, vite.config.ts, src-tauri/tauri.conf.json, Cargo.toml, crates/expense-server/src/cli.rs, docs/scripts/build-release.py, docs/scripts/build-run-dev.py, docs/scripts/bump-version.py
confidence: confirmed
verified_at: 2026-11-24
keywords: pnpm tauri dev, pnpm tauri build, pnpm dev, pnpm build, pnpm test, cargo test --workspace, cargo fmt --all, cargo clippy --workspace, cargo run -p expense-server, build-release.py, build-run-dev.py, --no-server, --cdp
---

# Dev and Release Commands

> Build the frontend first, then work from the repo root: one Cargo workspace, one `target/`. The Python helpers are the sanctioned path for running the desktop app and for Windows release builds.

## Raw commands (repo root)

```
pnpm install
pnpm build                          # tsc + vite -> dist/ (also what the server embeds)
pnpm test                           # node --test over src/lib/*.test.js
cargo test --workspace              # core, server (needs dist/), desktop
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo run -p expense-server -- serve --data target/dev-server/data   # a local server on :8787
cargo run -p expense-server -- create-user <name> --admin --data target/dev-server/data
pnpm dev                            # web app in a browser on :1430, /api proxied to :8787
pnpm tauri dev                      # desktop app in dev (starts Vite itself)
pnpm tauri build                    # release desktop bundle (NSIS on Windows, deb+AppImage on Linux)
pnpm tauri icon app-icon.svg        # regenerate the icon set
```

Rust must be on PATH (`~/.cargo/bin` on the owner's machine is not on every
shell's PATH). The server must be rebuilt after `pnpm build` to serve a new web app.

## Preferred: the helpers

```
python docs/scripts/build-run-dev.py              # dev server (dev / dev-password) + desktop dev run
python docs/scripts/build-run-dev.py --no-server  # use a server you run yourself
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev server's data first
python docs/scripts/build-run-dev.py --remind-now --autostart
python docs/scripts/build-run-dev.py --cdp        # WebView2 DevTools on http://127.0.0.1:9222

python docs/scripts/build-release.py              # tests -> NSIS installer -> server zip
python docs/scripts/build-release.py --skip-tests --skip-server --open
```

In the dev app connect to `http://127.0.0.1:8787`. For the web app in a browser,
run the dev server (the helper, or `cargo run` above) and `pnpm dev`, then open
`http://localhost:1430`. Details in [build-scripts](../behavior/build-scripts.md).

## Where the artifacts land

| Thing | Path |
|---|---|
| Windows installer | `target/release/bundle/nsis/Quản lý chi tiêu_<version>_x64-setup.exe` |
| Linux bundles (CI/release only) | `target/release/bundle/deb/*.deb`, `target/release/bundle/appimage/*.AppImage` |
| Server zip (Windows, local) | `target/release/package/expense-server-<version>-windows-x86_64.zip` |
| Dev exe / dev server binary | `target/debug/quan-ly-chi-tieu.exe`, `target/debug/expense-server.exe` |
| Dev server data | `target/dev-server/data/server.db` |
| Desktop connection (dev and installed alike) | `%APPDATA%\com.dtbao.quanlychitieu\client.json` |

All of `target/` is ignored by the root `.gitignore`.

## Debugging

No menu, no F12 in the desktop app: `build-run-dev.py --cdp` and attach a Chromium
DevTools client to `http://127.0.0.1:9222`, or drive the page over CDP. The web app
is debugged in the browser's own DevTools. The server logs 5xx details and warnings
to stderr.

## Version numbers

Only in `[workspace.package]` of the root `Cargo.toml`; set with
`python docs/scripts/bump-version.py <version>`. Full flow in
[release-process](release-process.md); dependency rules in
[dependency-pinning](dependency-pinning.md).

## See also

- [build-and-dev-environment](../architecture/build-and-dev-environment.md)
- [ci-pipeline](ci-pipeline.md)
- [server-cli](../interface/server-cli.md)
