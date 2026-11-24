# Quản lý chi tiêu

![version](https://img.shields.io/badge/version-0.1.0-1e40af)
![platform](https://img.shields.io/badge/platform-Windows-0078d4)
![built with](https://img.shields.io/badge/built%20with-Electron%20%2B%20React%2019-47848f)

A desktop personal expense tracker for Windows. A month calendar shows what was
spent each day, an expense is logged in a few keystrokes, categories are yours to
define, the app starts with Windows, and it reminds you at a time you choose if the
day still has nothing in it.

The application interface is in Vietnamese; this document, the code and the commit
history are in English.

Electron + React 19 + TypeScript + Vite + Tailwind CSS v4. Data lives in a single
SQLite file inside the install folder, read through Node's built-in `node:sqlite` —
no native module to rebuild.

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

The installer runs per user: **no administrator rights are needed**. It defaults to
`%LOCALAPPDATA%\Programs\expense-tracker` and offers a page to choose another
folder.

Windows knows the app as **expense-tracker** — that is the Start menu shortcut, the
Add/Remove Programs entry and the executable name. The interface itself stays
Vietnamese: the window title and tray tooltip read "Quản lý chi tiêu".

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

Requirements: Node.js 22.18+ and pnpm 10+. No compiler toolchain — the only native
code is Electron itself, downloaded prebuilt.

```bash
pnpm install                  # dependencies (this downloads Electron once, ~100 MB)
pnpm dev                      # Vite dev server on :1430
pnpm dev:app                  # Electron against that dev server (second terminal)
pnpm build                    # tsc + vite build (frontend check only)
pnpm test                     # main-process + src/lib tests, plain Node (22.18+ strips TS types)
pnpm dist                     # frontend build + NSIS installer into release/
```

The dev server port is **1430** and `strictPort` is on — it fails rather than
silently moving to another port. `electron/main.js` falls back to that exact URL
whenever the app is not packaged.

### Helper scripts (preferred over the raw commands)

```bash
python docs/scripts/build-release.py              # tests -> frontend -> NSIS installer
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # starts Vite AND Electron
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev database first
python docs/scripts/build-run-dev.py --remind-now --autostart   # reproduce "logged in,
                                                  # reminder time passed, nothing entered"
python docs/scripts/build-run-dev.py --cdp        # DevTools on http://127.0.0.1:9222
```

`build-run-dev.py` is the one command for a dev run: it starts Vite, waits for the
port, launches Electron against it, and takes Vite down on exit. It fails early
when the port is taken, because `strictPort` means Vite will not fall back to
another one. `build-release.py` refuses to build while the app is still running —
electron-builder would otherwise fail on a locked `.exe` mid-package.

An unpackaged run keeps its own database at `dev-data.db` in the repository root,
so it never touches an installed copy's data.

## The app icon

`app-icon.svg` at the repository root is the only source. Rasterise it into the
three files the app and the installer consume:

| File | Size | Used by |
|------|------|---------|
| `build/icon.ico` | 6 sizes, 16–256 | the installer and the `.exe` resource |
| `electron/icons/icon.png` | 512×512 | the window and the notification |
| `electron/icons/tray.png` | 32×32 | the tray |

electron-builder re-embeds `build/icon.ico` on every package, so a changed icon
cannot silently fail to take.

## Releasing

The version lives in **`package.json` and nowhere else** — electron-builder reads
it for the installer name, the product metadata and the exe resource.

```bash
python docs/scripts/bump-version.py 0.2.0     # package.json + README badge + CHANGELOG
git commit -am "chore(release): v0.2.0"
git tag v0.2.0 && git push origin v0.2.0
```

Pushing the tag is what ships: the release workflow verifies that the tag matches
the version in `package.json`, runs the tests, builds the NSIS installer on Windows,
and publishes a GitHub Release with the installer attached and the notes taken from
that version's section of [CHANGELOG.md](CHANGELOG.md). A tag that disagrees with
`package.json` fails before anything is built.

Every push to any branch also runs the check workflow: TypeScript build and the
test suite.

## Documentation

[`docs/memory-ai/`](docs/memory-ai/) holds a plain-text description of the whole
system — architecture, data shapes, contracts, behaviour and conventions —
sufficient to understand it or rebuild an equivalent.
[`docs/memory-ai/memory.md`](docs/memory-ai/memory.md) is all of it in one file.

## License

Copyright @ 2025 dtbao. All rights reserved.
