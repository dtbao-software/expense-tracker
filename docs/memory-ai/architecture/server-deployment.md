---
title: Server Packaging and Deployment
category: architecture
order: 4
purpose: What a server release contains, which folders the server uses at run time, and how it is run behind a Cloudflare Tunnel on Linux or Windows.
status: active
updated: 2026-11-24
source: crates/expense-server/src/cli.rs:26-100, crates/expense-server/src/cli.rs:181-243, crates/expense-server/src/state.rs:10-18, deploy/expense-server.service, deploy/cloudflared-config.example.yml, docs/deploy/server.md, .github/workflows/release.yml:117-185, docs/scripts/build-release.py:90-110
confidence: inferred
verified_at: 2026-11-24
keywords: expense-server, server.db, data folder, downloads folder, --public-url, Secure cookie, systemd, expense-server.service, cloudflared, Cloudflare Tunnel, trycloudflare, README-server.md, schtasks, backup
---

# Server Packaging and Deployment

> The server is one self-contained binary (web app embedded) that listens on `127.0.0.1:8787`, keeps `server.db` in a data folder and offers the desktop installers from a downloads folder; HTTPS and the public hostname come from a Cloudflare Tunnel in front of it.

## Release archive

Built by the release workflow's `server` job for `linux-x86_64` (`.tar.gz`) and
`windows-x86_64` (`.zip`), and locally by `build-release.py` (Windows zip only).
Layout of `expense-server-<version>-<platform>/`:

| Entry | Content |
|---|---|
| `expense-server` / `expense-server.exe` | the release binary, `dist/` embedded |
| `downloads/` | every desktop installer of the same release (Windows setup, `.deb`, `.AppImage`; the local Windows zip carries only the setup) |
| `deploy/` | `expense-server.service`, `cloudflared-config.example.yml` |
| `README-server.md` | a copy of `docs/deploy/server.md` |

So a fresh server offers the apps for download from its first start (see
[server-http-surface](../behavior/server-http-surface.md)).

## Run-time folders

| Folder | Default | Flag |
|---|---|---|
| data — holds `server.db` (+ `-wal`/`-shm`, WAL mode) | `data/` beside the binary, created on first run | `--data <dir>` (every subcommand) |
| downloads — installers listed at `/api/downloads` | `downloads/` beside the binary; a missing folder just means an empty list | `serve --downloads <dir>` |

"Beside the binary" is `std::env::current_exe()`'s parent. The CLI is in
[server-cli](../interface/server-cli.md).

## `--public-url` and the cookie

`serve --public-url <url>` only does two things: it is printed at start, and when it
starts with `https://` (case-insensitive) the session cookie gets `Secure`
(`Config.secure_cookie`). Behind a Cloudflare Tunnel it must be the https hostname;
for plain-http local testing it is omitted. Nothing else (CORS, redirects, links)
depends on it.

## Linux (systemd)

`deploy/expense-server.service` runs `/opt/expense-server/expense-server serve
--bind 127.0.0.1:8787 --data /var/lib/expense-server --downloads
/opt/expense-server/downloads --public-url https://chitieu.example.com` as user and
group `expense`, `Restart=on-failure`, with hardening `NoNewPrivileges`,
`ProtectSystem=strict`, `ProtectHome`, `PrivateTmp` and
`ReadWritePaths=/var/lib/expense-server` — the data folder is the only writable
path. The guide creates the system user and the folders first.

## Windows

Unzip anywhere and run `expense-server.exe serve`; the guide registers a boot task
with `schtasks /SC ONSTART /RU SYSTEM` passing explicit `--data`, `--downloads` and
`--public-url`.

## Cloudflare Tunnel

`deploy/cloudflared-config.example.yml` maps one hostname to
`http://127.0.0.1:8787` and answers everything else with `http_status:404`.
Cloudflare terminates HTTPS; the server stays plain HTTP on localhost. Two rules
from the guide:

- **No Cloudflare Access in front of `/api/*` and `/downloads/*`**: the desktop app
  signs in with the server's own accounts and cannot pass an Access login page.
- A quick tunnel (`cloudflared tunnel --url http://127.0.0.1:8787`, a temporary
  `trycloudflare.com` URL) exposes the sign-in page to anyone with the address.
  On a machine that already has `~/.cloudflared/config.yml` (a named tunnel),
  `cloudflared` reads it even for a quick tunnel and joins **the named tunnel**
  (the trycloudflare address answers 404); run it with an empty `--config` file and
  check that the log's `Settings:` line shows no `credentials-file`
  (`docs/deploy/server.md`, `eebd5e4`).

🟡 Not verified: the named-tunnel steps of the guide were written, not executed. The
quick-tunnel check passed over real HTTPS (see [progress](../progress.md)). When the origin is
down, Cloudflare answers 502–504 or 530 with an HTML page; both clients turn those
into *"Không kết nối được máy chủ…"* (see
[vietnamese-error-strings](../rule/vietnamese-error-strings.md)).

## First run, accounts, backup

- `serve` on an empty database prints how to create the first admin
  (`expense-server create-user <tên> --admin`); there is no sign-up page.
- v0.1.0 data comes in once with `import-db` — see
  [legacy-import](../behavior/legacy-import.md).
- Back up the data folder; a consistent copy is taken with the server stopped or
  with `sqlite3 server.db ".backup backup.db"`. Update = stop, replace the binary
  and `downloads/`, start; the data folder stays.

## See also

- [tech-stack-and-layout](tech-stack-and-layout.md)
- [auth-and-sessions](../behavior/auth-and-sessions.md)
- [release-process](../rule/release-process.md)
