---
title: App Icon Regeneration
category: rule
order: 8
purpose: How to change the app icon, which generated files to keep, and how to confirm the exe picked it up.
status: active
updated: 2026-11-24
source: app-icon.svg, src-tauri/tauri.conf.json, src-tauri/icons/icon.ico, src-tauri/src/reminder.rs:182-184
confidence: inferred
verified_at: 2026-11-24
keywords: app-icon.svg, pnpm tauri icon, src-tauri/icons, icon.ico, default_window_icon, tray icon, cargo clean
---

# App Icon Regeneration

> `app-icon.svg` at the repo root is the single source; everything under `src-tauri/icons/` is generated and should never be hand-edited.

## The procedure

1. Edit `app-icon.svg`.
2. Run `pnpm tauri icon app-icon.svg` (the command the SVG's own header comment
   names).
3. **Delete what the app does not use**: the command also writes
   `src-tauri/icons/android/`, `src-tauri/icons/ios/` and
   `src-tauri/icons/64x64.png`. None is referenced by any bundle target. Remove
   them before committing.
4. Commit the regenerated set together with the SVG.

No config edit is needed: `bundle.icon` already points at the generated paths, and
the tray reuses `app.default_window_icon()`, so the tray icon follows the bundle
icon automatically — there is no separate tray asset.

## Two constraints on the SVG itself

**No `<text>` elements.** The renderer inside `tauri icon` resolves no webfont, so
a glyph can come out empty while the command still exits zero. The ₫ mark is drawn
from primitives — a stroked circle for the bowl, a rounded rect for the stem, a
short rect for the crossbar of đ. Anything textual must be drawn the same way.

**Legible at 32 px.** The icon appears in the taskbar and the tray at small sizes.
The current design uses a ~11 % stroke width (112/1024) and a solid accent dot for
exactly that reason. Check the generated `32x32.png`, not just the 1024 source.

Colours follow the app theme: the background gradient is the primary blue
(`#3b82f6` → `#1e40af`) and the corner dot is the accent green (`#059669`). See
[theme-tokens](theme-tokens.md).

## Verifying it actually took

⚠️ 🟡 Recorded in the v0.1.0 era, not re-tested since: `cargo build` alone did not
always re-embed a changed `.ico` into the executable — the build script did not
rerun on the icon change, so the binary kept the old icon while the build stayed
green. Force it with `cargo clean -p quan-ly-chi-tieu` before rebuilding, or use
`pnpm tauri build`, and confirm by extracting the icon from the built exe rather
than trusting the build output.

`icon.ico` carries six sizes (16, 24, 32, 48, 64, 256 — read from its header on
2026-11-24). The icon files are byte-identical to the set the Electron build used,
so the mark did not change across the round trip.

## See also

- [packaging-and-install](../architecture/packaging-and-install.md)
- [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md)
