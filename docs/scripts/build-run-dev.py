#!/usr/bin/env python3
"""Run the desktop app in dev mode (Vite + Tauri) against a local dev server.

    python docs/scripts/build-run-dev.py                  # normal dev run
    python docs/scripts/build-run-dev.py --reset-db        # start the dev server empty
    python docs/scripts/build-run-dev.py --autostart       # start hidden in the tray,
                                                          # the way a Windows login does
    python docs/scripts/build-run-dev.py --remind-now      # reminder due immediately
    python docs/scripts/build-run-dev.py --cdp             # expose DevTools on :9222
    python docs/scripts/build-run-dev.py --no-server       # use a server you run yourself

The app keeps no data of its own: it signs in to a server. Unless --no-server is
given or something already listens on 127.0.0.1:8787, this script starts
`expense-server serve` from the workspace with its data in target/dev-server/, and
creates the admin account `dev` / `dev-password` on first run. In the app, connect
to http://127.0.0.1:8787 with that account.

--remind-now sets every dev account's reminder to 00:01, clears today's entries and
this machine's "already reminded today" marker, so the "nothing logged today and the
time has passed" path fires within 30 seconds of signing in. Combine it with
--autostart to reproduce the real login case.

Ctrl+C stops the run; the Vite child and the dev server go with it.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import socket
import sqlite3
import subprocess
import sys
import time
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VITE_CONFIG = ROOT / "vite.config.ts"
TAURI_CONFIG = ROOT / "src-tauri" / "tauri.conf.json"
DEFAULT_CDP_PORT = 9222

# The dev server's own folders, inside the Cargo workspace's target/.
DEV_SERVER_DIR = ROOT / "target" / "dev-server"
DEV_DATA = DEV_SERVER_DIR / "data"
DEV_DB = DEV_DATA / "server.db"
DEV_DOWNLOADS = DEV_SERVER_DIR / "downloads"
SERVER_ADDR = ("127.0.0.1", 8787)
DEV_USER = "dev"
DEV_PASSWORD = "dev-password"

# The Windows console defaults to a legacy code page, which mangles Vietnamese output.
for stream in (sys.stdout, sys.stderr):
    stream.reconfigure(encoding="utf-8", errors="replace")


def fail(message: str) -> None:
    print(f"\n[x] {message}", file=sys.stderr)
    sys.exit(1)


def tool(name: str) -> str:
    path = shutil.which(name)
    if path is None:
        fail(f"'{name}' not found in PATH")
    return path


def dev_port() -> int:
    """Read the port out of vite.config.ts so this script cannot drift from it."""
    match = re.search(r"port:\s*(\d+)", VITE_CONFIG.read_text(encoding="utf-8"))
    return int(match.group(1)) if match else 1430


def port_in_use(port: int, host: str = "localhost") -> bool:
    """Vite binds localhost as [::1], so an IPv4-only probe reports a busy port free
    and lets the run die on EADDRINUSE instead. Try every address the host resolves to."""
    for family, socktype, proto, _canon, sockaddr in socket.getaddrinfo(
        host, port, type=socket.SOCK_STREAM
    ):
        with socket.socket(family, socktype, proto) as s:
            s.settimeout(0.4)
            if s.connect_ex(sockaddr) == 0:
                return True
    return False


def client_config_path() -> Path:
    """Where the desktop app keeps client.json: Tauri's app_config_dir()."""
    identifier = json.loads(TAURI_CONFIG.read_text(encoding="utf-8"))["identifier"]
    if sys.platform == "win32":
        base = Path(os.environ["APPDATA"])
    elif sys.platform == "darwin":
        base = Path.home() / "Library" / "Application Support"
    else:
        base = Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config"))
    return base / identifier / "client.json"


def reset_db() -> None:
    if DEV_DATA.exists():
        shutil.rmtree(DEV_DATA)
        print(f"[ok] removed {DEV_DATA}")
    else:
        print("[ok] no dev server data to remove")


def make_reminder_due() -> None:
    """Set every dev account's reminder in the past, clear today's entries and this
    machine's "already reminded" marker, so the reminder is due on the next tick."""
    if not DEV_DB.exists():
        print("[!] no dev server database yet - run once, then use --remind-now")
        return
    conn = sqlite3.connect(DEV_DB)
    today = date.today().isoformat()
    for key, value in (("reminder_time", "00:01"), ("reminder_enabled", "1")):
        conn.execute(
            "INSERT INTO settings(user_id, key, value) SELECT id, ?, ? FROM users "
            "WHERE true ON CONFLICT(user_id, key) DO UPDATE SET value = excluded.value",
            (key, value),
        )
    removed = conn.execute("DELETE FROM expenses WHERE spent_on = ?", (today,)).rowcount
    conn.commit()
    conn.close()
    print(f"[ok] reminder set to 00:01, cleared {removed} entr{'y' if removed == 1 else 'ies'} for {today}")

    config = client_config_path()
    if config.exists():
        data = json.loads(config.read_text(encoding="utf-8"))
        data["reminderLastFired"] = ""
        config.write_text(json.dumps(data, indent=2), encoding="utf-8")
        print(f"[ok] cleared the reminder marker in {config}")


def start_dev_server() -> subprocess.Popen | None:
    """Start `expense-server serve` on the dev data, creating the dev admin first."""
    if port_in_use(SERVER_ADDR[1], SERVER_ADDR[0]):
        print(f"[ok] a server already listens on {SERVER_ADDR[0]}:{SERVER_ADDR[1]} - using it")
        return None
    cargo = tool("cargo")
    print("=== build dev server ===", flush=True)
    subprocess.run([cargo, "build", "-p", "expense-server"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "debug" / ("expense-server.exe" if sys.platform == "win32" else "expense-server")
    DEV_DOWNLOADS.mkdir(parents=True, exist_ok=True)

    if not DEV_DB.exists():
        subprocess.run(
            [str(exe), "create-user", DEV_USER, "--admin", "--password-stdin", "--data", str(DEV_DATA)],
            input=DEV_PASSWORD + "\n", text=True, cwd=ROOT, check=True,
        )
        print(f"[ok] dev account: {DEV_USER} / {DEV_PASSWORD}")

    server = subprocess.Popen(
        # Loopback on purpose: `serve` defaults to the LAN and announces chitieu.local,
        # which would compete with the real server on the same network.
        [str(exe), "serve", "--bind", f"{SERVER_ADDR[0]}:{SERVER_ADDR[1]}",
         "--data", str(DEV_DATA), "--downloads", str(DEV_DOWNLOADS)],
        cwd=ROOT,
    )
    for _ in range(50):
        if port_in_use(SERVER_ADDR[1], SERVER_ADDR[0]):
            break
        if server.poll() is not None:
            fail("the dev server exited during start-up")
        time.sleep(0.1)
    print(f"[ok] dev server on http://{SERVER_ADDR[0]}:{SERVER_ADDR[1]} (pid {server.pid})")
    return server


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--reset-db", action="store_true", help="delete the dev server's data first")
    parser.add_argument("--autostart", action="store_true", help="pass --autostart: start hidden in the tray")
    parser.add_argument("--remind-now", action="store_true",
                        help="make the reminder due immediately (needs an existing dev server database)")
    parser.add_argument("--cdp", nargs="?", const=DEFAULT_CDP_PORT, type=int, metavar="PORT",
                        help=f"expose WebView2 DevTools (default {DEFAULT_CDP_PORT})")
    parser.add_argument("--no-server", action="store_true", help="do not start the local dev server")
    args = parser.parse_args()

    if args.reset_db and args.remind_now:
        fail("--reset-db and --remind-now cannot be combined: the reminder settings live in "
             "the database that --reset-db deletes. Run --reset-db once, then --remind-now.")
    if args.no_server and (args.reset_db or args.remind_now):
        fail("--reset-db and --remind-now act on the dev server's data; drop --no-server.")

    port = dev_port()
    if port_in_use(port):
        fail(f"port {port} is already in use - another dev server is running "
             f"(strictPort is on, so Vite will not fall back)")

    pnpm = tool("pnpm")
    if not (ROOT / "node_modules").is_dir():
        print("=== install dependencies ===", flush=True)
        subprocess.run([pnpm, "install"], cwd=ROOT, check=True)

    if args.reset_db:
        reset_db()
    if args.remind_now:
        make_reminder_due()

    server = None if args.no_server else start_dev_server()

    env = os.environ.copy()
    if args.cdp:
        env["WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"] = f"--remote-debugging-port={args.cdp}"
        print(f"[ok] DevTools will listen on http://127.0.0.1:{args.cdp}/json")

    # `tauri dev` eats the first `--` for cargo, so app arguments need a second one.
    cmd = [pnpm, "tauri", "dev"]
    if args.autostart:
        cmd += ["--", "--", "--autostart"]
        print("[ok] starting hidden in the tray (--autostart)")

    print(f"\n=== dev run on port {port} ===\n$ {' '.join(cmd)}\n", flush=True)
    code = 0
    try:
        code = subprocess.run(cmd, cwd=ROOT, env=env).returncode
    except KeyboardInterrupt:
        print("\n[ok] stopped")
        code = 130
    finally:
        if server is not None and server.poll() is None:
            server.terminate()
            print("[ok] dev server stopped")
    sys.exit(code)


if __name__ == "__main__":
    main()
