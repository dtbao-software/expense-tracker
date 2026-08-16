#!/usr/bin/env python3
"""Build the Windows release: unit tests, frontend bundle, then the NSIS installer.

Run from anywhere; the repository root is derived from this file's location.

    python docs/scripts/build-release.py             # test + build + installer
    python docs/scripts/build-release.py --skip-tests
    python docs/scripts/build-release.py --open      # reveal the setup file when done

Exit code is non-zero on the first failing step, so it is safe to chain in CI.
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT_DIR = ROOT / "release"
APP_PROCESS = "expense-tracker.exe"

# The Windows console defaults to a legacy code page, which mangles the Vietnamese
# labels quoted in the messages below.
for stream in (sys.stdout, sys.stderr):
    stream.reconfigure(encoding="utf-8", errors="replace")


def fail(message: str) -> None:
    print(f"\n[x] {message}", file=sys.stderr)
    sys.exit(1)


def tool(name: str) -> str:
    """Resolve an executable, so pnpm.cmd is found without shell=True."""
    path = shutil.which(name)
    if path is None:
        fail(f"'{name}' not found in PATH")
    return path


def run(label: str, args: list[str]) -> None:
    print(f"\n=== {label} ===\n$ {' '.join(args)}", flush=True)
    started = time.monotonic()
    result = subprocess.run(args, cwd=ROOT)
    if result.returncode != 0:
        fail(f"{label} failed with exit code {result.returncode}")
    print(f"[ok] {label} in {time.monotonic() - started:.1f}s")


def app_is_running() -> bool:
    """A running copy of the app holds its own .exe inside release\\win-unpacked,
    which makes electron-builder fail on a locked file mid-package."""
    try:
        out = subprocess.run(
            ["tasklist", "/FI", f"IMAGENAME eq {APP_PROCESS}"],
            capture_output=True,
            text=True,
            check=False,
        ).stdout
    except FileNotFoundError:
        return False
    return APP_PROCESS.lower() in out.lower()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--skip-tests", action="store_true", help="skip the node test run")
    parser.add_argument("--open", action="store_true", help="reveal the setup file in Explorer")
    args = parser.parse_args()

    if app_is_running():
        fail(f"{APP_PROCESS} is still running - close it (tray menu > Thoát) before building")

    before = {p.name: p.stat().st_mtime for p in OUT_DIR.glob("*-setup.exe")} if OUT_DIR.is_dir() else {}

    pnpm = tool("pnpm")
    if not (ROOT / "node_modules").is_dir():
        run("install dependencies", [pnpm, "install"])

    if not args.skip_tests:
        run("unit tests", [pnpm, "test"])

    run("frontend build", [pnpm, "build"])
    run("electron-builder (NSIS installer)", [pnpm, "exec", "electron-builder", "--win"])

    setups = sorted(OUT_DIR.glob("*-setup.exe"), key=lambda p: p.stat().st_mtime, reverse=True)
    if not setups:
        fail(f"no *-setup.exe produced in {OUT_DIR}")

    setup = setups[0]
    fresh = before.get(setup.name) != setup.stat().st_mtime
    print("\n=== done ===")
    print(f"installer : {setup}")
    print(f"size      : {setup.stat().st_size / 1024 / 1024:.1f} MB")
    print(f"rebuilt   : {'yes' if fresh else 'no (timestamp unchanged)'}")
    print("\nPer-user install: no administrator prompt, and the setup lets you pick the")
    print("install folder. The data file data.db is created next to the installed .exe.")

    if args.open:
        subprocess.run(["explorer.exe", f"/select,{setup}"], check=False)


if __name__ == "__main__":
    main()
