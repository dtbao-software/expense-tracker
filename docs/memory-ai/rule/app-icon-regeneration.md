---
title: App Icon Regeneration
category: rule
order: 8
purpose: How to change the app icon without breaking the tray, and what the regen command leaves behind.
status: active
updated: 2026-08-15
source: app-icon.svg, README.md:27-36, src-tauri/tauri.conf.json:36-42, src-tauri/src/reminder.rs:183-184
confidence: confirmed
keywords: app-icon.svg, pnpm tauri icon, default_window_icon, icon.ico
---

# App Icon Regeneration

> `app-icon.svg` at the repo root is the single source; everything under `src-tauri/icons/` is generated and should never be hand-edited.

## The procedure

1. Edit `app-icon.svg`.
2. Run `pnpm tauri icon app-icon.svg`.
3. **Delete what the app does not use**: the command also writes
   `src-tauri/icons/android/`, `src-tauri/icons/ios/` and
   `src-tauri/icons/64x64.png`. None is referenced by any bundle target. Remove
   them before committing.
4. Commit the regenerated set together with the SVG.

No config edit is needed: `bundle.icon` already points at the generated paths, and
the tray reuses `app.default_window_icon()`, so the tray icon follows the bundle
icon automatically.

## Two constraints on the SVG itself

**No `<text>` elements.** The renderer inside `tauri icon` resolves no webfont, so
a glyph can come out empty while the command still exits zero. The ₫ mark is drawn
from primitives — a stroked circle for the bowl, a rounded rect for the stem, a
short rect for the crossbar of đ. Anything textual must be drawn the same way.

**Legible at 32 px.** The icon appears in the taskbar and the tray at small sizes.
The current design uses a ~11 % stroke width and a solid accent dot for exactly that
reason. Check the generated `32x32.png`, not just the 1024 source.

Colours follow the app theme: the background gradient is the primary blue
(`#3b82f6` → `#1e40af`) and the corner dot is the accent green (`#059669`). See
[theme-tokens](theme-tokens.md).

## Verifying it actually took

⚠️ `cargo build` alone does **not** re-embed a changed `.ico` into the executable —
the build script does not always rerun on an icon change, so the binary keeps the
old icon while the build stays green. Force it with
`cargo clean -p quan-ly-chi-tieu` before rebuilding, or use
`pnpm tauri build`. To confirm, extract the icon from the built exe rather than
trusting the build output.

`icon.ico` should carry six sizes (16, 24, 32, 48, 64, 256).

## See also

- [packaging-and-install](../architecture/packaging-and-install.md)
- [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md)
