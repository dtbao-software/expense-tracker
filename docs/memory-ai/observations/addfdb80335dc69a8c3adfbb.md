---
title: "cat -n over several files mis-numbers lines"
category: "observations"
type: "gotcha"
purpose: "cat -n over several files mis-numbers lines"
status: "active"
updated: "2026-11-24"
source: "conversation"
confidence: "confirmed"
session_id: "memory-bootstrap-sync-2026-11-24"
keywords: "line numbers, cat -n, citation, review"
verified_at: "2026-11-24"
---

## Finding

Reviewers that printed several files with one cat -n got line numbers continuing across files and cited ranges past the end of a file (build-run-dev.py:268 in a 174-line file). Derive every :line citation with grep -n on the single file, then range-check all citations against file lengths.
