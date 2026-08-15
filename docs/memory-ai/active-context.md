---
title: Active Context
updated: 2026-08-15
---

# Active Context

> Where the work is right now — current focus, recent changes, next steps. Overwritten at every checkpoint; not a history.

## Current focus

Cutting the first release, v0.1.0. The app itself is feature-complete for that
scope; no feature work is in flight.

## Recent changes

Branch `chore/app-icon-and-ci`, merged into `developing` and pushed: the ₫ app icon
generated from `app-icon.svg`, a rustfmt pass, and the check workflow. Its first
real CI run passed.

Branch `chore/release-process` (current):

- `docs(memory)` — the memory bank under `docs/memory-ai/`, wired into `CLAUDE.md`.
- `chore(release): v0.1.0` — one commit bundling the release machinery: version
  consolidated into `src-tauri/Cargo.toml` alone, `bump-version.py` and
  `release-notes.py`, `CHANGELOG.md`, the README rewritten in English with badges,
  and `release.yml` that builds and publishes the installer on a tag.

## Next steps

1. Merge into `developing`, tag `v0.1.0`, push the tag, confirm the release
   workflow publishes the installer.
2. Add the first frontend tests around `src/lib/format.ts` — pure functions.
3. Fix `valid_date` to reject impossible dates, with a test.
4. Decide on a schema-migration approach before any column is added.

## Active decisions

- The version lives only in `src-tauri/Cargo.toml`. This runs against Tauri's own
  recommendation to keep it in `tauri.conf.json`; verified working — the built exe
  reports the Cargo version.
- A release commit is the one documented exception to one-concern-per-commit.
- The check workflow excludes tags so a release tag builds once.
- CI still does not bundle the installer on a normal push; only a tag does.
- The Store tile icons (`Square*Logo.png`) are generated but unused by the NSIS
  target — kept, not deleted.
- `src-tauri/Cargo.toml` appearing modified with an empty diff is line-ending
  noise (no `.gitattributes` pins `eol`), not pending work.
