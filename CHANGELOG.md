# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The version lives in `[workspace.package]` of the root `Cargo.toml` and nowhere
else; run `python docs/scripts/bump-version.py <version>` to cut a release section
here.

## [Unreleased]

### Added

- **A change log on the server.** Every change to an account's data is recorded:
  expenses added or deleted, categories added, renamed or deleted, settings,
  password changes, and what administrators do (creating accounts, resetting
  passwords), including the `create-user`, `reset-password` and `import-db`
  commands. Each row says when, who acted, whose data it was and what changed. The
  log can only grow: nobody, administrators included, can edit or delete it through
  the app or its commands. Administrators read it in *Cài đặt → Nhật ký thay đổi*
  (newest first, 100 at a time with *Xem thêm*), or at `GET /api/admin/audit`.
  The database moves to schema version 2 on first start; a server refuses a
  database written by a newer version.
- **Suggestions for amounts you keep logging.** An amount saved at least 3 times in
  the same category within the last 60 days appears as a chip under the amount
  field (for example `23k ☕`, up to 10 of them, most frequent first). A click fills
  that exact amount and its category; Enter saves. Until an account has such
  amounts, the `+20k` … `+200k` chips stay as before. The keyboard path is unchanged.
- **Undo after deleting an expense.** The deleted row turns into "Đã xóa … ·
  Hoàn tác" for 5 seconds; *Hoàn tác* brings the expense back with the same amount,
  category, day and note. Still one click and no dialog to delete. When the delete
  was done from the keyboard, the focus moves to *Hoàn tác*.

### Fixed

- **Phones and other touch screens.** The delete button in the day list was only
  revealed by hovering, so a phone could not see it; it now always shows on a touch
  screen. Buttons, category chips and the view switcher grow to a 44px target there,
  and the browser's grey tap flash is gone. The desktop layout is unchanged.
- **Settings behave like native forms.** Editing a category: the name field takes
  the focus, Enter saves, Esc cancels, and the focus returns to *Sửa*. *Thêm* stays
  disabled until a name is typed instead of complaining afterwards. Esc cancels a
  password reset in *Người dùng*. The reminder switch and time go back to their
  saved value when saving fails, instead of showing a state that was not saved. A
  success message now hides itself after 4 seconds; errors stay.
- Switches answer the press like iOS: the knob stretches while held, toward the
  side it will move to. The footer shows `©` instead of `@`.

## [0.2.0] - 2026-11-24

From this version the product has three parts, released together: a server, the
web app it serves, and the desktop app for Windows and Linux. See
[docs/deploy/server.md](docs/deploy/server.md).

### Added

- **A server (`expense-server`) for Linux and Windows.** It holds every account's
  data in SQLite, serves the web app and the API, and offers the desktop installers
  for download. It listens on `127.0.0.1:8787` and is meant to be published through
  a Cloudflare Tunnel.
  - Accounts: each has its own expenses, categories and settings. An administrator
    creates accounts and resets passwords (in *Cài đặt → Người dùng* or on the
    command line); there is no sign-up page. Anyone can change their own password.
  - Sign-in is locked for a minute after five wrong passwords.
  - `expense-server import-db` brings a 0.1.0 `data.db` into an account.
- **The web app**: everything the desktop app shows, in any browser, phones
  included (one column below 900 px). The sign-in page also offers the desktop app.
- **The desktop app for Linux**, as `.deb` and `.AppImage`.
- The release ships five files from one tag: the Windows installer, the two Linux
  bundles, and the server for Linux and for Windows, each server archive carrying
  all the installers.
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
- Unit tests for the entry helpers in `src/lib`, run by `pnpm test` in CI, in the
  release workflow and in `build-release.py`.

### Fixed

- `2026-02-31` and other impossible dates are rejected; the check was only a bare
  1–31 day range.
- A duplicate category name is detected by SQLite's extended result code rather
  than by matching the string `UNIQUE` in the driver's English error text.

### Changed

- **Breaking: the desktop app is a client of a server.** It keeps no `data.db` of
  its own any more. On first start it asks for the server's address and an
  account, and remembers both. Saving needs the connection; without it the app
  names the unreachable server and keeps what was typed. A 0.1.0 `data.db` is left
  where it is and is imported with `expense-server import-db`.
- The reminder checks the account on the server (anything logged from the web or
  another computer counts) and fires once a day per computer.
- Each window or tab reloads the month when it regains focus, so changes made
  elsewhere show up.
- The version now lives in `[workspace.package]` of the root `Cargo.toml`: one
  Cargo workspace holds the desktop app, the shared core and the server.
- **A cleaner, Apple-style interface** built on a shared shadcn/ui kit:
  - One header row: the month with `‹ Hôm nay ›` beside it, and a segmented switch
    between the calendar and Settings. The month summary sits on top of the calendar.
  - The amount field is the largest thing on the entry form; the date field reads
    "Hôm nay" / "Hôm qua"; the selected category is highlighted in blue.
  - A saved expense drops into the day's list with a brief highlight; the list now
    has room at the default window size and scrolls on small windows.
  - Presses respond on pointer-down; transitions use a smooth, non-bouncy spring.
    With Windows' "animation effects" off, movement becomes a simple fade.
  - Light and dark themes both keep text at a 4.5:1 contrast or better; high-contrast
    mode outlines the cards.
  - The copyright line moved to the bottom of Settings.
- The `@tauri-apps/*` npm packages are pinned to the minor of the matching Rust
  crates, so `tauri build` no longer refuses to bundle after a fresh install.

### Removed

- *Cài đặt → Dữ liệu* (the path of `data.db` and the button to open its folder): the
  data is on the server now.

The app was moved to Electron on the development branch and back to Tauri before
any release, so for v0.1.0 users the platform, the Windows install folder and the
app's identity are unchanged; an update installs over 0.1.0 and leaves its
`data.db` in place for the import.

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
