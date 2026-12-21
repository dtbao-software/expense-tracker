# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The version lives in `[workspace.package]` of the root `Cargo.toml` and nowhere
else; run `python docs/scripts/bump-version.py <version>` to cut a release section
here.

## [Unreleased]

## [0.7.0] - 2026-12-21

### Added

- **Income in the REST API.** A record in an income category is an income; it is
  added, edited and deleted through `/api/expenses` like an expense.
  `/api/months/…` gains `incomes`, `incomeDayTotals` and `incomeTotal`;
  `/api/categories/income` lists the income categories; `/api/stats/income/…`
  mirrors the three stats routes. Categories take an optional `kind` (`expense` or
  `income`): changing it moves the category with all its records to the other side,
  and back. Everything that existed keeps meaning spending only, so older apps show
  the same figures. The change log says "khoản thu" for income.
- **Income in the entry form.** A `Chi | Thu` switch beside the amount; typing `+` in
  the amount field switches to Thu and `-` back, so `+`, `15tr`, Enter logs a salary
  from the keyboard. Thu has its own categories, quick amounts and remembered
  category. The form returns to Chi after every save, Esc or Ctrl+N, so logging an
  expense takes exactly the keys it did. The day list shows both, income with a `+`
  and in green, and names the day's Thu and Chi when it has income.
- **Income in the month view.** Once a month has income, "Tổng thu" and "Còn lại" (income
  minus spending, with a minus sign when negative) stand beside "Tổng chi tháng", and
  a day with income shows a small green `+15tr` by its number. The cell tint still
  means spending only. On a phone the calendar's amounts are no longer cut short.
- **Income categories in Settings.** A `Chi | Thu` switch over the category list shows
  one side at a time; adding, renaming, deleting and undo work on both. While editing
  a category, "Chuyển sang Thu" (or "Chuyển sang Chi") moves it with everything logged
  in it to the other side, for income that was logged as an expense category until
  now; the same button there brings it back.
- **Income in Stats.** A `Chi | Thu` switch turns the chart, its figures and the month
  comparison to either side. Income is drawn in green, and its colours read the
  other way round: earning more than last month is green, less is red.
- **Income over MCP.** `list_categories` returns both sides, each category with its
  `kind`, and the new `list_incomes` reads income. `add_expense`, `update_expense` and
  `delete_expense` work on both: the category decides the side. `list_expenses`, the
  totals and `reconcile_statement` stay on spending, so a salary is never matched
  with a bank debit of the same amount.

### Changed

- **Database schema 4: an income side.** A category is now an expense or an income
  one, and a record is on the side of its category. Upgrading changes no existing
  record: every existing category becomes an expense category, and every account
  gets four income categories (Lương, Thưởng, Làm thêm, Thu khác; a name the
  account already uses is skipped). Month, day, category and suggestion figures
  count expenses only, as before. Before upgrading, the server writes a complete
  copy beside the database, `server-v3-<date>-<time>.bak.db`, and refuses to start
  if it cannot. A 0.6.0 server refuses an upgraded database; to go back, see
  `docs/deploy/server.md`.
- CI artifacts expire after 7 days and release build artifacts after 1 day, so old
  copies no longer fill the repository's artifact storage quota and block a release.

## [0.6.0] - 2026-12-10

### Added

- **"Thống kê" tab** (`#thong-ke`): spending as a bar chart over five ranges ending
  with the month on screen: per day over 1, 3, 6 or 12 months, and per month over
  12 months. Total, average and the biggest day or month above the chart; point at
  or tap a bar, or walk them with the arrow keys, to read its day and amount. The
  last range picked is remembered.
- **Month comparison** under the chart: this month against last month in amount and
  percent, whole month against whole month, and while the month is running also the
  same days of last month (1st to today, or to its last day if shorter), plus every
  category's change on that basis. Changes say "Tăng"/"Giảm" as well as being red
  or green.
- **`/mcp`: the expense book for AI assistants.** The server now answers the Model
  Context Protocol (Streamable HTTP, stateless) at `/mcp`, so Claude Code or Claude
  Desktop can read the account's data. It is opened by a **personal access token**
  (`Authorization: Bearer qlct_…`), created, listed and revoked at
  `/api/account/tokens`. A token opens `/mcp` only, never `/api`; a login session
  never opens `/mcp`. Only the token's SHA-256 is stored; a token does not expire,
  and a password change or reset ends every token of the account. Creating and
  revoking tokens is written to the change log.
- **Bank statement reconciliation over MCP.** Read tools `list_categories`,
  `list_expenses`, `daily_totals`, `monthly_totals`, and `reconcile_statement`:
  given the debit lines of a bank statement, it matches each line to an expense of
  the same amount on the same day, then up to `day_window` days apart (default 1),
  and reports the lines missing from the book, the expenses missing from the
  statement (cash, another card, a typo) and each day whose totals differ. The
  statement is not stored. Claude reads the statement file itself, so any bank's
  format works.
- **Fixing the book over MCP.** `add_expense`, `update_expense` (changes only the
  fields given) and `delete_expense` apply the app's own rules and write the change
  log; the admin log marks those rows "trợ lý AI (MCP)".
- **Monthly bank statement reminder.** From a day of the month chosen in Settings
  ("Đối chiếu sao kê", 1-28, default the 1st, on by default), a quiet strip above
  the calendar and the Stats tab asks to get last month's bank statement and have
  Claude compare it with the book. "Đã đối chiếu" ends it for that month; "Để sau"
  hides it until the app is opened again. It never takes the focus. The desktop
  app also raises one system notification per month on each PC, without opening
  its window.
- **"Kết nối Claude (MCP)" in Settings.** Create a token with a name, copy it and a
  ready `claude mcp add --transport http chitieu <server>/mcp --header …` command
  (shown once), see when each token was last used, and revoke it with a second
  press.
- **Range totals.** `GET /api/stats/days/{from}/{to}` (at most 366 days),
  `/api/stats/months/{from}/{to}` and `/api/stats/categories/{from}/{to}` add up
  the account's spending per day, per month and per category over a date range.

### Fixed

- **Whole tens of millions lost a zero in compact amounts**: 10.000.000 ₫ read
  "1tr" (and 20.000.000 ₫ "2tr") in the calendar cells; now "10tr", "20tr".

### Changed

- **Database schema version 3** adds the `access_tokens` table. An older database
  is upgraded in place on start. A 0.5.0 server refuses a version-3 file, so the
  server cannot be rolled back to 0.5.0 once this one has opened the database.

## [0.5.0] - 2026-11-25

### Added

- **`expense-server install` on Linux.** `sudo ./expense-server install` sets the
  server up in one go: binary and installers in `/opt/expense-server`, the
  `expense` system user, data in `/var/lib/expense-server`, a systemd service that
  starts with the machine, LAN port 80 forwarded to 8787 so `http://chitieu.local/`
  works (left alone when another service already serves port 80 on the LAN),
  ufw/firewalld opened, and the first administrator when there is none.
  `--dry-run` previews every step. Re-running it updates the binary and keeps the
  data; `uninstall` removes the setup and keeps the data unless `--purge`.
- **`expense-server install` on Windows.** From an Administrator PowerShell,
  `.\expense-server.exe install` copies the server to
  `C:\Program Files\Expense Tracker Server` (data in `C:\ProgramData\expense-server`),
  registers a Scheduled Task that runs it as SYSTEM at boot with no time limit,
  forwards port 80 to 8787 (`netsh interface portproxy`), opens Windows Firewall and
  creates the first administrator; `--dry-run` and `uninstall [--purge]` work as on
  Linux.

### Changed

- **`chitieu.local` without a flag.** `expense-server serve` now listens on
  `0.0.0.0:8787` by default and always answers mDNS for `chitieu.local` when it is
  reachable from the LAN; `--lan-name` is gone (a unit that still passes it fails
  to start, naming the flag). A loopback `--bind` turns the name off, which the
  server says at start; a name that cannot be announced is a warning, not an
  error. For a tunnel-only server pass `--bind 127.0.0.1:8787`.

## [0.4.0] - 2026-11-25

### Changed

- **The app is now called Expense Tracker.** Window title, tray, notifications,
  the web page and the sign-in card say *Expense Tracker*; the program is
  `expense-tracker.exe`, and the release files are named without spaces
  (`expense-tracker_<v>_x64-setup.exe`, `expense-tracker_<v>_amd64.deb`,
  `expense-tracker_<v>_amd64.AppImage`), so GitHub no longer turns
  "Quản lý chi tiêu" into `Qu.n.ly.chi.tieu`. The interface stays Vietnamese, and
  the saved server address and sign-in carry over.
  **Upgrading from 0.3.0 or older:** the new name installs as a separate app.
  Uninstall *Quản lý chi tiêu* first (Windows: *Settings → Apps*; Linux: remove the
  old package). Otherwise both start with Windows, and since they share one
  single-instance lock, whichever starts first is the one that opens.

## [0.3.0] - 2026-11-25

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
  Hoàn tác" for 8 seconds (it waits while the pointer or the focus rests on it);
  *Hoàn tác* brings the expense back with the same amount,
  category, day and note. Still one click and no dialog to delete. When the delete
  was done from the keyboard, the focus moves to *Hoàn tác*.
- **Edit a saved expense.** A click on a row of the day list (or its pencil) opens
  it in the entry form, marked *Đang sửa khoản đã lưu*, with the amount selected so
  typing replaces it. *Lưu thay đổi* (or Enter) saves it in place; *Hủy* or Esc
  leaves without saving. Changing the day on the calendar while editing moves the
  expense to that day. The server takes it at `PUT /api/expenses/{id}` and records
  it in the change log as "Sửa khoản chi <before> → <after>".
- **Undo after deleting a category.** The deleted row turns into "Đã xóa loại … ·
  Hoàn tác" in its place for 8 seconds, as for an expense, so the next row's *Xóa*
  no longer slides under the pointer. A restored category comes back at the end of
  the list (its `Alt` + số shortcut changes accordingly).
- **A `.local` name on the home network.** `expense-server serve --bind 0.0.0.0:8787
  --lan-name chitieu` answers mDNS for `chitieu.local`, so other machines on the LAN
  open `http://chitieu.local:8787` instead of typing an IP address. Off by default;
  it refuses a loopback `--bind`, since nothing on the LAN could connect. See
  *docs/deploy/server.md*, section 4b. The desktop app takes `chitieu.local:8787`
  typed without a scheme as `http://`, like `localhost` and IP addresses.
- **CI builds you can download.** A push to `developing` or `main`, or a manual run
  of the CI workflow, also uploads the Windows installer (`windows-installer`) and
  one `expense-server` binary per OS (`server-windows-x86_64`,
  `server-linux-x86_64`), next to the Linux bundles every push already had. Other
  branches only run the checks.

### Changed

- **Two download links: Windows and Linux.** The sign-in page and *Cài đặt → Tải
  ứng dụng* list one installer per platform, the newest version in its name: the
  Windows setup `.exe` and the Linux `.AppImage`. The `.deb`, older versions and
  other files left in `downloads/` are no longer listed (their URLs still work).

### Fixed

- **Findings of the second first-time-user review (web).**
  - After ‹ or › the day card kept the day selected in the previous month and showed
    it as empty (for example "24/11/2026 — 0 ₫" while looking at October). Moving
    to another month now selects today in the current month, else the 1st.
  - "Nhập số tiền lớn hơn 0." stayed on screen after a quick-amount chip had already
    filled the amount; it now goes as soon as the amount is there.
  - A new category saved with no icon showed an empty square, because the "☕" in
    the icon field was only a placeholder. The field now says what it is for (a line
    under it and a tooltip), and a blank icon becomes 📌, which the field shows.
  - The day field opened the browser's date picker, which followed the browser's
    language (November, Su Mo Tu, Clear) and started the week on Sunday. It now
    opens a Vietnamese month grid that starts on Monday like the calendar, with
    *Hôm nay* and *Hôm qua*; arrows move the day, Enter picks, Esc closes without
    clearing the form.
  - The hint "Esc xóa" read like deleting something; it now says "Esc làm trống".
  - A filled button disabled for a missing input (*Thêm*, *Tạo tài khoản*) faded to
    a dim blue that still looked pressable; it now turns grey like the others. A
    button disabled while busy (*Đang lưu…*) keeps its colour.
  - The browser tab had no icon and always read "Quản lý chi tiêu"; it now shows
    the app icon and reads "Cài đặt — Quản lý chi tiêu" on Settings.
  - Messages no longer move the page under the pointer: the sign-in and entry-form
    errors sit in a line that is always there, and Settings messages float at the
    bottom of the window (with a close button) instead of pushing the cards down.

- **Findings of a first-time-user review of the web app and the desktop app.**
  - The browser's Back (and a phone's back gesture) on *Cài đặt* left the app; each
    view is now a history entry (`#cai-dat`), so Back returns to the calendar.
  - Tab reached the note only after four invisible stops inside the date field; the
    date field, and the reminder time in Settings, are now one Tab stop each.
  - On a 1366×768 laptop browser, or the desktop window at its minimum size, the
    day's list began below the bottom edge, so an expense just saved was out of
    sight. The entry form tightens on screens up to 820px tall.
  - The desktop app's first start put the cursor under the empty server address;
    sign-in now focuses the first empty field, on open and after a "missing"
    message, and marks it.
  - The sign-in page and Settings told every visitor that the administrator must put
    installers in the server's `downloads` folder. With no installer, the sign-in
    page leaves the card out and Settings says only that there is nothing to
    download yet; administrators still see where installers go.
  - Keyboard hints (`Alt` + số, Enter / Esc) no longer show on touch screens.
  - The delete button in the day list has a tooltip.
  - Weekday names sit over the day numbers, so a wide window no longer makes a date
    look as if it belongs to the column beside it.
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
