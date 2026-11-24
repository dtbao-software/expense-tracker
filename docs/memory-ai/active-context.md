---
title: Active Context
updated: 2026-11-24
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

UI redesign along `/apple-design` (plus `/ui-ux-pro-max`, per
[rule/ui-design-skills.md](rule/ui-design-skills.md)), with the screens rebuilt on a
shadcn/ui kit at the owner's request. Work is in the working tree on `developing`,
**not committed**. `build/tauri-platform` is already merged into `developing`
(`ecff40d`).

## Recent changes (uncommitted)

- **Kit:** `src/components/ui/` — Button, Input, Label, Card, Switch, Tabs
  (segmented control), Kbd, Alert, Badge; `src/lib/utils.ts` (`cn`);
  `components.json`; `@/` alias in `tsconfig.json` + `vite.config.ts`; new deps
  `radix-ui`, `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react`.
  See [rule/ui-kit.md](rule/ui-kit.md) (includes the shadcn CLI's wrong `cn` import).
- **Tokens:** Apple grouped palette, new `--surface-raised` / `--fill` /
  `--fill-strong` / elevations, `--font-display`, size-specific tracking, spring
  easing, `press` / `enter-month` / `enter-row` / `scroll-fade`, reduced-motion as
  "no travel", `prefers-contrast`. See [rule/theme-tokens.md](rule/theme-tokens.md).
- **Screens:** one header row (month + `‹ Hôm nay ›`, segmented view switch; the
  in-app title removed); summary moved into the calendar card; amount field as the
  hero; selected category chip filled with `--primary` (hue colours failed
  contrast); date field reads "Hôm nay" / "Hôm qua" (`dayLabel`, tested);
  just-saved row animates in; copyright footer moved to Settings; the day list keeps
  11rem and the right column scrolls on short windows.
- Behaviour, layout and verification details: [behavior/frontend-app-shell.md](behavior/frontend-app-shell.md),
  [behavior/expense-entry-form.md](behavior/expense-entry-form.md),
  [behavior/calendar-month-view.md](behavior/calendar-month-view.md),
  [progress.md](progress.md).

## Next steps

1. Walk the redesign in `tauri dev` (WebView2): `Ctrl+Alt+N` → `50k` → Enter → Esc,
   the native date/time overlays, Alt badges, dark mode, the 960×640 minimum.
2. Commit in logical groups (kit + deps, tokens, screens, docs); push only with the
   owner's authorization.
3. Before the next release: install the new setup over a real v0.1.0 install on a
   test profile and confirm `data.db` is kept; then prove `release.yml` on the tag.
4. Fix `compactVnd` and pin it in `src/lib/format.test.js`.
5. Make `bump-version.py` validate the changelog before writing anything; bring
   `main` up to date with `developing`.
6. Decide on a frontend linter and on a schema-migration approach before adding a
   column.

## Active decisions

- **Tauri v2 is the platform**; Electron is history. See
  [rule/platform-conversion.md](rule/platform-conversion.md).
- **The Windows identity stays the released v0.1.0's** (`Quản lý chi tiêu`,
  `quan-ly-chi-tieu.exe`, `com.dtbao.quanlychitieu`) so an upgrade keeps `data.db`.
- **Input time is the product metric** — [rule/fast-entry-goal.md](rule/fast-entry-goal.md).
  The redesign kept the standard path at one chord plus five keys.
- **UI design goes through two skills** — [rule/ui-design-skills.md](rule/ui-design-skills.md).
- **Screens build on the shadcn/ui kit, rewritten onto the app's tokens** —
  [rule/ui-kit.md](rule/ui-kit.md).
- **Token values carry a contrast contract** (≥ 4.5:1 text, ≥ 3:1 rings, both
  schemes) — [rule/theme-tokens.md](rule/theme-tokens.md).
- **The frontend never closes the window**; it asks Rust to hide it (`hide_window`).
- **The version lives only in `src-tauri/Cargo.toml`.**
- **Tauri npm packages move with the crates, never alone** —
  [rule/dependency-pinning.md](rule/dependency-pinning.md).
- **SQL functions take `&Connection`; commands only lock and forward**, which is
  what keeps `cargo test` free of Tauri state.
