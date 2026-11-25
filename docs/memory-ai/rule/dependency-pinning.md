---
title: Tauri Dependency Pinning
category: rule
order: 12
purpose: Why the Tauri npm packages and the global-shortcut crate are held to specific minors, and how to upgrade them safely.
status: active
updated: 2026-11-24
source: package.json, src-tauri/Cargo.toml, Cargo.lock
confidence: confirmed
verified_at: 2026-11-24
keywords: version mismatch, @tauri-apps/api, @tauri-apps/cli, @tauri-apps/plugin-opener, tauri-plugin-global-shortcut, tauri 2.11, Cargo.lock, tauri build
---

# Tauri Dependency Pinning

> `tauri build` refuses to bundle when a Tauri npm package and its Rust crate sit on different minor versions, so the JS side is pinned to whatever minors `Cargo.lock` resolved, and Rust additions must not drag `tauri` forward.

## The constraint

Before bundling, `tauri build` compares each Tauri npm package with its Rust crate
and fails when the major/minor differ ("Found version mismatched Tauri
packages…"). `tauri dev` does not check, so a mismatch shows up only at release
time. Observed on 2026-11-24: with `@tauri-apps/api` ^2 resolving to 2.12.5 and
`@tauri-apps/plugin-opener` to 2.7.3 against `tauri` 2.11.5 and
`tauri-plugin-opener` 2.5.4 in `Cargo.lock`, the bundle step failed.

## Current pins

| Package | Spec | Resolved | Matches crate |
|---|---|---|---|
| `@tauri-apps/api` | `~2.11.1` | 2.11.1 | `tauri` 2.11.5 |
| `@tauri-apps/cli` | `~2.11.4` | 2.11.5 | `tauri` 2.11.x |
| `@tauri-apps/plugin-opener` | `~2.5.4` | 2.5.5 | `tauri-plugin-opener` 2.5.4 |
| `tauri-plugin-global-shortcut` (crate) | `~2.3.1` | 2.3.2 | keeps `tauri` at 2.11.5 |

The JS pins are the versions the released v0.1.0 shipped with. The tilde keeps
patch updates and blocks the next minor.

**Why the global-shortcut crate is held too.** Adding it as `@2` resolved a release
that requires a newer `tauri`, which bumped `tauri` to 2.12.7 and moved `wry` and a
string of other crates — breaking the JS pins above and widening the change far
beyond one plugin. `2.3.x` resolves against the existing `tauri` 2.11.5 with only
the plugin's own dependencies added.

## How to upgrade

Move both sides together, in one change:

1. pick the target `tauri` minor and update the crates (`cargo update -p tauri`
   plus every `tauri-plugin-*` that needs it);
2. set the matching `@tauri-apps/*` npm minors in `package.json` and reinstall;
3. run `python docs/scripts/build-release.py` — the bundle step is the check that
   proves the pair agrees; a green `tauri dev` proves nothing here.

When adding any new Tauri plugin, check `Cargo.lock` afterwards: if the `tauri`
entry moved, pin the plugin to an older minor or do a full upgrade as above.

Since 0.2.0 the lock file is the workspace's root `Cargo.lock` (moved from
`src-tauri/`), shared with the server and core crates: a server dependency change
can also re-resolve crates Tauri uses, so the same check applies to edits in
`crates/*/Cargo.toml`. On Linux, the CI `linux` job's `tauri build` runs the same
npm/crate check on every push. `@tauri-apps/plugin-opener` is still pinned although
the frontend no longer imports it (see
[packaging-and-install](../architecture/packaging-and-install.md)).

## See also

- [release-process](release-process.md)
- [dev-and-release-commands](dev-and-release-commands.md)
- [tech-stack-and-layout](../architecture/tech-stack-and-layout.md)
