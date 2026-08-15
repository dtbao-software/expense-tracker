---
title: Active Context
updated: 2026-08-15
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

Standing up this memory bank. The app itself is feature-complete for its 0.1.0
scope; no feature work is in flight.

## Recent changes

Branch `chore/app-icon-and-ci`, merged into `developing` with `--no-ff` and pushed:

- `feat(icon)` — replaced the stock Tauri logo with a ₫ mark generated from a new
  repo-tracked `app-icon.svg`.
- `style(src-tauri)` — made `db.rs` and `reminder.rs` rustfmt-clean, so the new
  format gate would be green on its first run.
- `ci` — added `.github/workflows/ci.yml`: one `windows-latest` job running
  tsc + vite build, `cargo fmt --check`, clippy `-D warnings`, `cargo test`.

The first real CI run on GitHub passed (11m56s cold; later runs hit the cargo
cache).

## Next steps

1. Add the first frontend tests around `src/lib/format.ts` — pure functions, no
   framework needed beyond adding a runner.
2. Fix `valid_date` to reject impossible dates, with a test.
3. Decide on a schema-migration approach before any column is added.

## Active decisions

- CI deliberately excludes `tauri build` / NSIS bundling to stay fast; the
  installer is produced on demand by `docs/scripts/build-release.py`.
- The Store tile icons (`Square*Logo.png`) are generated but unused by the NSIS
  target — kept, not deleted.
- `src-tauri/Cargo.toml` appearing modified with an empty diff is line-ending
  noise (no `.gitattributes` pins `eol`), not pending work.
