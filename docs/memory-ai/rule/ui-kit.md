---
title: shadcn/ui Kit
category: rule
order: 13
purpose: Where the shared UI components live, what they are built on, and how to add or change one without breaking the app's tokens.
status: active
updated: 2026-11-24
source: src/components/ui/button.tsx, src/components/ui/input.tsx, src/components/ui/label.tsx, src/components/ui/card.tsx, src/components/ui/switch.tsx, src/components/ui/tabs.tsx, src/components/ui/kbd.tsx, src/components/ui/alert.tsx, src/components/ui/badge.tsx, src/lib/utils.ts, components.json, tsconfig.json, vite.config.ts, package.json
confidence: confirmed
verified_at: 2026-11-24
keywords: shadcn/ui, components/ui, cn, tailwind-merge, clsx, class-variance-authority, cva, radix-ui, lucide-react, components.json, @/ alias, Button, Input, Label, Card, Switch, Tabs, segmented control, Kbd, Alert, Badge, data-slot
---

# shadcn/ui Kit

> Screens are composed from one kit in `src/components/ui/`: shadcn/ui components (Radix primitives + cva variants), rewritten onto the app's own tokens and Apple-style motion. A screen reaches for the kit before writing a styled element by hand.

Added on 2026-11-24 at the owner's request ("gom lại thành kit"), together with the
apple-design restyle.

## What is in it

| Component | Built on | App-specific shape |
|---|---|---|
| `Button` | `Slot` (asChild) + cva | variants `default` (primary fill), `secondary` (`--fill`), `ghost`, `destructive` (red text, red tint on hover); sizes `default` `xs` `sm` `lg` `icon` `icon-sm`. Uses the `press` utility; `type` defaults to `"button"` so a kit button never submits a form by accident. On a coarse pointer every size gets `min-h-11` (icon sizes also `min-w-11`): Apple's 44 px target on touch, desktop sizes unchanged |
| `Input` | `<input>` | filled `--surface-2` field, no outline of its own (the global focus ring marks it) |
| `Label` | Radix Label | the field-label style: `text-xs` muted medium |
| `Card` (+ `Header` `Title` `Description` `Action` `Content` `Footer`) | `<div>` | grouped panel: `rounded-2xl`, `shadow-card`, no border, 16px padding, 12px gap (not shadcn's 24px) |
| `Switch` | Radix Switch | iOS proportions, white thumb in both schemes, spring travel; while pressed (`group-active/switch`) the thumb widens 20→24 px toward its travel side (checked: `translate-x-3`) |
| `Tabs` / `TabsList` / `TabsTrigger` / `TabsContent` | Radix Tabs | an Apple **segmented control**: `TabsList` takes `segment` (active index) and `segments` (count) and paints one raised thumb as a `::before` that slides `translate-x: index × 100%` on the spring; triggers are equal width. Coarse pointer: list `h-12` so each segment is 44 px. Radix activates a tab on `mousedown`, so the thumb already answers the press — no extra press style needed |
| `Kbd` / `KbdGroup` | `<kbd>` | keycap with a hairline and 1px lip on `--surface` (keeps the muted label ≥ 4.5:1) |
| `Alert` (+ `Title` `Description`) | cva | variants `destructive` (`role="alert"`) and `success` (`role="status"`); text stays `ink`, the icon and a 10% tint carry the meaning |
| `Badge` | cva | variants `neutral`, `up` (red, spending rose), `down` (green, fell); 8% tint keeps coloured text ≥ 4.5:1 |

Icons come from `lucide-react`. `cn()` in `src/lib/utils.ts` is
`twMerge(clsx(...))`, so a `className` passed to a kit component overrides its
defaults (`text-ink-muted` beats the variant's `text-danger`, and so on).

## Rules

1. **The kit speaks the app's tokens, never shadcn's.** shadcn's generated code
   uses `bg-background`, `text-muted-foreground`, `bg-accent`, `ring-ring`… none of
   which exist here, and shadcn's `accent` (a grey hover) collides with this app's
   `accent` (the green "spending fell"). Every component is rewritten onto
   `surface` / `fill` / `ink` / `primary` / `danger` (see
   [theme-tokens](theme-tokens.md)). Do not add shadcn's CSS variables or its
   `.dark` class variant to `index.css`.
2. **Keep shadcn's structure:** function components, `data-slot` attributes,
   `cva` variants, `React.ComponentProps<…>` props, `asChild` where shadcn has it.
   That keeps a future `shadcn add` diff readable.
3. **Focus is global.** Kit components draw no `focus-visible:ring-*` of their own;
   the unlayered `:focus-visible` outline in `index.css` is the one ring.
4. **Motion goes through the tokens:** `press` for presses, `ease-spring` +
   `duration-440` for travel, so `prefers-reduced-motion` reaches the kit too.
5. **Not everything becomes a kit component.** The category chips in
   `ExpenseForm` stay a hand-rolled `role="radiogroup"`: Radix RadioGroup swallows
   Enter, and Enter-to-save from the group is part of the
   [fast-entry-goal](fast-entry-goal.md) path. The chips still use the kit's
   `press` utility and tokens. The native date/time overlays also stay custom (see
   [ui-conventions](ui-conventions.md)).

6. **Touch is a first-class pointer.** Anything revealed by hover must also show on
   `pointer-coarse`, and interactive targets reach 44 px there; the global
   `-webkit-tap-highlight-color: transparent` leaves `press` as the only tap
   feedback. Baseline: [apple-design-audit](apple-design-audit.md).

## Adding a component

`components.json` is configured (style `new-york`, Tailwind v4, `cssVariables`,
aliases `@/components`, `@/components/ui`, `@/lib/utils`, icon library lucide).
The `@/` alias is mirrored in `tsconfig.json` `paths` and in `vite.config.ts`
(`{ find: /^@\//, replacement: "/src/" }`, root-relative so the config needs no
Node import).

`pnpm dlx shadcn@<version> add <name>` then **review the generated file before
using it**. On 2026-11-24, shadcn 4.23.0 wrote `import { cn } from "cn"` instead of
`@/lib/utils`, added an unrelated npm package `cn` to `package.json`, and left
`class-variance-authority` and `lucide-react` out of the dependencies. All three
were fixed by hand. The CLI did not touch `src/index.css` for the components added
(none ship CSS variables). After adding, rewrite the classes onto the tokens (rule 1).

## See also

- [theme-tokens](theme-tokens.md)
- [ui-conventions](ui-conventions.md)
- [ui-design-skills](ui-design-skills.md)
- [tech-stack-and-layout](../architecture/tech-stack-and-layout.md)
