# Running the Expense Tracker server

Since 0.2.0 the product has three parts, released together under one version:

| Part | What it is | Release file |
|------|------------|--------------|
| **Server** | Holds every account's data (SQLite), serves the web app and the API, and offers the desktop installers for download | `expense-server-<v>-linux-x86_64.tar.gz`, `expense-server-<v>-windows-x86_64.zip` |
| **Desktop app, Windows** | Tray app with `Ctrl+Alt+N` quick entry and the daily reminder; signs in to a server | `expense-tracker_<v>_x64-setup.exe` |
| **Desktop app, Linux** | The same app for Linux | `.deb`, `.AppImage` |

Install the server first. Every server archive already carries all the installers in
its `downloads/` folder, so once the server runs, people get the desktop app from
its sign-in page (*Ứng dụng cho máy tính*) or from *Cài đặt → Tải ứng dụng*.

The server listens on **0.0.0.0:8787** by default and answers as
**`http://chitieu.local`** on the home network (section 4b). To reach it from
outside, publish it through a **Cloudflare Tunnel**, which provides HTTPS and a
public hostname without opening a port on your router.

## 1. Install

### Linux (systemd)

One command, as root, from the unpacked archive:

```bash
tar -xzf expense-server-<version>-linux-x86_64.tar.gz
cd expense-server-<version>-linux-x86_64
sudo ./expense-server install --dry-run    # preview every step, changes nothing
sudo ./expense-server install
```

`install` copies the binary and `downloads/` to `/opt/expense-server`, creates the
system user `expense` and `/var/lib/expense-server`, writes and starts the
`expense-server` systemd service (listening on `0.0.0.0:8787`, announcing
`chitieu.local`), forwards LAN port 80 to 8787 with an nftables table of its own
(`expense-lan-redirect`; skipped with a warning when something else already serves
port 80 on the LAN, while a proxy on `127.0.0.1:80` keeps working), opens ufw or
firewalld when one is active, and asks for the first administrator when there is
none (`--admin <name> --password-stdin` for scripts). It ends with the address:
`http://chitieu.local/`.

Run it again with a newer binary to update: it stops the service, replaces the
binary and keeps the data. `sudo expense-server uninstall` removes the service, the
redirect and the firewall rules and keeps `/var/lib/expense-server`; add `--purge`
to delete the data too.

```bash
systemctl status expense-server
journalctl -u expense-server -f      # "… đang chạy tại http://0.0.0.0:8787"
```

By hand instead: unpack into `/opt/expense-server`, create the `expense` system
user and `/var/lib/expense-server` owned by it, copy `deploy/expense-server.service`
to `/etc/systemd/system/`, then
`sudo systemctl daemon-reload && sudo systemctl enable --now expense-server`.

### Windows

Unzip `expense-server-<version>-windows-x86_64.zip`, open PowerShell **as
Administrator** in that folder, and run:

```powershell
.\expense-server.exe install --dry-run    # preview every step, changes nothing
.\expense-server.exe install
```

`install` copies the binary and `downloads\` to
`C:\Program Files\Expense Tracker Server`, keeps the data in
`C:\ProgramData\expense-server`, registers the Scheduled Task *Expense Tracker
Server* that runs the server as SYSTEM at boot (no time limit, restarted if it
fails), forwards port 80 to 8787 with `netsh interface portproxy` (skipped with a
warning when another program uses port 80), adds inbound Windows Firewall rules
(TCP 80 and 8787, UDP 5353), and asks for the first administrator when there is
none. Re-run it to update; `.\expense-server.exe uninstall` removes the task, the
forward and the rules and keeps the data (`--purge` deletes it). Run `uninstall`
from the unzipped folder rather than the installed one, so it can delete its own
folder.

To just try it without installing: `.\expense-server.exe serve`.

## 2. Create the first administrator

Accounts are created only by an administrator; there is no sign-up page. Create
the first one on the server machine. The password is asked twice and never appears
on the command line. Minimum length is 8 characters.

```bash
# Linux
sudo -u expense /opt/expense-server/expense-server create-user bao --admin --data /var/lib/expense-server
# Windows
.\expense-server.exe create-user bao --admin --data C:\expense-server\data
```

After that, the administrator adds accounts in the app (*Cài đặt → Người dùng*) or
with `create-user <name>`. Each account has its own expenses, categories and
settings. `reset-password <name>` sets a new password and signs that account out
everywhere.

Always pass the same `--data` folder as the running server uses. Without `--data`
the server uses `data/` next to its executable.

## 3. Bring over the data of the 0.1.0 desktop app

Version 0.1.0 kept everything in `data.db` next to the installed `.exe` (by default
`%LOCALAPPDATA%\Quản lý chi tiêu\data.db`). Installing 0.2.0 does not touch that file.
Import it once into an account that has no expenses yet:

```bash
expense-server import-db --user bao --data <server data folder> "path/to/data.db"
```

It copies every expense, every category (merged by name with the account's defaults)
and the settings (reminder time, last category used), and reports the counts. The source file is only read.
Running it a second time on the same account is refused, so nothing is doubled.

## 4. Publish it with Cloudflare Tunnel

On the server machine, with [`cloudflared`](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/)
installed and a domain on Cloudflare:

```bash
cloudflared tunnel login
cloudflared tunnel create chitieu                 # prints the tunnel id
cloudflared tunnel route dns chitieu chitieu.example.com
```

Write the config from `deploy/cloudflared-config.example.yml` (tunnel id, credentials
file, hostname), then run the tunnel as a service:

```bash
sudo cloudflared service install                  # Linux
cloudflared service install                       # Windows, elevated
```

Start the server with `--public-url https://chitieu.example.com`. With an `https`
URL the sign-in cookie is marked `Secure`.

> Do not put **Cloudflare Access** in front of the whole hostname: the desktop app
> signs in with the server's own accounts and cannot pass an Access login page. If
> you use Access, exclude `/api/*` and `/downloads/*` from it.

To try a tunnel without a domain, `cloudflared tunnel --url http://127.0.0.1:8787`
prints a temporary `https://….trycloudflare.com` address. Anyone with that address
reaches the sign-in page, so stop it when you are done.

> On a machine that already has `~/.cloudflared/config.yml` (a named tunnel),
> `cloudflared` reads that file even for a quick tunnel. It then joins **the named
> tunnel** with its credentials and sends that tunnel's traffic to `--url`, while the
> trycloudflare address answers 404. Point it at an empty config instead:
>
> ```bash
> # Linux / Git Bash; on PowerShell create the empty file with New-Item
> : > /tmp/empty.yml
> cloudflared tunnel --config /tmp/empty.yml --url http://127.0.0.1:8787
> ```
>
> The log's `Settings:` line must show no `credentials-file`.

## 4b. On the home network: `chitieu.local` instead of an IP

The server listens on every network interface by default (`0.0.0.0:8787`) and
answers mDNS for **`chitieu.local`**, so machines on the same network open
`http://chitieu.local:8787` (browser) or type `chitieu.local:8787` in the desktop
app instead of an IP address that the router may change. Nothing to turn on:

```bash
expense-server serve
# … đang chạy tại http://0.0.0.0:8787
# Trong mạng LAN: http://chitieu.local:8787
```

- `expense-server install` (section 1) also forwards port **80** to 8787 on the LAN,
  so `http://chitieu.local/` works without a port number.
- With `--bind 127.0.0.1:8787` (tunnel only) nothing is announced; the server says
  so at start. One address such as `--bind 192.168.1.5:8787` announces that address
  only; `0.0.0.0` announces every interface, virtual adapters (VMware, WSL, Docker)
  included.
- If the name cannot be announced (UDP 5353 blocked), the server still runs and
  prints a warning; the IP address keeps working.
- Allow **TCP 8787** (and 80 for the redirect) and **UDP 5353** through the
  firewall; `install` does this for ufw, firewalld and Windows Firewall.
- Windows 10+, macOS, iOS and Linux with Avahi/`nss-mdns` resolve `.local` names.
  Many Android browsers do not; they still need the IP address.
- One `chitieu.local` per network: two servers on one LAN would answer for the same
  name.
- This is plain HTTP: the sign-in cookie crosses the LAN unencrypted. Fine on a home
  network you trust; use the tunnel (section 4) for anything else. Both can run at
  once.

## 5. Install the desktop app

Open the server's address in a browser and use *Ứng dụng cho máy tính* on the
sign-in page, or *Cài đặt → Tải ứng dụng* once signed in. The visitor's own platform
is listed first.

On first start the app asks for:

- **Địa chỉ máy chủ**: `https://chitieu.example.com` (`https://` is added when left
  out; `localhost` and IPv4 addresses get `http://`);
- **Tên tài khoản** and **Mật khẩu**.

It remembers the server and the session (in `client.json` in the user's config
folder), so later starts go straight to the calendar. When the session ends
(password changed elsewhere, account reset), the app returns to this screen with
the server address kept.

The desktop app needs the server to save. Without a connection it reports
*Không kết nối được máy chủ <address>* and keeps what you typed.

## 6. Back up and update

- **Back up** the data folder (`server.db` plus its `-wal`/`-shm` files while the
  server runs). The safest copy is taken with the server stopped, or with
  `sqlite3 server.db ".backup backup.db"` while it runs.
- **Update** by stopping the server, replacing `expense-server` (or `.exe`) and the
  `downloads/` folder with the new release's, and starting it again. The data folder
  stays as it is.
- **When a release changes the database** (its changelog says so), the first start
  upgrades `server.db` and first writes a complete copy beside it, named
  `server-v<old schema>-<date>-<time>.bak.db`. If the copy cannot be written, the
  server does not start and the data is left as it was. The copies are never deleted
  for you; they hold everything `server.db` does, so keep them as private.
- **Go back to the older server**: it refuses an upgraded database. Stop the server,
  move `server.db`, `server.db-wal` and `server.db-shm` away, rename the `.bak.db`
  copy to `server.db`, then start the older version. Whatever was recorded after the
  upgrade is only in the files you moved away.

## What the server enforces

- Passwords are stored as argon2id hashes. A session token is random, kept on the
  server only as a SHA-256 digest, and expires after 30 days without use.
- The web app keeps the session in an `HttpOnly; SameSite=Strict` cookie that page
  scripts cannot read; the desktop app sends it as a bearer token.
- Five wrong passwords for one account lock that account's sign-in for a minute.
- One account can never read or change another account's rows; they answer as "not
  found".
- `/downloads/<file>` serves only plain files directly inside the downloads folder.
- Every response carries a same-origin Content-Security-Policy, `nosniff`,
  `X-Frame-Options: DENY` and a same-origin referrer policy.
