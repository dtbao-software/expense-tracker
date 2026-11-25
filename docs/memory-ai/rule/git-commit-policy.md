---
title: Git and Commit Policy
category: rule
order: 6
purpose: Branch flow, commit message style, and what automation may and may not push.
status: active
updated: 2026-11-24
source: .claude/gitconfig.yml, .gitignore, conversation
confidence: inferred
verified_at: 2026-11-24
keywords: auto_push, protected_branches, push_set_upstream, Conventional Commits, developing, v0.1.0
---

# Git and Commit Policy

> Conventional Commits in English, one logical change per commit, and no automated push to `main` / `master` / `developing`.

## Branch flow — the policy

`developing` is where work lands. Feature work goes on a topic branch named with its
Conventional Commit type and merges into `developing` with `--no-ff`, so the merge
commit records the branch. Topic branches are kept after merging, not deleted.

- 🟡 inferred: `main` is meant to be the release branch. No history supports this
  yet (see below).
- 🟡 inferred: the prefixes `fix/`, `ci/` and `docs/` follow the same naming. Only
  `feat/`, `chore/` and `build/` branches have ever existed.

## Branch flow — what history shows

As of 2026-11-24:

- Three topic branches exist — `feat/expense-tracker-app`, `chore/app-icon-and-ci`,
  `chore/release-process` — each merged into `developing` with a merge commit and
  still present locally.
- **The only release tag, `v0.1.0`, sits on `developing`**, on the merge commit of
  `chore/release-process`. `main` is behind: it stops at the merge of
  `feat/expense-tracker-app` and does not contain the release commit
  `chore(release): v0.1.0`. `main` has not moved since it reached that first
  merge commit.
- **The Electron conversion went straight onto `developing`** as three commits
  (`build(electron)`, `ci(build)`, `docs(memory)`), with no topic branch and no
  merge commit — an exception to the topic-branch flow above. So did the
  fast-entry work on 2026-11-24 (`feat(entry)`, `docs(memory)`, `docs(readme)`).
- **The move back to Tauri uses a topic branch**, `build/tauri-platform`, cut from
  `developing` at `5333ae8` (owner decision, 2026-11-24): `build(tauri)`,
  `fix(deps)`, `ci(build)`, `feat(entry)`, then the docs commit; to be merged into
  `developing` with `--no-ff` after review. `build/` is a new prefix in this repo.

## Commit messages

`type(scope): summary`, imperative, lowercase after the colon, no trailing period,
**in English** even though the product UI is Vietnamese.

Types actually used so far: `feat`, `fix`, `chore`, `build`, `ci`, `style`,
`docs`. `refactor` and `test` are valid Conventional Commit types but have not been
used yet.

Scopes actually used so far: `ui`, `db`, `reminder`, `settings`, `icon`,
`installer`, `scripts`, `dev`, `app`, `release`, `memory`, `build`, `entry`,
`readme`, `deps`, `src-tauri` and `tauri` (the Rust crate), and `electron` (the
main process of the Electron period, since removed).
Two commits carry no scope (`chore: initialize repository` and the first `ci:`
commit).

Never mix a functional change with a formatting-only change in one commit — that is
what the `style(...)` type is for (the one example is `style(src-tauri): apply
rustfmt`).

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
- [release-process](release-process.md)
