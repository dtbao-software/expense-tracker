# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The version lives in `package.json` and nowhere else; run
`python docs/scripts/bump-version.py <version>` to cut a release section here.

## [Unreleased]

### Added

- **Keyboard-first entry, built around input time.** Logging a typical expense needs
  no mouse: `Ctrl+Alt+N` → amount → `Enter` → `Esc`.
  - `Ctrl+Alt+N` works system-wide and brings the entry form up even while the app
    sits in the tray.
  - The caret is already in the amount field on open and after picking a day.
  - Short amounts: `k` = nghìn, `tr` (or `m`) = triệu — `50k` → 50.000 ₫,
    `2tr` → 2.000.000 ₫.
  - `Alt+1…9` picks a category (numbers appear while `Alt` is held); arrow keys move
    inside the category group, and `Enter` there saves.
  - The last category used is remembered across restarts.
  - A save shows "Đã lưu 50.000 ₫ · 🍜 Ăn uống" under the button for 3 seconds.
  - `Esc` clears the form, and on an empty form puts the window back in the tray.

### Fixed

- A failed save in the entry form showed `Error:` before the Vietnamese message.

### Changed

- **Platform: Tauri v2 (Rust) → Electron.** The React UI is unchanged; the Rust
  backend was rewritten as an Electron main process under `electron/`. Feature
  parity is complete: tray, close-to-hide, single instance, autostart with
  `--autostart`, notifications, and the once-a-day reminder.
- SQLite now goes through Node's built-in `node:sqlite` instead of `rusqlite`, so
  there is no native module to rebuild for Electron and nothing to unpack from the
  asar. `data.db` keeps the same schema and the same location next to the `.exe`,
  so an existing database opens unchanged.
- The renderer talks to the main process over a context-isolated, sandboxed preload
  bridge (`window.api`) instead of Tauri's `invoke`/`listen`. The Vietnamese error
  strings still arrive as an `Error` message.
- The version's single source of truth moved from `src-tauri/Cargo.toml` to
  `package.json`.
- The installer is built by electron-builder into `release/`. It is still a
  per-user NSIS setup with a folder-choice page and no administrator prompt, but it
  is now roughly 100 MB rather than a few MB — the cost of bundling Chromium.
- CI dropped `cargo fmt`, Clippy and `cargo test` for `pnpm test` (`node --test`).
  The 12 Rust unit tests were ported to 16 Node tests.
- `build-run-dev.py` now starts Vite itself and launches Electron against it.
- **Windows now knows the app as `expense-tracker`** — the Start menu shortcut, the
  Add/Remove Programs entry, the install folder
  (`%LOCALAPPDATA%\Programs\expense-tracker`), the executable and the installer
  filename. The interface is unchanged and still Vietnamese: the window title, tray
  tooltip and notification title read "Quản lý chi tiêu". `appId` stays
  `com.dtbao.quanlychitieu` so the autostart entry and the notification identity
  are not orphaned.

### Fixed

- `2026-02-31` and other impossible dates are rejected. The Rust version checked
  only a bare 1–31 day range.
- A duplicate category name is detected by SQLite's extended result code rather
  than by matching the string `UNIQUE` in the driver's English error text.
- A changed app icon can no longer fail to reach the binary while the build stays
  green; electron-builder re-embeds `build/icon.ico` on every package.

### Removed

- The `src-tauri/` crate, the Rust toolchain requirement, and the five Tauri
  plugins (opener, notification, autostart, single-instance, tray).

## [0.1.0] - 2026-08-15

### Added

- Month calendar showing the total spent on each day, with heat shading relative to
  the busiest day of that month, and a summary comparing the month against the
  previous one.
- Expense entry: grouped-digit amount field, quick-add chips, category chips, native
  date picker, optional note. Ctrl+N jumps straight to it.
- Day detail list with per-row delete.
- User-defined categories — add, rename, change icon, delete — with a guard that
  refuses to delete a category that still has expenses.
- Daily reminder at a configurable time: fires at most once a day, and only when
  nothing has been logged that day. Opens the input form from the notification, the
  tray, or on login when the time has already passed.
- Tray-resident lifecycle: closing the window hides it, a second launch raises the
  existing one, and the app can start with Windows.
- SQLite storage in a single `data.db` next to the executable, with its path shown
  in Settings and a button to open the folder.
- Per-user NSIS installer that needs no administrator rights and lets the user
  choose the install folder.
- Custom app icon generated from `app-icon.svg`.
- CI on every branch: TypeScript build, `cargo fmt`, Clippy with warnings denied,
  and the Rust test suite.
- Release pipeline: pushing a tag `v*` builds the NSIS installer on Windows and
  publishes it as a GitHub Release, guarded by a check that the tag matches the
  version in `Cargo.toml`.
- Helper scripts: `build-release.py` (local installer build), `build-run-dev.py`
  (dev run with database and reminder fixtures), `bump-version.py` (set the version
  everywhere from one argument).
- Project memory bank under `docs/memory-ai/` — a plain-text description of the
  whole system, wired into `CLAUDE.md` — and this changelog.

### Notes

- `src-tauri/Cargo.toml` is the single source of truth for the version. Neither
  `src-tauri/tauri.conf.json` nor `package.json` carries a `version` key.
- Known limitation: an expense can be added and deleted but not edited.
- Known limitation: there is no schema migration path yet, so an existing
  `data.db` cannot gain a column.
