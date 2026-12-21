---
title: Progress
updated: 2026-12-17
---

# Progress

> Current delivery state — what works, what's left, known issues. Update at every checkpoint (feature shipped, milestone, direction change).

## What works

**On `developing` after v0.6.0 (`d7fd28a`..`b248944`, 2026-12-17, unreleased):** income
beside spending — entry form, calendar, day list, stats, Settings, REST and MCP; schema 4
with an automatic backup before the upgrade. Verified: fmt, clippy, all cargo tests,
`pnpm test` 67/67, `pnpm build`; a 0.6.0-made database read identically after the
upgrade and after a rollback; browser and isolated desktop walks. See
[data/income-side.md](data/income-side.md).

**On `developing` after v0.5.0 (`0765d43`..`e55555b`, 2026-12-10, unreleased):**
Stats tab (daily chart over 1/3/6/12 months, monthly over 12; total, average,
peak; hover/tap/keyboard), month comparison (whole month, same period,
per category, amount + %), `/mcp` with personal access tokens and tools to read,
reconcile a bank statement and fix the book (audited as via `mcp`), monthly
statement reminder (strip + desktop notification). Verified: cargo fmt/clippy/test
green, `pnpm test` 64/64, `pnpm build`; CDP walks on a local server (token
lifecycle + curl 401, real `/mcp` reconcile of the sample statement, chart totals
vs API, comparison vs hand computation, banner focus, delayed-response race).
🟡 Not seen: the real desktop notification; a real Claude Code client session.

**On `developing` after 0.2.0 (`977cfab`..`d1fb0e1`, 2026-11-24, unreleased):**
server change log readable by admins (append-only, atomic with every change, CLI
included); frequent-amount chips replacing the `+20k` chips; 5 s undo after a
delete; touch-friendly controls (44 px on coarse pointers, delete always visible);
Settings forms answer Enter/Esc, validate inline and revert failed reminder saves;
Switch stretches on press. Verified: `cargo test --workspace` 74/74, `pnpm test`
31/31, fmt + clippy clean, `pnpm build`; browser walks over CDP against a local
server for each card (suggestions, admin log + paging + 403 for a user, undo by
pointer and keyboard, touch metrics at 390×844 vs 1280×800, Settings keys, switch
press and reduced motion) and a final fast-path walk (`50k Enter` = 4 keys).

**Version 0.2.0 on `feat/server-split`** (up to `e63a586`, not yet tagged): one repo,
one Cargo workspace, three parts — see
[architecture/tech-stack-and-layout.md](architecture/tech-stack-and-layout.md).

- **Server** (`crates/expense-server`): accounts created by an admin (CLI or
  Settings), argon2id passwords, SHA-256-stored session tokens (web: `HttpOnly;
  SameSite=Strict` cookie renewed on use; desktop: bearer), 30-day sliding
  sessions, 5-attempt / 60 s per-username lockout counted before the password
  check, argon2 concurrency capped at min(CPUs, 8); REST API under `/api` with
  Vietnamese JSON errors everywhere; per-user isolation (other users' rows are "not
  found"); embedded web app with SPA fallback; public `/downloads`; CSP and
  hardening headers. CLI `serve | create-user | reset-password | import-db`.
  See [behavior/auth-and-sessions.md](behavior/auth-and-sessions.md),
  [interface/rest-api.md](interface/rest-api.md).
- **Core** (`crates/expense-core`): multi-user SQLite store (`user_version` 1, WAL),
  `MAX_AMOUNT` enforced, atomic import of a v0.1.0 `data.db` into an empty account.
- **Web app**: same React UI as the desktop, sign-in screen with the installers,
  Account / Users / Tải ứng dụng sections, one-column phone layout below 900 px,
  reload on window focus.
- **Desktop app** (Windows NSIS, Linux deb + AppImage): client of the server through
  the `api_request` proxy (path allow-list, no redirects), `client.json` (0600 on
  Unix) holding server URL + token + the per-machine reminder marker; sign-in screen
  with the server address; tray, autostart, `Ctrl+Alt+N`, and the reminder now
  reading settings and today's total from the server.
- Unchanged from 0.1.x: month calendar with heat shading, fast keyboard entry
  ([rule/fast-entry-goal.md](rule/fast-entry-goal.md)), Apple-style UI on the
  shadcn/ui kit (committed in `7701dbc`..`055328c`), categories with the delete guard.
- **Release automation**: `release.yml` builds the Windows app, the Linux app and
  Linux + Windows server archives (installers inside `downloads/`) from one tag.
  CI: Windows `check` + Linux `linux` job (bundles uploaded).

**Verified on 2026-11-24 (this sync, on `e63a586`):** `cargo test --workspace` 54/54
(core 19, server unit 7, `tests/api.rs` 9, `tests/hardening.rs` 6, `tests/web.rs` 3,
desktop 10); `pnpm test` 25/25.

**Run against a real server (2026-11-24, dev builds, Windows):**

- Web app in Chrome on `expense-server serve`: wrong then right password, `50k` +
  Enter → day 24 shows 50.000 ₫, `document.cookie` empty (HttpOnly), admin creates
  user `b`, `b` sees an empty month, sign-out survives a reload, phone-width layout
  one column without horizontal scroll, installer downloaded with identical SHA-256.
- Desktop app (`tauri dev`) against a local server, driven through the real window:
  connect + sign-in (`127.0.0.1:8787` normalised to `http://`), `Ctrl+Alt+N` from
  another app → `50k` → Enter → Esc lands on the server, an expense added by another
  client shows after focus, sign-in kept across a restart, server stopped → error
  naming the URL with the typed amount kept, password changed elsewhere → back to
  the connect screen with the address prefilled, `--remind-now` → the window came
  up on the entry form and `reminderLastFired` was written (the toast itself was
  not captured).
- Release server from `expense-server-0.2.0-windows-x86_64.zip` (Expand-Archive):
  serves 0.2.0, the embedded web app and the bundled installer (SHA-256 equal).
- `import-db` of a v0.1.0-schema fixture: 40 rows, month total equal to an
  independent `sqlite3` sum, source file hash unchanged.
- CI run 45393795937 on `a59939a`: Windows `check` and `linux` green, `.deb` and
  `.AppImage` built. CI run 45397161170 on `e63a586` (hardening) green on both.
- Cloudflare quick tunnel to the release server: HTTPS health 200, desktop-style
  bearer sign-in and a data call, web sign-in cookie (`HttpOnly; SameSite=Strict`),
  wrong password 401, web app with CSP through Cloudflare. A first attempt on this
  machine picked up `~/.cloudflared/config.yml` and joined the owner's named
  tunnel instead (trycloudflare answered 404); the guide now says to pass an empty
  `--config`.

## What's left

- Push the `v0.2.0` tag so `release.yml` runs for the first time; check the five
  published files (setup.exe, .deb, .AppImage, two server archives).
- A real named-tunnel deployment per `docs/deploy/server.md`; the web app on a
  real phone.
- Import the owner's real v0.1.0 `data.db` on a test server.
- Decide whether to remove the now-unused opener plugin (crate, npm package,
  `opener:default`).
- Tests: `compactVnd`, React components, the desktop network path, an end-to-end run.
- No account deletion/rename; no self-service password reset.
- No code signing (Windows SmartScreen warns).

## Known issues

- 🟢 `compactVnd` drops digits at multiples of ten million (10M → "1tr"). See
  [data/date-and-money-formats.md](data/date-and-money-formats.md).
- 🟢 Reminder marker is per machine, not per account: after account A's reminder
  fired, account B on the same PC is not reminded that day (inferred, untested).
- 🟢 `bump-version.py` refuses a duplicate changelog section only after rewriting
  `Cargo.toml`, `Cargo.lock` and the README badge.
- 🟢 The autostart notice reflects the requested value, not the re-read state.
- 🟢 A live `open-input` does not clear the pending flag; a reload re-opens the form.
- 🟢 The form's hint advertises `Ctrl+Alt+N` even when registering it failed.
- 🟢 `devUrl` port 1430 and the dev server address 8787 are duplicated by hand.
- 🟢 No `.gitattributes`: LF/CRLF-only diffs after builds.
- 🟡 `build-run-dev.py --remind-now` writes raw SQL against the server schema.
- 🟡 The project `CLAUDE.md` intro still describes SQLite next to the executable
  (outside the memory block; not edited by the memory sync).

Standing risks: a Tauri npm/crate minor mismatch passes `tauri dev` and fails at
`tauri build` ([rule/dependency-pinning.md](rule/dependency-pinning.md)); a stale
`dist/` silently ships a stale web app inside the server.
