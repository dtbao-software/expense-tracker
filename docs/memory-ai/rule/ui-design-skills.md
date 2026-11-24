---
title: UI Design Skills
category: rule
order: 11
purpose: Which design skills to load before any UI design work, and how their advice yields to the project's own UI rules.
status: active
updated: 2026-11-24
source: conversation
confidence: confirmed
verified_at: 2026-11-24
keywords: apple-design, ui-ux-pro-max, UI design, redesign, animation, motion, layout, typography, accessibility
---

# UI Design Skills

> Any UI design work loads `/ui-ux-pro-max:ui-ux-pro-max` and `/apple-design` first; their advice is applied through this app's tokens and conventions, never around them.

Decided by the project owner on 2026-11-24 — see the
[decision record](../observations/628970d591ab9605af0040cd.md).

## When the rule applies

UI design work means designing, redesigning, restyling or reviewing anything the
user sees: a new screen or component, a layout change, colours, typography,
spacing, motion, transitions, interaction feel, or a visual review of
`src/components/`, `src/App.tsx` or `src/index.css`.

It does not apply to logic-only changes: `src/lib/` helpers, `src-tauri/`, IPC,
the database, build scripts.

## Which skill covers what

| Skill | Load it for |
|-------|-------------|
| `/ui-ux-pro-max:ui-ux-pro-max` | Structure and visual system: layout, palette, typography, spacing, accessibility, chart choice, React + Tailwind implementation, UI review. |
| `/apple-design` | Feel: motion and springs, interruptible transitions, gestures, depth and materials, optical typography, reduced-motion. |

A new screen or a redesign loads both: `ui-ux-pro-max` first to settle structure
and visuals, then `apple-design` for motion and interaction. A change that touches
only one side (say, a transition and nothing else) may load just the matching skill.

## Project rules still win

The skills give general guidance; this app already has fixed conventions. Where a
skill's advice conflicts with one of them, the project rule wins unless the change
deliberately updates that rule's doc in the same commit:

- colours come from the semantic tokens only — no hex in a component
  ([theme-tokens](theme-tokens.md));
- category colour comes from `categoryHue`, money from `formatVnd` / `compactVnd`,
  and date/time fields use the native picker overlay
  ([ui-conventions](ui-conventions.md));
- every user-facing string, including errors, is Vietnamese
  ([vietnamese-error-strings](vietnamese-error-strings.md));
- light and dark themes both work through `prefers-color-scheme`.

## See also

- [theme-tokens](theme-tokens.md)
- [ui-conventions](ui-conventions.md)
- [frontend-app-shell](../behavior/frontend-app-shell.md)
