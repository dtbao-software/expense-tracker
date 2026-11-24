---
title: Progress
updated: 2026-11-24
---

# Progress

> Current delivery state — what works, what's left, known issues. Update at every checkpoint (feature shipped, milestone, direction change).

## What works

**Platform: Tauri v2** again, on branch `build/tauri-platform` (not yet merged into
`developing`). See [rule/platform-conversion.md](rule/platform-conversion.md) for the
Tauri → Electron → Tauri round trip.

- Month calendar with per-day totals and heat shading; prev/next month and a
  "Hôm nay" jump.
- Expense entry: grouped-digit amount field, quick-add chips, category chips,
  native date picker, optional note. Validation in Rust with Vietnamese errors;
  impossible dates (`2026-02-31`) refused.
- **Fast keyboard entry** ([rule/fast-entry-goal.md](rule/fast-entry-goal.md)):
  caret in the amount field on open; `50k` / `2tr`; `Alt+1…9` and arrow keys for the
  category, badges while Alt alone is held; last-used category remembered
  (`last_category_id`); a "Đã lưu …" line for 3 s; Esc clears, or hides the window
  when the form is empty (`hide_window`); system-wide `Ctrl+Alt+N`
  (`tauri-plugin-global-shortcut`) opens the form from the tray.
- Day detail list with per-row delete.
- Month summary: total, average per spending day, delta vs the previous month.
- User-defined categories: add / rename / change icon / delete, with a guard that
  refuses to delete a category that still has expenses; duplicates detected by
  SQLite extended code 2067.
- Reminder: configurable time, on/off, fires at most once a day and only when the
  day has no expense; opens the input form via notification, tray, or Ctrl+N.
- Tray-resident lifecycle: X or Esc-on-empty-form hides, single instance, autostart
  with Windows, global Ctrl+Alt+N. 14 commands + 1 event.
- SQLite next to the executable, path shown in Settings with an "open folder" button.
- Per-user NSIS installer (no admin), ≈2.9 MB, identity unchanged from v0.1.0.
- CI on every branch: `pnpm build`, `pnpm test`, `cargo fmt --check`,
  `cargo clippy -D warnings`, `cargo test`.

**Verified on 2026-11-24 on `build/tauri-platform`** (commits `3eebf9e`, `b6bb3ef`,
`cda5006`, `b188feb`, `da9c484`):

- Unopenable database (debug exe run where `data.db` is a directory): before
  `da9c484` exit 101 and no dialog; after it a "Quản lý chi tiêu" message box with
  the Vietnamese message, exit 1 when closed.

- `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` 14/14;
  `pnpm build` clean; `pnpm test` 12/12.
- `tauri dev` driven over CDP (WebView2 remote debugging): list/add/delete
  expenses; duplicate category → *"Loại chi tiêu \"Ăn uống\" đã tồn tại."* as a plain
  string (no `Error:`); `2026-02-31` refused; settings read; data path + reveal in
  Explorer; second launch exits 0 and raises the first window; Esc on an empty form
  hides the window (checked by window title) with the page still alive.
- Keyboard flow: `50k` + Enter, `2tr`, `Alt+3`, Alt-held badges, Tab into the
  category group, arrows, Enter on a chip saves; a real OS-level `Ctrl+Alt+N` from
  the hidden state shows the window with the amount focused and `call-attention`,
  no badge flash; the remembered category survives a page reload.
- `build-release.py`: `Quản lý chi tiêu_0.1.0_x64-setup.exe` built (≈2.9 MB) after
  pinning the Tauri npm packages, and rebuilt on the final commit `e459654`;
  `build-run-dev.py --cdp` brings the app up; `bump-version.py` dry-run on a scratch
  copy updates all four files.
- Release binary (`target/release/quan-ly-chi-tieu.exe`, embedded frontend from
  `tauri.localhost`, CDP via the WebView2 env): amount focused on open, `15k` +
  Enter saved, `data.db` created next to the exe, Esc hides, a real OS-level
  `Ctrl+Alt+N` brings it back focused with `call-attention`; `Alt+3` + `20k` saved,
  the process killed and relaunched, and "Nhà ở" was still selected with both
  expenses listed — the remembered category survives a real restart.

**NOT RUN:** installing the new setup over an existing v0.1.0 install (would touch
the owner's real data) — the in-place upgrade is inferred from the unchanged
identity. The CI and release workflows have not run on GitHub for this branch.

**Memory bank:** rewritten for Tauri on 2026-11-24 from the current code, the
v0.1.0 bank (`eee2131`) and the verified corrections of the Electron-era review.

## What's left

- Merge `build/tauri-platform` into `developing` (`--no-ff`) after review; any push
  needs the owner's authorization.
- `src/lib/format.ts` is untested; a test there would have caught the `compactVnd`
  defect below. No component tests. See [rule/testing-conventions.md](rule/testing-conventions.md).
- No automated test of the IPC wiring: a command-name or argument-key typo in
  `src/lib/api.ts` fails only at runtime.
- No frontend linter (Rust has rustfmt + clippy).
- No schema migration path (`CREATE TABLE IF NOT EXISTS` only, no version row).
  See [data/sqlite-schema.md](data/sqlite-schema.md).
- No editing of an existing expense — only add and delete.
- No reporting beyond the month view (no category breakdown, no export).
- No signing of the installer, so Windows SmartScreen warns on first run.

## Known issues

Confirmed (🟢) unless marked:

- 🟢 `compactVnd` drops digits for amounts that round to a multiple of ten million:
  10M → "1tr", 20M → "2tr", 100M → "1tr" in the calendar cells. See
  [data/date-and-money-formats.md](data/date-and-money-formats.md).
- 🟢 `bump-version.py` refuses a duplicate changelog section only after it has
  already rewritten `Cargo.toml`, `Cargo.lock` and the README badge.
- 🟢 `main` (`6f80aba`) is behind `developing` and lacks the release commit; the
  `v0.1.0` tag sits on `developing`. See [rule/git-commit-policy.md](rule/git-commit-policy.md).
- 🟢 `tauri.conf.json` hard-codes `devUrl` port 1430 while `build-run-dev.py` reads
  the port from `vite.config.ts`; changing only the Vite port drifts.
- 🟢 `reminder_enabled` is read two ways: the scheduler fires only on `"1"`, the
  Settings switch shows "on" for anything but `"0"`. See [data/settings-store.md](data/settings-store.md).
- 🟢 The autostart notice reflects the requested value, not the re-read state.
- 🟢 A live `open-input` delivery does not clear the pending flag, so a page reload
  re-opens the form. Harmless. See [interface/renderer-events.md](interface/renderer-events.md).
- 🟢 At the default 1180×800 window the day-detail list gets about 60px: the eight
  category chips wrap to three rows. Measured on the Electron build (same
  frontend), not fixed.
- 🟢 The form's hint advertises `Ctrl+Alt+N` even when registering it failed.
- 🟢 After a build, `src-tauri/Cargo.toml` / `Cargo.lock` can show LF/CRLF-only
  changes (no `.gitattributes`).

Standing risks:

- A Tauri npm/crate minor mismatch passes CI and `tauri dev` and fails only at
  `tauri build`; see [rule/dependency-pinning.md](rule/dependency-pinning.md).
- 🟡 `docs/scripts/build-run-dev.py` writes raw SQL against the schema; renaming a
  settings key breaks `--remind-now` silently. See [behavior/build-scripts.md](behavior/build-scripts.md).
- CI never builds the installer, so a broken NSIS bundle is only caught locally or
  by the release workflow.
