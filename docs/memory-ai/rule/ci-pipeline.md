---
title: CI Pipeline
category: rule
order: 5
purpose: When CI runs, which gates the Windows and Linux jobs apply in what order, and what each deliberately skips.
status: active
updated: 2026-11-24
source: .github/workflows/ci.yml, package.json, src-tauri/tauri.linux.conf.json
confidence: confirmed
verified_at: 2026-11-24
keywords: check job, linux job, windows-latest, ubuntu-22.04, cancel-in-progress, pnpm build, pnpm test, cargo fmt --all, cargo clippy --workspace, cargo test --workspace, rust-cache, frozen-lockfile, libwebkit2gtk-4.1-dev, linux-bundles
---

# CI Pipeline

> Two jobs on every branch push: `check` on Windows (frontend build + tests, rustfmt, clippy, workspace tests) and `linux` on Ubuntu (the same gates plus the `.deb` / `.AppImage` bundles, uploaded as an artifact). Neither builds the Windows installer.

The release workflow is in [release-process](release-process.md).

## Triggers

`push` to every branch (`branches: ["**"]`, tags excluded) and `pull_request`.
`concurrency` keyed by workflow + ref with `cancel-in-progress: true`. Both jobs
carry `if: github.event_name != 'pull_request' || <head repo differs>`, so a
same-repo PR is covered by its push run and only fork PRs run on `pull_request`.

## `check` (windows-latest)

checkout → `pnpm/action-setup@v4` (10, **before** setup-node or its pnpm cache cannot
resolve) → `setup-node@v4` (22, `cache: pnpm`) → `pnpm install --frozen-lockfile` →
`pnpm build` (tsc + vite; also produces the `dist/` the server embeds) → `pnpm test`
→ `dtolnay/rust-toolchain@stable` (rustfmt, clippy) → `Swatinem/rust-cache@v2`
(workspace root) → `cargo fmt --all --check` → `cargo clippy --workspace
--all-targets -- -D warnings` → `cargo test --workspace`.

The order matters: `pnpm build` must precede the Rust steps, because
`crates/expense-server/tests/web.rs` asserts on the embedded `index.html`.

## `linux` (ubuntu-22.04)

`apt-get install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
libxdo-dev libssl-dev patchelf libfuse2` (WebKitGTK for Tauri, the app indicator for
the tray, FUSE for AppImage), then the same steps as `check`, then `pnpm tauri
build` (`tauri.linux.conf.json` → deb + appimage) and `upload-artifact`
`linux-bundles` (`target/release/bundle/deb/*.deb`,
`target/release/bundle/appimage/*.AppImage`, `if-no-files-found: error`).

It exists because no development machine builds Linux: CI is the only place the
Linux app and server are proven to compile and bundle.

🟡 **Status:** the `linux` job was added in `a59939a`; its result on GitHub was
pending at the time of this sync (not observed). The Windows `check` passing
locally was re-confirmed on 2026-11-24: `pnpm test` 25/25 and `cargo test
--workspace` all green.

## Deliberately not in CI

- The Windows NSIS bundle (`tauri build` on Windows): minutes of 2×-billed Windows
  time per push; `build-release.py` and the release workflow build it. So a Tauri
  npm/crate minor mismatch is first caught by the Linux job's `tauri build`
  (it runs the same check) or the release — see
  [dependency-pinning](dependency-pinning.md).
- macOS — not shipped.
- 🟡 No frontend linter or formatter (no ESLint, no Prettier); the Rust side has
  rustfmt and clippy.

## See also

- [dev-and-release-commands](dev-and-release-commands.md)
- [testing-conventions](testing-conventions.md)
- [release-process](release-process.md)
