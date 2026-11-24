---
title: Theme Tokens and Global CSS
category: rule
order: 2
purpose: The semantic colour tokens every component must use, and the global rules in index.css.
status: active
updated: 2026-11-24
source: src/index.css
confidence: confirmed
verified_at: 2026-11-24
keywords: --canvas, --surface, --border, --text, --primary, --accent, --danger, --heat, @theme inline, prefers-color-scheme, call-attention
---

# Theme Tokens and Global CSS

> One set of semantic tokens defined twice — light and dark — and mapped into Tailwind at runtime, so no component ever writes a hex value.

## The tokens

`:root` defines the raw values; a `@media (prefers-color-scheme: dark)` block
redefines the same names.

| Token | Role |
|---|---|
| `--canvas` / `--surface` / `--surface-2` | page and card backgrounds |
| `--border` | hairlines |
| `--text` / `--text-muted` | body and secondary text |
| `--primary` / `--primary-soft` / `--on-primary` | the blue action colour |
| `--accent` | green — "spending went down", positive states |
| `--danger` | red — destructive actions, "spending went up" |
| `--heat` | an `"R, G, B"` triple, **not** a hex — so it can go inside `rgba(var(--heat), α)` for the calendar shading |

A separate `@theme inline` block maps Tailwind utility colour names
(`--color-surface`, `--color-ink`, `--color-ink-muted`, `--color-primary`, …) onto
those custom properties, so classes like `bg-surface` and `text-ink-muted` resolve
at **runtime** rather than being baked at build time. That is what lets one
stylesheet serve both schemes with no class toggling.

Two tokens are renamed on the way into Tailwind: `--border` becomes
`--color-line` and `--text` becomes `--color-ink` (with `--text-muted` as
`--color-ink-muted`). So the utilities are `border-line`, `text-ink` and
`text-ink-muted` — there is no `border-border` or `text-text`. The other tokens keep
their names (`--color-canvas`, `--color-surface-2`, `--color-accent`, …). `--heat`
has no Tailwind mapping at all; it is only used through `rgba(var(--heat), α)`.

Font stack `--font-sans`: Segoe UI Variable Text → Segoe UI → system-ui →
sans-serif.

## Light/dark

`prefers-color-scheme` is the **only** mechanism. There is no `data-theme`
attribute, no toggle control, no `localStorage` read anywhere in `src/`. If a manual
override is ever wanted, it has to be added — it is not lying dormant.

## Global rules

| Rule | Why |
|---|---|
| `.money { font-variant-numeric: tabular-nums }` | amounts line up in columns |
| `body { overflow: hidden }` | the window is chrome-less content only; the page itself never scrolls, panels do |
| `:focus-visible` always visible, only restyled | keyboard navigation stays usable |
| thin themed scrollbars | match the surface colours |
| `prefers-reduced-motion` collapses all durations | animation is opt-out at the OS level |
| `.call-attention` keyframe | pulses a `box-shadow` ring in `--heat` when the amount field is summoned by Ctrl+N or the reminder |

## See also

- [ui-conventions](ui-conventions.md)
- [calendar-month-view](../behavior/calendar-month-view.md) — the `--heat` consumer
