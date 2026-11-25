---
title: Apple-Design Element Audit (2026-11-24)
category: rule
order: 14
purpose: The baseline from checking every UI element against the apple-design skill - what passed, what was fixed, what was a wrong finding - so later UI work keeps these properties.
status: active
updated: 2026-11-24
source: src/components/ui/button.tsx, src/components/ui/switch.tsx, src/components/ui/tabs.tsx, src/components/DayDetail.tsx, src/components/Settings.tsx, src/components/Account.tsx, src/components/ExpenseForm.tsx, src/components/Footer.tsx, src/index.css
confidence: confirmed
verified_at: 2026-11-24
keywords: apple-design, audit, pointer-coarse, min-h-11, tap-highlight, hover-only, undo, NOTICE_MS, group-active/switch, segmented control, Radix Tabs mousedown, Footer
---

# Apple-Design Element Audit (2026-11-24)

> Every element was checked against `/apple-design` (with `/ui-ux-pro-max` for structure); deviations were fixed in `f94c20b`, `ed26bb3`, `c4ee340`, `d1fb0e1`, and these properties are now the baseline.

Requested by the owner ("dò lại từng element có đúng kiểu của apple-design
không"); all four fix groups approved. Project rules still win over the skills —
see [ui-design-skills](ui-design-skills.md).

## Passed as they were

Button (`press` on pointer-down, critically damped spring), Input, Label, Card,
Alert, Badge, Kbd, the calendar cell and direction-aware month slide, the amount
field and the saved line (feedback near the cause, no layout shift), reduced-motion
and increased-contrast handling in `index.css`. Materials/translucency: not
applicable (no floating chrome).

## Fixed

| Finding | Fix | Doc |
|---|---|---|
| Day-list delete hover-only (invisible on touch) | always visible on `pointer-coarse` | [day-list-undo](../behavior/day-list-undo.md) |
| Small targets (28–32 px) on touch | kit Button `pointer-coarse:min-h-11` (+ `min-w-11` for icon sizes), category chips `pointer-coarse:h-11`, segmented list `pointer-coarse:h-12` (segments 44 px) | [ui-kit](ui-kit.md) |
| Grey tap flash over the press | `html { -webkit-tap-highlight-color: transparent }` | |
| One-click delete with no way back | 5 s in-place undo line | [day-list-undo](../behavior/day-list-undo.md) |
| Category editor ignored Enter/Esc, lost focus | real form; name autofocus; Esc cancels; focus back to Sửa | [settings-screen](../behavior/settings-screen.md) |
| "Thêm" validated on submit | disabled while the name is blank | same |
| Reminder switch/time kept a failed value | revert on failure | same |
| Success banner never cleared | `NOTICE_MS = 4000`; errors stay | same |
| Reset-password row had no Esc | Esc cancels, focus back to its button | [sign-in-and-accounts-ui](../behavior/sign-in-and-accounts-ui.md) |
| Switch thumb inert on press | thumb widens 20→24 px while held, toward its travel side | [ui-kit](ui-kit.md) |
| Footer `Copyright @` | `©` | |

Desktop (fine pointer) sizes are unchanged; measured with CDP touch emulation at
390×844 vs 1280×800 on 2026-11-24.

## Wrong finding, kept as a lesson

"The segmented control has no press feedback" was **wrong**: Radix Tabs activate on
`mousedown`, so the thumb already slides on pointer-down. A dim-on-press rule was
added and then removed after a CDP press-and-hold showed `data-state=active` before
release. Check the primitive's real event before "fixing" feedback.

## See also

- [ui-design-skills](ui-design-skills.md)
- [ui-kit](ui-kit.md)
