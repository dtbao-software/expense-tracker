---
title: Platform Round Trip - Tauri, Electron, Tauri
category: rule
order: 10
purpose: Why the app went Tauri to Electron and back, what the Electron period added that was carried back, and what it taught.
status: active
updated: 2026-11-24
source: conversation, src-tauri/src/lib.rs, crates/expense-core/src/model.rs, crates/expense-core/src/store.rs, src-tauri/src/reminder.rs:208-216, src/lib/api.ts, src/lib/quick-entry.ts, CHANGELOG.md
confidence: inferred
verified_at: 2026-11-24
keywords: Tauri, Electron, conversion, round trip, build/tauri-platform, window.close, installer size, node:sqlite, eee2131, 3eebf9e
---

# Platform Round Trip — Tauri, Electron, Tauri

> The app shipped on Tauri (v0.1.0), was rewritten on Electron (never released), and came back to Tauri on 2026-11-24 carrying the Electron period's improvements. The UI and the `data.db` format were identical in all three.

## Timeline

| When | State | Commits |
|---|---|---|
| 2026-08-15 | **Tauri v2** — v0.1.0 built and published (2.8 MB installer) | tag `v0.1.0` → `eee2131` |
| 2026-08-16 | **Electron 43** — backend rewritten in `electron/` with `node:sqlite`; installer ≈96 MB; never released (its release run failed at the publish step) | `d05b8ad`, `7fde288`, `5f71680` |
| 2026-11-24 | fast keyboard entry and a re-verified memory bank, on Electron | `b525144`, `6a75180`, `5333ae8` |
| 2026-11-24 | **Back to Tauri v2** on branch `build/tauri-platform` | `3eebf9e`, `b6bb3ef`, `cda5006`, `b188feb` |

## Why back

The owner decided to return to Tauri. The size difference is the visible reason:
the Tauri NSIS setup is ≈2.9 MB (built 2026-11-24), the Electron one was ≈96 MB with
a ≈356 MB unpacked app (🟡 measured at the 2026-08-16 build, not re-measured). The
Electron build also never reached users, so returning had no migration cost: the
released identity (`Quản lý chi tiêu`, `quan-ly-chi-tieu.exe`,
`com.dtbao.quanlychitieu`) was kept so an upgrade lands in the v0.1.0 install
folder and keeps `data.db` (owner decision; see
[packaging-and-install](../architecture/packaging-and-install.md)).

## How it was done

`src-tauri/` was restored from `eee2131` rather than rewritten, and the Electron
period's work was ported forward onto it. `src/lib/api.ts` went back to
`invoke` / `listen` / `revealItemInDir` while keeping the exact exported function
names the components call, so no component changed for the move itself.
`electron/`, `electron-builder.yml`, `build/icon.ico` and the Electron dependencies
were removed; the icon files under `src-tauri/icons/` are byte-identical to the ones
the Electron build used.

## Carried back from the Electron period

| Improvement | Tauri form | Where |
|---|---|---|
| Impossible dates (`2026-02-31`) refused | `chrono::NaiveDate::from_ymd_opt` in `valid_date` + test (now `expense-core` `model.rs`) | [date-and-money-formats](../data/date-and-money-formats.md) |
| Duplicate category by SQLite extended code, not message text | `SqliteFailure` with `extended_code == SQLITE_CONSTRAINT_UNIQUE` + test | [expense-and-category-rules](../behavior/expense-and-category-rules.md) |
| Fast keyboard entry (k/tr, Alt+digit, remembered category, saved line) | frontend unchanged | [expense-entry-form](../behavior/expense-entry-form.md) |
| Esc hides the window | `hide_window` command | [ipc-contract](../interface/ipc-contract.md) |
| System-wide `Ctrl+Alt+N` | `tauri-plugin-global-shortcut` in `lib.rs` | [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md) |
| `src/lib` unit tests on plain Node | `pnpm test`, now in CI and the release workflow too | [testing-conventions](testing-conventions.md) |
| A claim-by-claim re-verified memory bank | rewritten for Tauri | this bank |

The v0.1.0 Tauri pieces that the Electron period had to work around come back for
free: `FireLock` and `AtomicBool` replace "correct only because the main process
is single-threaded"; the tray reuses the window icon instead of a separate PNG;
the whole backend is compile-checked again; `rustfmt` and `clippy` gate CI again;
there is no `base: "./"` / `file://` trap.

## What the round trip taught

- **The renderer must not close its own window.** Under Electron, a
  renderer-initiated `window.close()` destroyed the page instead of reaching the
  hide-on-close handler (verified 2026-11-24: the CDP target vanished, and the
  window shown again had no live page). The fix was an explicit hide command, kept
  as `hide_window` under Tauri — the frontend never closes the window itself.
- **`tauri build` checks npm/crate minors, `tauri dev` does not.** The first Tauri
  bundle after the move failed on that check; see
  [dependency-pinning](dependency-pinning.md).
- **The startup error dialog came back separately.** Electron showed a dialog when
  the database could not be opened; the restored Tauri `run()` panicked instead,
  invisibly in a windowless release build. Found during the move and fixed in
  `da9c484` with a `MessageBoxW`. That `fatal()` path (and `windows-sys`) was
  removed again in 0.2.0, when the desktop app stopped owning a database (see
  [app-startup](../behavior/app-startup.md)).

## After the round trip — 0.2.0

The Tauri app then became a client of a new server (`crates/expense-server`, same
repo, one Cargo workspace) and gained a Linux build; the validation rules carried
back from Electron (`valid_date` via chrono, duplicates by extended code 2067) now
live in `crates/expense-core`. See
[tech-stack-and-layout](../architecture/tech-stack-and-layout.md).

## Not done

🟡 Installing the new setup over a real v0.1.0 install has not been run (it would
touch the owner's data); the in-place upgrade is inferred from the unchanged
identity.

## See also

- [tech-stack-and-layout](../architecture/tech-stack-and-layout.md)
- [packaging-and-install](../architecture/packaging-and-install.md)
- [git-commit-policy](git-commit-policy.md)
