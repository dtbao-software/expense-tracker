---
title: App Icon Regeneration
category: rule
order: 8
purpose: How to change the app icon without breaking the tray, and which three files must move together.
status: active
updated: 2026-11-24
source: app-icon.svg, README.md, electron-builder.yml, electron/main.js:73, electron/main.js:126-127
confidence: confirmed
verified_at: 2026-11-24
keywords: app-icon.svg, build/icon.ico, electron/icons/icon.png, electron/icons/tray.png, nativeImage, Tray
---

# App Icon Regeneration

> `app-icon.svg` at the repo root is the single source; the three raster files derived from it are generated and should never be hand-edited.

## The three files

| File | Size | Used by | Lives under `files`? |
|---|---|---|---|
| `build/icon.ico` | 6 sizes, 16–256 | the NSIS installer and the `.exe` version resource | **no** — `build/` is electron-builder's resource dir, not app content |
| `electron/icons/icon.png` | 512×512 | `BrowserWindow.icon`, the notification icon | yes |
| `electron/icons/tray.png` | 32×32 | `new Tray(...)` | yes |

**This is the trap the conversion introduced.** Under Tauri the tray reused
`app.default_window_icon()`, so changing the bundle icon changed the tray for free.
It does not any more: `tray.png` is its own asset, and an icon change that updates
only `build/icon.ico` leaves a stale tray icon with no error anywhere.

The split between `build/` and `electron/icons/` is not cosmetic either. Anything
the *running app* loads must be inside `files:` in `electron-builder.yml`;
`build/` is consumed by the packager and never copied into `app.asar`. An icon put
only in `build/` and referenced from `main.js` works in dev, where `build/` is on
disk, and breaks in the packaged app. How it breaks depends on the consumer:
`new Tray(...)` throws *"Failed to load image from path …"*, while a
`BrowserWindow` `icon` with a bad path is silently ignored (both checked against
Electron 43.4.0).

## The procedure

1. Edit `app-icon.svg`.
2. Rasterise it to the three files above. The repo carries no rasteriser — use
   Inkscape, `npx svgexport`, or any tool that produces a multi-size `.ico`.
   **Ignore the header comment in `app-icon.svg`:** it still says to regenerate
   `src-tauri/icons/` with `pnpm tauri icon app-icon.svg`. That is a known stale
   instruction from the Tauri era — there is no `src-tauri/` and no Tauri CLI any
   more.
3. Check `electron/icons/tray.png` at 100 % before committing. It is the smallest
   and the one most likely to turn to mud.
4. Commit all three together with the SVG.

## Two constraints on the SVG itself

**No `<text>` elements.** A rasteriser may resolve no webfont, so a glyph can come
out empty while the command still exits zero. The ₫ mark is drawn from primitives —
a stroked circle for the bowl, a rounded rect for the stem, a short rect for the
crossbar of đ. Anything textual must be drawn the same way.

**Legible at 32 px.** The icon appears in the taskbar and the tray at small sizes.
The current design uses a ~11 % stroke width and a solid accent dot for exactly that
reason. Check the generated 32 px file, not just the 1024 source.

Colours follow the app theme: the background gradient is the primary blue
(`#3b82f6` → `#1e40af`) and the corner dot is the accent green (`#059669`). See
[theme-tokens](theme-tokens.md).

## Verifying it actually took

The Tauri-era hazard is gone: `cargo build` used to leave a changed `.ico`
un-embedded while the build stayed green, which needed a `cargo clean` to force.
electron-builder re-embeds `build/icon.ico` on every package, so the installer and
the `.exe` always reflect the current file.

What replaces it is the tray-icon divergence above — the failure mode moved from
"stale exe icon" to "stale tray icon", and only the second one is silent.

## See also

- [packaging-and-install](../architecture/packaging-and-install.md)
- [tray-and-window-lifecycle](../behavior/tray-and-window-lifecycle.md)
