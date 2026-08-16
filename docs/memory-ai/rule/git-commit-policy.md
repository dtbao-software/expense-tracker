---
title: Git and Commit Policy
category: rule
order: 6
purpose: Branch flow, commit message style, and what automation may and may not push.
status: active
updated: 2026-08-15
source: .claude/gitconfig.yml, git log
confidence: confirmed
keywords: auto_push, protected_branches, push_set_upstream, Conventional Commits, developing
---

# Git and Commit Policy

> Conventional Commits in English, one logical change per commit, and no automated push to `main` / `master` / `developing`.

## Branch flow

`main` is the release branch; `developing` is where work lands. Feature work goes on
a topic branch named with its Conventional Commit type — `feat/`, `fix/`, `chore/`,
`ci/`, `docs/` — and merges into `developing` with `--no-ff`, so the merge commit
records the branch. Topic branches are kept after merging, not deleted.

## Commit messages

`type(scope): summary`, imperative, lowercase after the colon, no trailing period,
**in English** even though the product UI is Vietnamese. Types in use: `feat`,
`fix`, `chore`, `build`, `ci`, `style`, `refactor`, `docs`, `test`. Scopes seen:
`ui`, `settings`, `reminder`, `icon`, `installer`, `scripts`, `dev`, `electron`
(formerly `src-tauri`).

Never mix a functional change with a formatting-only change in one commit — that is
what the `style(...)` type is for.

**One documented exception:** a release commit, `chore(release): vX.Y.Z`, bundles
everything the release needs — the version, the changelog section, the README badge
— even though those touch several concerns. It is the marker for a tag, so it must
be a single commit.

## Automation policy

`.claude/gitconfig.yml` drives the commit tooling (the file is git-ignored, so it is
per-clone):

| Key | Value | Meaning |
|---|---|---|
| `auto_push` | `false` | tooling commits but never pushes on its own |
| `push_remote` | `origin` | |
| `push_set_upstream` | `true` | adds `-u origin <branch>` for a branch with no upstream |
| `protected_branches` | `main, master, developing` | never auto-pushed, whatever `auto_push` says |

So a push to `developing` is always a deliberate human act, even when `auto_push`
is later flipped on. A topic branch may be pushed freely — that is how CI first
gets to run on it.

## See also

- [ci-pipeline](ci-pipeline.md)
- [dev-and-release-commands](dev-and-release-commands.md)
