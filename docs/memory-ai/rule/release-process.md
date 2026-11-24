---
title: Release Process
category: rule
order: 9
purpose: Where the version lives, how to cut a release, and what the tag push triggers.
status: active
updated: 2026-11-24
source: package.json, docs/scripts/bump-version.py:55-90, docs/scripts/bump-version.py:105-116, docs/scripts/release-notes.py, .github/workflows/release.yml, electron-builder.yml, CHANGELOG.md
confidence: confirmed
verified_at: 2026-11-24
keywords: bump-version.py, release-notes.py, release.yml, CHANGELOG.md, git tag, gh release create, electron-builder
---

# Release Process

> `package.json` owns the version; everything else either derives it or is checked against it. Pushing a tag `v*` is the only thing that publishes.

## The single source of truth

| Place | Holds the version? |
|---|---|
| `package.json` | **yes — the only one** |
| `pnpm-lock.yaml` | **no** — pnpm does not record the root package's own version |
| `electron-builder.yml` | **no key at all** — electron-builder reads `package.json` |
| README badge, `CHANGELOG.md` | display only, written by the bump script |
| the git tag | checked against `package.json` by CI, never a source |

electron-builder uses that one value for the installer filename
(`artifactName: ${name}-${version}-setup.${ext}`), the product metadata, and the
`.exe` version resource.

This moved from `src-tauri/Cargo.toml` in the Electron conversion. The property
that made the old arrangement work — exactly one file to edit, and a lockfile the
script had to patch alongside it — is now simpler: there is no lockfile entry to
keep in step.

## Cutting a release

```bash
python docs/scripts/bump-version.py 0.2.0     # add --allow-same to release the current version
git commit -am "chore(release): v0.2.0"
git tag v0.2.0 && git push origin v0.2.0
```

`bump-version.py` rewrites the `"version"` key in `package.json` **with a regex,
not `json.dump`** — reformatting the whole manifest for a three-character change
would bury the diff. It also rewrites the README badge and turns `## [Unreleased]`
into `## [X.Y.Z] - <today>` with a fresh empty `Unreleased` above it.

It refuses in two places, and they behave differently:

- **Before writing anything:** a version lower than the current one, or the current
  version itself without `--allow-same`. Nothing is touched.
- **Halfway through:** the writes run in the order `package.json` → README badge →
  `CHANGELOG.md`, and the changelog step is where it refuses a version that
  already has a `## [X.Y.Z]` section, or a changelog with no `## [Unreleased]`
  heading. By then `package.json` and the README badge have **already been
  rewritten**. After such a refusal, check `git diff` and revert those two files
  (or fix the changelog and re-run with `--allow-same`).

It deliberately does **not** commit and does **not** tag: an edited file can be
reviewed with `git diff`, a pushed tag cannot be taken back.

## What the tag triggers

`.github/workflows/release.yml`, on `windows-latest`:

1. **Guard** — the tag with `v` stripped must equal
   `node -p "require('./package.json').version"`, otherwise the job fails before
   anything is built. This is what makes the single source of truth real rather
   than aspirational.
2. pnpm 10 + node 22.
3. `pnpm install --frozen-lockfile`, then `pnpm test` — nothing ships untested.
4. `pnpm dist` → `release/expense-tracker-<version>-setup.exe`. The script passes
   `--publish never`, so electron-builder never uploads anything itself; publishing
   is step 6's job and nothing else's.
5. `release-notes.py <version>` extracts that version's changelog section, failing
   if the section is missing or empty.
6. `gh release create` publishes the release with the installer attached and those
   notes. `gh` ships on the runner, so no third-party action is involved.

The job needs `permissions: contents: write`.

`ci.yml` is scoped to `branches: ['**']` so a tag push does not also run the check
workflow — the release job runs the same gates itself.

## What is still missing

⚠️ The installer is **unsigned**. Windows SmartScreen warns on first run. This was
true of the Tauri build too and the conversion did not change it. In the installed
electron-builder 26 the certificate options live under `win.signtoolOptions`
(`certificateFile`, `certificateSubjectName`), not directly under `win`.

**The Electron release workflow has never run.** The only published release,
`v0.1.0`, was built by the Tauri-era workflow (its guard step compared the tag
against `Cargo.toml`). A second run on the same tag, on 2026-08-16, rebuilt
successfully and then failed at the publish step. The current `release.yml` will
run for the first time on the next tag push.

## Changelog

`CHANGELOG.md` follows Keep a Changelog. Write entries under `## [Unreleased]` as
work lands; the bump script is what closes that section. An empty or missing
section for the version being released fails the release, by design.

## See also

- [ci-pipeline](ci-pipeline.md)
- [dev-and-release-commands](dev-and-release-commands.md)
- [git-commit-policy](git-commit-policy.md)
