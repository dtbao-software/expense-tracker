---
title: Active Context
updated: 2026-08-16
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

The platform conversion from Tauri v2 (Rust) to Electron, done in the working tree
and not yet committed. The app is feature-complete and verified; no feature work is
in flight.

## Recent changes

Uncommitted, on `developing`:

- `src-tauri/` deleted. New `electron/` holds `main.js` (window, tray, autostart,
  scheduler, 15 IPC handlers), `preload.cjs` (the `window.api` bridge), `db.js`
  (`node:sqlite`), `reminder.js` (pure decision), and two `node:test` suites.
- `src/` touched in three places only: `App.tsx` uses `api.onOpenInput`,
  `Settings.tsx` uses `api.revealDataFile`, and `lib/api.ts` calls `window.api`
  instead of `invoke`. `vite-env.d.ts` declares that global.
- `vite.config.ts` gained `base: "./"` and dropped the Tauri env handling.
- `electron-builder.yml` replaces `tauri.conf.json`; icons split into
  `build/icon.ico` (installer) and `electron/icons/` (window + tray).
- The Windows-facing name is now `expense-tracker` (`package.json` `name`,
  `productName`, `executableName`, `shortcutName`). `appId` deliberately stays
  `com.dtbao.quanlychitieu`, and the in-app Vietnamese strings are untouched.
- Version moved from `src-tauri/Cargo.toml` to `package.json`; `bump-version.py`,
  `build-release.py`, `build-run-dev.py`, both workflows, README, CHANGELOG and
  CLAUDE.md updated to match.
- The whole memory bank rewritten for the new platform, plus a new
  `rule/platform-conversion.md`.

Verification actually run: `pnpm build` clean, 16/16 tests pass, dev run and
packaged run both driven over CDP through the full `window.api` surface, and the
reminder observed firing once and then not re-firing on the next tick. The NSIS
installer builds (`release/expense-tracker-0.1.0-setup.exe`, ~100 MB).

## Next steps

1. Commit the conversion, then run the installer once on a clean profile to confirm
   the per-user install path and the Windows toast attribution.
2. Add the first frontend tests around `src/lib/format.ts` — pure functions.
3. Decide whether to add a linter to replace the dropped `cargo fmt` / clippy gate.
4. Decide on a schema-migration approach before any column is added.

## Active decisions

- **`node:sqlite` over `better-sqlite3`.** Chosen so there is no native module to
  rebuild against Electron's ABI and nothing to unpack from the asar; verified
  working on Electron 43 / Node 24.18. Accepted risk: Node still marks it
  experimental.
- **The version lives only in `package.json`**, which electron-builder reads
  directly. `pnpm-lock.yaml` does not record the root package's version, so unlike
  the Cargo arrangement there is no lockfile to patch alongside it.
- **`db.js` and `reminder.js` must never import `electron`.** That rule is what
  lets `pnpm test` run on plain Node in CI with no display.
- **Preload is `.cjs`** because `sandbox: true` forbids an ESM preload; the package
  is otherwise `"type": "module"`.
- The reminder's `FireLock` and the `AtomicBool` pending flag were dropped, not
  ported — correctness now rests on the main process being single-threaded and
  `tick` being fully synchronous. Recorded in
  [rule/platform-conversion.md](rule/platform-conversion.md) as an invariant to
  protect.
- `src-tauri/target/` and `src-tauri/gen/` still sit on disk untracked (several GB
  of Rust build output). Safe to delete; left alone rather than removed silently.
- CI still does not bundle the installer on a normal push; only a tag does.
