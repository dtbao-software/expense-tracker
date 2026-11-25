---
title: Release Process
category: rule
order: 9
purpose: Where the version lives, how to cut a release, and what the tag push builds and publishes for the three products.
status: active
updated: 2026-11-24
source: Cargo.toml, src-tauri/Cargo.toml, crates/expense-core/Cargo.toml, crates/expense-server/Cargo.toml, src-tauri/tauri.conf.json, docs/scripts/bump-version.py, docs/scripts/release-notes.py, .github/workflows/release.yml, CHANGELOG.md
confidence: confirmed
verified_at: 2026-11-24
keywords: bump-version.py, release-notes.py, release.yml, CHANGELOG.md, workspace.package, Cargo.lock, MEMBERS, git tag, gh release create, pnpm tauri build, expense-server archive, --allow-same, v0.2.0
---

# Release Process

> `[workspace.package] version` in the root `Cargo.toml` owns the version of all three products; pushing a tag `v*` is the only thing that publishes, and it builds the Windows app, the Linux app and the Linux and Windows server archives in one run.

## The single source of truth

| Place | Holds the version? |
|---|---|
| root `Cargo.toml` `[workspace.package]` | **yes — the only one** (0.2.0) |
| member manifests (`src-tauri`, `expense-core`, `expense-server`) | `version.workspace = true` |
| root `Cargo.lock` | each member's own copy; the bump script patches them |
| `tauri.conf.json`, `package.json` | no key (Tauri falls back to the Cargo version; npm package is private) |
| README badge, `CHANGELOG.md` | display only, written by the bump script |
| the git tag | checked against `Cargo.toml` by the workflow, never a source |

The server reports it at `GET /api/health` and in its start line
(`CARGO_PKG_VERSION`); Tauri uses it for installer names and the exe resource.

## Cutting a release

```bash
python docs/scripts/bump-version.py 0.3.0     # --allow-same to release the current version
git commit -am "chore(release): v0.3.0"
git tag v0.3.0 && git push origin v0.3.0
```

`bump-version.py` finds the `[workspace.package]` table by its **header line** (a
comment merely naming it cannot match), rewrites the first `version = "…"` inside
it, patches the `[[package]]` entries of `quan-ly-chi-tieu`, `expense-core` and
`expense-server` in `Cargo.lock` in place (no cargo call, works offline; warns if
none is found), rewrites the README badge, and turns `## [Unreleased]` into
`## [X.Y.Z] - <today>` under a fresh `Unreleased`. It never commits or tags.

It refuses before writing on a non-semver argument, a lower version, or the same
version without `--allow-same`. 🟢 It refuses a duplicate or missing changelog
section only at the last step, after `Cargo.toml`, `Cargo.lock` and the badge were
already rewritten — check `git diff` after such a refusal.

## What the tag triggers (`.github/workflows/release.yml`)

| Job | Runner | Does |
|---|---|---|
| `verify` | ubuntu-22.04 | tag minus `v` must equal the `[workspace.package]` version (sed); `release-notes.py <v>` extracts the changelog section (fails when missing/empty) as an artifact |
| `desktop-windows` | windows-latest | `pnpm build`, `pnpm test`, `cargo test --workspace`, `pnpm tauri build` → `target/release/bundle/nsis/*-setup.exe` |
| `desktop-linux` | ubuntu-22.04 | WebKitGTK & co. via apt, same tests, `pnpm tauri build` → `.deb` + `.AppImage` |
| `server` (matrix linux-x86_64, windows-x86_64) | needs both desktop jobs | `pnpm build` (embedded), `cargo build --release -p expense-server`, download both installer artifacts into `downloads/`, add `deploy/*` and `README-server.md`, archive `.tar.gz` (Linux, `chmod +x`) or `.zip` |
| `publish` | ubuntu-22.04 | download everything; `gh release create <tag>` with every `.exe`, `.deb`, `.AppImage` and server archive (NUL-separated list, since the Windows name has spaces) and the extracted notes |

`permissions: contents: write`. `gh` ships on the runner; no third-party release
action. The frontend is built before `cargo test` in every job because the server
tests serve the embedded web app.

🔴 **Not yet run.** The 0.2.0 workflow has never executed: it needs the `v0.2.0` tag
(the version and the `## [0.2.0] - 2026-11-24` changelog section are already in place,
`c3a2f14`). The Linux bundles have only been built by CI on the branch.

## What is still missing

⚠️ No code signing: the Windows installer is unsigned (SmartScreen warns) and the
Linux packages unsigned. No checksums are published.

## Changelog

`CHANGELOG.md` follows Keep a Changelog; write under `## [Unreleased]` as work
lands. An empty or missing section for the released version fails `verify`.

## See also

- [ci-pipeline](ci-pipeline.md)
- [server-deployment](../architecture/server-deployment.md)
- [dev-and-release-commands](dev-and-release-commands.md)
