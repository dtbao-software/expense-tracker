# Quản lý chi tiêu

![version](https://img.shields.io/badge/version-0.2.0-1e40af)
![platform](https://img.shields.io/badge/platform-Windows-0078d4)
![built with](https://img.shields.io/badge/built%20with-Tauri%20v2%20%2B%20React%2019-24c8db)

A desktop personal expense tracker for Windows. A month calendar shows what was
spent each day, an expense is logged in a few keystrokes, categories are yours to
define, the app starts with Windows, and it reminds you at a time you choose if the
day still has nothing in it.

The application interface is in Vietnamese; this document, the code and the commit
history are in English.

Tauri v2 (Rust) + React 19 + TypeScript + Vite + Tailwind CSS v4, with UI
components from a shadcn/ui kit (Radix primitives) in `src/components/ui/`. Data
lives in a single SQLite file inside the install folder.

## Logging an expense

The app is built to make logging fast. A typical expense needs no mouse:

| Keys | Does |
|------|------|
| `Ctrl+Alt+N` | Opens the entry form from anywhere in Windows, even while the app is in the tray |
| `50k`, `2tr` | Short amounts: `k` = nghìn, `tr` (or `m`) = triệu |
| `Alt+1` … `Alt+9` | Picks a category (the numbers show while `Alt` is held) |
| `Enter` | Saves |
| `Esc` | Clears the form; on an empty form, hides the window to the tray |

The date defaults to the day selected on the calendar (today when the form opens),
and the category to the last one used. Only the amount is required.

If another program already owns `Ctrl+Alt+N`, the shortcut stays inactive; the tray
menu's *Nhập khoản chi* and `Ctrl+N` inside the window still open the form.

## Install

Download the setup executable from the
[latest release](../../releases/latest) and run it.

The installer runs in `currentUser` mode: **no administrator rights are needed**. It
defaults to `%LOCALAPPDATA%\Quản lý chi tiêu` and offers a page to choose another
folder.

> Do not install into a folder that requires administrator rights, such as
> `C:\Program Files`. The application writes its database next to its own
> executable and will report a clear error instead of starting normally.

## Your data

Everything lives in **one SQLite file, `data.db`, next to the `.exe`** — that is,
inside the folder you chose when installing. Backing up means copying that file, or
the whole folder. The real path is shown in *Cài đặt → Dữ liệu*, with a button to
open the folder.

## Running in the tray

The app lives in the system tray. The window's X button (or `Esc` on an empty entry
form) only hides it; the process keeps running so the reminder and `Ctrl+Alt+N`
still work. Quit for real from the tray menu →
*Thoát*.

When the configured time arrives and nothing has been logged that day, the app
raises a notification and opens the entry screen. If you have just logged into
Windows and the reminder time has already passed, the window opens immediately.

## Build from source

Requirements: Rust (stable) with Visual Studio 2022 Build Tools (MSVC), Node.js 22.18+
(its type stripping runs the `src/lib` tests) and pnpm 10+.

```bash
pnpm install                  # frontend dependencies
pnpm tauri dev                # run the app in dev mode
pnpm build                    # tsc + vite build (frontend check only)
pnpm test                     # src/lib unit tests, plain Node
cargo test --workspace        # the Rust test suite (whole Cargo workspace)
pnpm tauri build              # release build + NSIS installer
```

The dev server port is **1430**, not Tauri's usual 1420, and `strictPort` is on — it
fails rather than silently moving to another port.

The `@tauri-apps/*` npm packages are pinned to the same minor as the Rust crates in
the root `Cargo.lock` (`tauri build` refuses to bundle a mismatch), and
`tauri-plugin-global-shortcut` is held at 2.3.x because newer releases require a
newer `tauri`. Upgrade the crates and the npm packages together.

### Helper scripts (preferred over the raw commands)

```bash
python docs/scripts/build-release.py              # cargo test + pnpm test -> NSIS installer
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # run dev (dev database: target/debug/data.db)
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev database first
python docs/scripts/build-run-dev.py --remind-now --autostart   # reproduce "logged in,
                                                  # reminder time passed, nothing entered"
python docs/scripts/build-run-dev.py --cdp        # DevTools on http://127.0.0.1:9222
```

`build-release.py` refuses to build while the app is still running — otherwise the
only symptom is an opaque `LNK1104` linker error — and prints the resulting setup
path and size. `build-run-dev.py` fails early when the dev port is taken, because
`strictPort` means Vite will not fall back to another one.

## The app icon

`app-icon.svg` at the repository root is the only source. Edit it, then:

```bash
pnpm tauri icon app-icon.svg
```

This overwrites `src-tauri/icons/`. It also emits `android/`, `ios/` and
`64x64.png`, which this app does not use — delete them before committing.

## Releasing

The version lives in **`[workspace.package]` of the root `Cargo.toml` and nowhere
else**; every Rust package inherits it. Neither
`tauri.conf.json` nor `package.json` carries a `version` key: Tauri falls back to
the Cargo package version, and the npm package is private.

```bash
python docs/scripts/bump-version.py 0.2.0     # Cargo.toml + Cargo.lock + README badge + CHANGELOG
git commit -am "chore(release): v0.2.0"
git tag v0.2.0 && git push origin v0.2.0
```

Pushing the tag is what ships. The release workflow:

1. checks that the tag matches the version in `Cargo.toml` and that
   [CHANGELOG.md](CHANGELOG.md) has a section for it, before anything is built;
2. builds and tests the desktop app on Windows (NSIS `setup.exe`) and on Linux
   (`.deb`, `.AppImage`);
3. builds the server for Linux and Windows and packs each as
   `expense-server-<v>-<platform>` with every installer in `downloads/`, the files
   in [`deploy/`](deploy/) and the [deployment guide](docs/deploy/server.md);
4. publishes one GitHub Release with all five files and that version's notes.

Every push to any branch also runs the check workflow on Windows and on Linux:
TypeScript build, `pnpm test`, `cargo fmt --check`, Clippy with warnings denied,
`cargo test`, and on Linux the `.deb`/`.AppImage` bundles.

## Documentation

[`docs/memory-ai/`](docs/memory-ai/) holds a plain-text description of the whole
system — architecture, data shapes, contracts, behaviour and conventions —
sufficient to understand it or rebuild an equivalent.
[`docs/memory-ai/memory.md`](docs/memory-ai/memory.md) is all of it in one file, as an
optional export.

## License

Copyright @ 2025 dtbao. All rights reserved.
