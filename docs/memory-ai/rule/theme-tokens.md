---
title: Theme Tokens and Global CSS
category: rule
order: 2
purpose: The semantic colour, elevation and motion tokens every component must use, and the global rules in index.css.
status: active
updated: 2026-11-24
source: src/index.css
confidence: confirmed
verified_at: 2026-11-24
keywords: --canvas, --surface, --surface-raised, --fill, --border, --text, --primary, --accent, --danger, --heat, --elevation-card, --ease-spring, --press-scale, --travel, @theme inline, prefers-color-scheme, prefers-reduced-motion, prefers-contrast, press, enter-month, enter-row, scroll-fade, call-attention
---

# Theme Tokens and Global CSS

> One set of semantic tokens defined twice (light and dark) and mapped into Tailwind at runtime, so no component ever writes a hex value. The palette follows Apple's grouped-content look.

## The tokens

`:root` defines the raw values (with `color-scheme: light dark`, so native pickers
and scrollbars follow the scheme); a `@media (prefers-color-scheme: dark)` block
redefines the same names.

| Token | Light / dark | Role |
|---|---|---|
| `--canvas` | `#f5f5f7` / `#000000` | page background |
| `--surface` | `#ffffff` / `#1c1c1e` | cards |
| `--surface-2` | `#ebebf0` / `#2c2c2e` | filled inputs, the data-path box |
| `--surface-raised` | `#ffffff` / `#636366` | the segmented-control thumb |
| `--fill` / `--fill-strong` | `rgba(118,118,128,.12/.2)` / `(.24/.32)` | translucent neutral fills for controls (secondary buttons, chips, segmented track, hovers); they adapt to whatever they sit on |
| `--border` | `rgba(60,60,67,.14)` / `rgba(255,255,255,.1)` | hairlines (kbd keycaps) |
| `--text` / `--text-muted` | `#1d1d1f` `#6a6a6f` / `#f5f5f7` `#98989d` | body and secondary text |
| `--primary` / `--on-primary` | `#0066cc` / `#0071e3`, white on both | action and selection |
| `--primary-soft` | `#e5f0fb` / `#0f2742` | the just-saved row flash |
| `--accent` | `#1d7533` / `#30d158` | green: "spending went down", success |
| `--danger` | `#d70015` / `#ff453a` | red: destructive actions, "spending went up" |
| `--heat` | `0, 102, 204` / `10, 132, 255` | an `"R, G, B"` triple, **not** a hex, so it fits `rgba(var(--heat), α)` for calendar shading and the call-attention ring |
| `--elevation-card` / `--elevation-raised` | soft shadows / a 1px white hairline and a deep shadow | card lift and thumb lift; in the dark, depth reads from lightness |

**Contrast is part of the token contract.** Every text pairing is ≥ 4.5:1 in both
schemes, white on `--primary` included (5.57 light, 4.70 dark), and `--primary` is
≥ 3:1 against `--surface` so focus and selection rings stay visible. That is why the
dark primary is `#0071e3`, not Apple's `#0a84ff` (white on it is only 3.65:1), and
why light `--accent` / `--text-muted` are a shade darker than Apple's. Ratios were
computed on 2026-11-24; re-check them when changing a value.

`@theme inline` maps Tailwind names onto the custom properties, so utilities resolve
at **runtime**: `--color-canvas`, `-surface`, `-surface-2`, `-surface-raised`,
`-fill`, `-fill-strong`, `-primary`, `-primary-soft`, `-on-primary`, `-accent`,
`-danger`, plus two renames: `--border` → `--color-line` and `--text` →
`--color-ink` (`--text-muted` → `--color-ink-muted`). So the utilities are
`border-line`, `text-ink`, `text-ink-muted`; there is no `border-border` or
`text-text`. Elevations map to `shadow-card` and `shadow-raised`. `--heat` has no
Tailwind mapping; it is used only through `rgba(var(--heat), α)`.

## Type

`--font-sans`: Segoe UI Variable **Text** → Segoe UI → system-ui. `--font-display`
(`font-display` utility): Segoe UI Variable **Display**, for the big numbers and
titles (≥ 20px). Windows 11's own face, cut per optical size.

Tracking is size-specific, baked into the scale with Tailwind's
`--text-*--letter-spacing`: `text-xs` +0.01em, `text-lg` −0.01em, `text-xl`
−0.012em, `text-2xl` −0.016em, `text-3xl` −0.02em (line-height 1.1). Components do
not add `tracking-*` on top, except the amount field (−0.02em at 32px).

## Motion

| Token / rule | What it does |
|---|---|
| `--ease-spring` (`ease-spring`) | a critically damped spring (Apple damping 1.0) sampled into `linear()`. Its shape depends only on ωt, so it pairs with **440ms** for Apple response 0.3s (`duration-440`) |
| `@utility press` | press feedback on pointer-down: `scale: var(--press-scale)` in 100ms ease-out, springs back on release. Owns the element's whole `transition`, so a `press` element carries no other transition utility |
| `.enter-month` | the new month grid fades in from `--from-x` (±16px, set by `Calendar`) |
| `.enter-row` | a just-saved row drops 6px in from above and flashes `--primary-soft` once (1.4s) |
| `.scroll-fade` | scroll-edge mask: a 20px fade only at an edge with more content past it, driven by `animation-timeline: scroll(self)` over two `@property` lengths; no fade when the list does not overflow |
| `.call-attention` | pulses a `--heat` box-shadow ring twice when the amount field is summoned by Ctrl+N, the reminder or Ctrl+Alt+N |

Keyframes multiply their travel by `--travel`, so a single knob turns slides into
cross-fades.

## Global rules

| Rule | Why |
|---|---|
| `.money { font-variant-numeric: tabular-nums }` | amounts line up in columns |
| `body { overflow: hidden }` | the window is chrome-less content only; panels scroll, the page never does |
| `:focus-visible` 2px `--primary` outline, offset 2px | keyboard focus always visible. It is unlayered, so it beats Tailwind's layered `outline-none`; it no longer forces a radius, so the ring follows each control's own corners |
| thin scrollbars in `--fill-strong` | match the surfaces |
| `prefers-reduced-motion: reduce` | `--press-scale: 1`, `--travel: 0`, and every transition keeps only colour, background, border, opacity and box-shadow (`!important`). Feedback stays; travel goes: slides become cross-fades, thumbs jump |
| `prefers-contrast: more` | stronger `--border` and fills, cards get a visible 1px outline (per scheme) |

Light/dark: `prefers-color-scheme` is the **only** mechanism. No `data-theme`
attribute, no toggle, no `localStorage` read anywhere in `src/`. Tailwind's `dark:`
variant also follows the media query, but components should not need it: a token
carries both values.

## See also

- [ui-conventions](ui-conventions.md)
- [ui-kit](ui-kit.md): the shadcn/ui components that consume these tokens
- [calendar-month-view](../behavior/calendar-month-view.md), the `--heat` consumer
