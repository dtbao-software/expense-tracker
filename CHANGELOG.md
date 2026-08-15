# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The version lives in `src-tauri/Cargo.toml` and nowhere else; run
`python docs/scripts/bump-version.py <version>` to cut a release section here.

## [Unreleased]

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
