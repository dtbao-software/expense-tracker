#!/usr/bin/env python3
"""Run the app in dev mode (Vite + Electron), with the switches this app needs to test.

    python docs/scripts/build-run-dev.py                  # normal dev run
    python docs/scripts/build-run-dev.py --reset-db        # start from an empty database
    python docs/scripts/build-run-dev.py --autostart       # start hidden in the tray,
                                                          # the way a Windows login does
    python docs/scripts/build-run-dev.py --remind-now      # reminder due immediately
    python docs/scripts/build-run-dev.py --cdp             # expose DevTools on :9222

--remind-now sets the reminder to 00:01 and clears today's entries, so the
"nothing logged today and the time has passed" path fires within 30 seconds.
Combine it with --autostart to reproduce the real login case.

The script starts Vite itself, waits for the port, then launches Electron against
it. Ctrl+C stops the run; the Vite child process goes with it.
"""

from __future__ import annotations

import argparse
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
# electron/main.js writes here whenever the app is not packaged.
DEV_DB = ROOT / "dev-data.db"
VITE_CONFIG = ROOT / "vite.config.ts"
DEFAULT_CDP_PORT = 9222
VITE_STARTUP_TIMEOUT = 60.0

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


def port_in_use(port: int) -> bool:
    """Vite binds localhost as [::1], so an IPv4-only probe reports a busy port free
    and lets the run die on EADDRINUSE instead. Try every address localhost resolves to."""
    for family, socktype, proto, _canon, sockaddr in socket.getaddrinfo(
        "localhost", port, type=socket.SOCK_STREAM
    ):
        with socket.socket(family, socktype, proto) as s:
            s.settimeout(0.4)
            if s.connect_ex(sockaddr) == 0:
                return True
    return False


def reset_db() -> None:
    if DEV_DB.exists():
        DEV_DB.unlink()
        print(f"[ok] removed {DEV_DB}")
    else:
        print("[ok] no dev database to remove")


def make_reminder_due() -> None:
    """Set the reminder in the past and clear today, so it is due on the next tick."""
    if not DEV_DB.exists():
        print("[!] no dev database yet - run once, then use --remind-now")
        return
    conn = sqlite3.connect(DEV_DB)
    today = date.today().isoformat()
    conn.execute("INSERT INTO settings(key, value) VALUES('reminder_time','00:01') "
                 "ON CONFLICT(key) DO UPDATE SET value = excluded.value")
    conn.execute("INSERT INTO settings(key, value) VALUES('reminder_enabled','1') "
                 "ON CONFLICT(key) DO UPDATE SET value = excluded.value")
    conn.execute("DELETE FROM settings WHERE key = 'reminder_last_fired'")
    removed = conn.execute("DELETE FROM expenses WHERE spent_on = ?", (today,)).rowcount
    conn.commit()
    conn.close()
    print(f"[ok] reminder set to 00:01, cleared {removed} entr{'y' if removed == 1 else 'ies'} for {today}")


def wait_for_vite(vite: subprocess.Popen, port: int) -> None:
    deadline = time.monotonic() + VITE_STARTUP_TIMEOUT
    while time.monotonic() < deadline:
        if vite.poll() is not None:
            fail(f"Vite exited with code {vite.returncode} before serving port {port}")
        if port_in_use(port):
            return
        time.sleep(0.25)
    vite.terminate()
    fail(f"Vite did not open port {port} within {VITE_STARTUP_TIMEOUT:.0f}s")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--reset-db", action="store_true", help="delete the dev database first")
    parser.add_argument("--autostart", action="store_true", help="pass --autostart: start hidden in the tray")
    parser.add_argument("--remind-now", action="store_true",
                        help="make the reminder due immediately (needs an existing dev database)")
    parser.add_argument("--cdp", nargs="?", const=DEFAULT_CDP_PORT, type=int, metavar="PORT",
                        help=f"expose Chromium DevTools (default {DEFAULT_CDP_PORT})")
    args = parser.parse_args()

    if args.reset_db and args.remind_now:
        fail("--reset-db and --remind-now cannot be combined: the reminder settings live in "
             "the database that --reset-db deletes. Run --reset-db once, then --remind-now.")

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

    electron = ROOT / "node_modules" / ".bin" / "electron.cmd"
    if not electron.exists():
        fail(f"{electron} is missing - run 'pnpm install' first")

    cmd = [str(electron), "."]
    if args.cdp:
        cmd.append(f"--remote-debugging-port={args.cdp}")
        print(f"[ok] DevTools will listen on http://127.0.0.1:{args.cdp}/json")
    if args.autostart:
        cmd.append("--autostart")
        print("[ok] starting hidden in the tray (--autostart)")

    print(f"\n=== dev run on port {port} ===", flush=True)
    vite = subprocess.Popen([pnpm, "dev"], cwd=ROOT)
    try:
        wait_for_vite(vite, port)
        print(f"[ok] Vite is serving on {port}\n$ {' '.join(cmd)}\n", flush=True)
        code = subprocess.run(cmd, cwd=ROOT, env=os.environ.copy()).returncode
    except KeyboardInterrupt:
        print("\n[ok] stopped")
        code = 130
    finally:
        vite.terminate()
        try:
            vite.wait(timeout=5)
        except subprocess.TimeoutExpired:
            vite.kill()
    sys.exit(code)


if __name__ == "__main__":
    main()
