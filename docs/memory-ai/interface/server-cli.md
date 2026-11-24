---
title: Server Command Line
category: interface
order: 6
purpose: The expense-server subcommands, their flags and defaults, how passwords are read, and what each prints or refuses.
status: active
updated: 2026-11-24
source: crates/expense-server/src/main.rs, crates/expense-server/src/cli.rs:15-179, crates/expense-server/src/cli.rs:181-243
confidence: confirmed
verified_at: 2026-11-24
keywords: expense-server, serve, create-user, reset-password, import-db, --bind, --data, --downloads, --public-url, --admin, --password-stdin, --user, 127.0.0.1:8787, rpassword, clap
---

# Server Command Line

> Four clap subcommands — `serve`, `create-user`, `reset-password`, `import-db` — each taking `--data`; messages are Vietnamese and any failure prints `Lỗi: <message>` and exits 1.

`main.rs` parses `Cli` and runs `cli::run`; an `Err(message)` is printed to stderr
as `Lỗi: {message}` with exit code 1. `--version` / `--help` come from clap
(`about` is Vietnamese).

`create-user`, `reset-password` and `import-db` write a change-log row as
`CLI (máy chủ)` (via `cli`) in the same unit as the change — see
[audit-log](../data/audit-log.md).

## Common flag

`--data <THƯ_MỤC>` on every subcommand: the folder holding `server.db`; default
`data/` beside the executable, created if missing. Opening goes through
`store::open`, so a v0.1.0 `data.db` given as the data file is refused with a hint
to use `import-db`. See [sqlite-schema](../data/sqlite-schema.md).

## `serve`

| Flag | Default | Effect |
|---|---|---|
| `--bind <addr>` | `127.0.0.1:8787` | listen address (localhost only by default; the tunnel points here) |
| `--downloads <dir>` | `downloads/` beside the executable | folder offered at `/downloads` |
| `--public-url <url>` | none | printed at start; an `https://` URL turns on the cookie's `Secure` flag |

On start: opens the store; with zero users prints how to create the first admin;
spawns an hourly sweeper deleting expired sessions (a failure is a `[warn]` line);
binds (failure → *"Không lắng nghe được trên {bind}: …"*); prints *"Quản lý chi tiêu
server {version} đang chạy tại http://{bind}"*; serves until Ctrl+C with graceful
shutdown (*"Đang dừng máy chủ..."*). Uses production argon2 parameters. See
[server-http-surface](../behavior/server-http-surface.md).

## `create-user <username> [--admin] [--password-stdin]`

Reads a new password (below), hashes it with argon2id and calls
`store::create_user` (seeds the eight default categories). Username rules:
trimmed, 1..=64 characters, no whitespace or control characters; a duplicate
(case-insensitive) → *"Tài khoản "{name}" đã tồn tại."* Prints *"Đã tạo tài khoản
"{name}" (quản trị)."* for an admin.

## `reset-password <username> [--password-stdin]`

Looks the user up (case-insensitive; unknown → *"Không có tài khoản "{name}"."*),
reads a new password, stores the new hash and **deletes every session** of that
user. This is the only recovery path for a forgotten admin password.

## `import-db --user <username> <file>`

Imports a v0.1.0 desktop `data.db` into an existing account and prints the counts
(expenses, new categories, merged categories, settings). See
[legacy-import](../behavior/legacy-import.md).

## Reading a password

`read_new_password(from_stdin)`: with `--password-stdin` **or when stdin is not a
terminal**, one line is read from stdin (trailing CR/LF stripped) — that is how
`build-run-dev.py` seeds the dev account. On a terminal, `rpassword` prompts twice
(*"Mật khẩu: "*, *"Nhập lại mật khẩu: "*) and refuses a mismatch. Either way the
password must have at least 8 characters (`PASSWORD_MIN`). Passwords are never
accepted as a command-line argument.

## See also

- [server-deployment](../architecture/server-deployment.md)
- [cli-flags-and-env](cli-flags-and-env.md) — the desktop app's flag and the dev env vars
- [auth-and-sessions](../behavior/auth-and-sessions.md)
