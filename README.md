# Expense Tracker (Quản lý chi tiêu)

![version](https://img.shields.io/badge/version-0.7.0-1e40af)
![platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20web-0078d4)
![built with](https://img.shields.io/badge/built%20with-Tauri%20v2%20%2B%20React%2019-24c8db)

A personal expense tracker. A month calendar shows what was spent each day, an
expense or an income is logged in a few keystrokes, categories are yours to define, and the
desktop app reminds you at a time you choose if the day still has nothing in it.

It comes in three parts, released together under one version:

- **The server** (`expense-server`, Linux or Windows) holds every account's data,
  serves the web app, and offers the desktop installers for download. It is meant
  to run behind a Cloudflare Tunnel. Each account has its own data; an administrator
  creates the accounts.
- **The web app**, served by the server, works in any browser, phones included.
- **The desktop app** for Windows and Linux: a tray app with system-wide quick entry
  and the daily reminder, signed in to the server.

Start with the [server deployment guide](docs/deploy/server.md).

The application interface is in Vietnamese; this document, the code and the commit
history are in English.

Tauri v2 (Rust) + React 19 + TypeScript + Vite + Tailwind CSS v4, with UI
components from a shadcn/ui kit (Radix primitives) in `src/components/ui/`. The
server is Rust (axum) over SQLite. One React frontend serves both the web app and
the desktop app.

| Path | What |
|------|------|
| `crates/expense-core/` | Shared model types and the multi-user SQLite store, v0.1.0 import |
| `crates/expense-server/` | The server: accounts, REST API under `/api`, embedded web app, downloads, CLI |
| `src-tauri/` | The desktop app: tray, reminder, `Ctrl+Alt+N`, connection to the server |
| `src/` | The React frontend, used by the web app and the desktop app |

## Logging an expense

The app is built to make logging fast. A typical expense needs no mouse:

| Keys | Does |
|------|------|
| `Ctrl+Alt+N` | Desktop app: opens the entry form from anywhere, even while the app is in the tray |
| `50k`, `2tr` | Short amounts: `k` = nghìn, `tr` (or `m`) = triệu |
| `Alt+1` … `Alt+9` | Picks a category (the numbers show while `Alt` is held) |
| `+` / `-` | In the amount field: switches to income (Thu) / back to spending (Chi) |
| `Enter` | Saves |
| `Esc` | Clears the form; in the desktop app, on an empty form, hides the window to the tray |

The date defaults to the day selected on the calendar (today when the form opens),
and the category to the last one used. Only the amount is required. The form is back
on spending after every save.

Which side a record is on follows its category. To move income that was logged under
an expense category, open *Cài đặt* → *Loại chi tiêu*, edit the category and choose
*Chuyển sang Thu*: everything in it moves, and the same button moves it back.

If another program already owns `Ctrl+Alt+N`, the shortcut stays inactive; the tray
menu's *Nhập khoản chi* and `Ctrl+N` inside the window still open the form. On Linux
the global-shortcut library behind it works with X11; on a Wayland session the
shortcut may stay inactive.

## Install

1. **The server**: download `expense-server-<v>-linux-x86_64.tar.gz` or
   `…-windows-x86_64.zip` from the [latest release](../../releases/latest) and
   follow the [deployment guide](docs/deploy/server.md): install, create the first
   administrator, publish it through Cloudflare Tunnel.
2. **The desktop app**: download it from the server (its sign-in page or *Cài đặt →
   Tải ứng dụng*) or from the release. On Windows the setup runs per user, with **no
   administrator rights**. On first start, enter the server's address and your
   account.

## Your data

Everything lives **on the server**, in one SQLite database, separately per account.
The desktop app keeps only the server address and its session in `client.json` in
the user's config folder. Back up the server's data folder; see the
[guide](docs/deploy/server.md#6-back-up-and-update).

**Coming from 0.1.0?** Its `data.db` (next to the old `.exe`) is not read any more.
Import it once into your account with `expense-server import-db`; see the
[guide](docs/deploy/server.md#3-bring-over-the-data-of-the-010-desktop-app).

## Running in the tray

The app lives in the system tray. The window's X button (or `Esc` on an empty entry
form) only hides it; the process keeps running so the reminder and `Ctrl+Alt+N`
still work. Quit for real from the tray menu →
*Thoát*.

When the configured time arrives and nothing has been logged that day (from the
web or any desktop app, on the account), the app raises a notification and opens
the entry screen. Each computer reminds once a day. If you have just logged into the
computer and the reminder time has already passed, the window opens immediately.

## Build from source

Requirements: Rust (stable) with Visual Studio 2022 Build Tools (MSVC), Node.js 22.18+
(its type stripping runs the `src/lib` tests) and pnpm 10+. On Linux, also the Tauri
system packages listed in the `linux` job of [`ci.yml`](.github/workflows/ci.yml).

```bash
pnpm install                  # frontend dependencies
pnpm build                    # tsc + vite build; the server embeds dist/, so build it first
pnpm test                     # src/lib unit tests, plain Node
cargo test --workspace        # the Rust test suite (core, server, desktop app)
cargo run -p expense-server -- serve --bind 127.0.0.1:8787   # dev server, loopback only (no chitieu.local)
pnpm dev                      # the web app on :1430, /api proxied to that server
pnpm tauri dev                # the desktop app in dev mode
pnpm tauri build              # desktop release build (NSIS on Windows, deb/AppImage on Linux)
```

The dev server port is **1430**, not Tauri's usual 1420, and `strictPort` is on — it
fails rather than silently moving to another port.

The `@tauri-apps/*` npm packages are pinned to the same minor as the Rust crates in
the root `Cargo.lock` (`tauri build` refuses to bundle a mismatch), and
`tauri-plugin-global-shortcut` is held at 2.3.x because newer releases require a
newer `tauri`. Upgrade the crates and the npm packages together.

### Helper scripts (preferred over the raw commands)

```bash
python docs/scripts/build-release.py              # tests -> NSIS installer -> server zip
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # dev server (target/dev-server/) + desktop app
python docs/scripts/build-run-dev.py --reset-db   # wipe the dev server's data first
python docs/scripts/build-run-dev.py --remind-now --autostart   # reproduce "logged in,
                                                  # reminder time passed, nothing entered"
python docs/scripts/build-run-dev.py --cdp        # DevTools on http://127.0.0.1:9222
```

`build-release.py` refuses to build while the app or the server is still running —
otherwise the only symptom is an opaque `LNK1104` linker error — and prints the
setup and the server package with their sizes. `build-run-dev.py` starts a local
server with the account `dev` / `dev-password` unless one already listens on
`127.0.0.1:8787` or `--no-server` is given. `build-run-dev.py` fails early when the dev port is taken, because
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
`cargo test`, and on Linux the `.deb`/`.AppImage` bundles. On `developing`, `main`
and a manual run (*Actions → CI → Run workflow*) it also uploads the Windows
installer and one `expense-server` binary per OS as run artifacts (the Linux binary
needs `chmod +x` after unzipping).

## Documentation

[`docs/deploy/server.md`](docs/deploy/server.md) is the operator's guide to the
server. [`docs/memory-ai/`](docs/memory-ai/) holds a plain-text description of the whole
system — architecture, data shapes, contracts, behaviour and conventions —
sufficient to understand it or rebuild an equivalent.
[`docs/memory-ai/memory.md`](docs/memory-ai/memory.md) is all of it in one file, as an
optional export.

## License

Copyright @ 2025 dtbao. All rights reserved.
