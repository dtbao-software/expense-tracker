#!/usr/bin/env python3
"""Build the Windows release: tests, the desktop installer, then the server package.

Run from anywhere; the repository root is derived from this file's location.

    python docs/scripts/build-release.py             # test + installer + server zip
    python docs/scripts/build-release.py --skip-tests
    python docs/scripts/build-release.py --skip-server
    python docs/scripts/build-release.py --open      # reveal the output when done

Outputs:
  target/release/bundle/nsis/expense-tracker_<v>_x64-setup.exe
  target/release/package/expense-server-<v>-windows-x86_64.zip
      expense-server.exe, downloads/ (the installer above), deploy/, README-server.md

Tauri names the installer after productName ("Expense Tracker_<v>_x64-setup.exe");
it is renamed without the space, as the release workflow does, so GitHub and URLs
keep the name intact.

The Linux app and the Linux server are built only by the release workflow on a tag.

Exit code is non-zero on the first failing step, so it is safe to chain in CI.
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# The Cargo workspace builds into the root target/, so Tauri bundles land there too.
NSIS_DIR = ROOT / "target" / "release" / "bundle" / "nsis"
PACKAGE_DIR = ROOT / "target" / "release" / "package"
APP_PROCESS = "expense-tracker.exe"
PRODUCT_PREFIX = "Expense Tracker_"
FILE_PREFIX = "expense-tracker_"
SERVER_PROCESS = "expense-server.exe"
WORKSPACE_VERSION = re.compile(r'(?ms)^\[workspace\.package\][ \t]*$.*?^version\s*=\s*"([^"]+)"')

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


def is_running(process: str) -> bool:
    """A running copy holds its own .exe and makes the link step fail with a bare
    LNK1104, which is a confusing way to learn the program is open."""
    try:
        out = subprocess.run(
            ["tasklist", "/FI", f"IMAGENAME eq {process}"],
            capture_output=True,
            text=True,
            check=False,
        ).stdout
    except FileNotFoundError:
        return False
    return process.lower() in out.lower()


def workspace_version() -> str:
    """[workspace.package] version of the root Cargo.toml: the release version."""
    m = WORKSPACE_VERSION.search((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    if not m:
        fail("no version in [workspace.package] of Cargo.toml")
    return m.group(1)


def package_server(setup: Path) -> Path:
    """Build the release server (it embeds dist/, built earlier) and zip it with the
    installer in downloads/, so a fresh server offers the app from its first start."""
    run("server build", [tool("cargo"), "build", "--release", "-p", "expense-server"])
    name = f"expense-server-{workspace_version()}-windows-x86_64"
    stage = PACKAGE_DIR / name
    if stage.exists():
        shutil.rmtree(stage)
    (stage / "downloads").mkdir(parents=True)
    shutil.copy2(ROOT / "target" / "release" / SERVER_PROCESS, stage)
    shutil.copy2(setup, stage / "downloads")
    deploy = ROOT / "deploy"
    if deploy.is_dir():
        shutil.copytree(deploy, stage / "deploy")
    guide = ROOT / "docs" / "deploy" / "server.md"
    if guide.exists():
        shutil.copy2(guide, stage / "README-server.md")
    archive = Path(
        shutil.make_archive(str(PACKAGE_DIR / name), "zip", root_dir=PACKAGE_DIR, base_dir=name)
    )
    return archive


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--skip-tests", action="store_true", help="skip cargo test and pnpm test")
    parser.add_argument("--skip-server", action="store_true", help="build the installer only")
    parser.add_argument("--open", action="store_true", help="reveal the output in Explorer")
    args = parser.parse_args()

    if is_running(APP_PROCESS):
        fail(f"{APP_PROCESS} is still running - close it (tray menu > Thoát) before building")
    if not args.skip_server and is_running(SERVER_PROCESS):
        fail(f"{SERVER_PROCESS} is running - stop it before building the server package")

    before = {p.name: p.stat().st_mtime for p in NSIS_DIR.glob("*-setup.exe")} if NSIS_DIR.is_dir() else {}

    pnpm = tool("pnpm")
    if not (ROOT / "node_modules").is_dir():
        run("install dependencies", [pnpm, "install"])

    # The frontend first: the server tests serve the embedded web app.
    run("frontend build", [pnpm, "build"])
    if not args.skip_tests:
        run("cargo test", [tool("cargo"), "test", "--workspace"])
        run("frontend unit tests", [pnpm, "test"])

    run("tauri build (NSIS installer)", [pnpm, "tauri", "build"])

    for built in NSIS_DIR.glob(f"{PRODUCT_PREFIX}*-setup.exe"):
        renamed = built.with_name(FILE_PREFIX + built.name[len(PRODUCT_PREFIX):])
        built.replace(renamed)
    setups = sorted(NSIS_DIR.glob("*-setup.exe"), key=lambda p: p.stat().st_mtime, reverse=True)
    if not setups:
        fail(f"no *-setup.exe produced in {NSIS_DIR}")

    setup = setups[0]
    fresh = before.get(setup.name) != setup.stat().st_mtime
    archive = None if args.skip_server else package_server(setup)

    print("\n=== done ===")
    print(f"installer : {setup}")
    print(f"size      : {setup.stat().st_size / 1024 / 1024:.1f} MB")
    print(f"rebuilt   : {'yes' if fresh else 'no (timestamp unchanged)'}")
    if archive is not None:
        print(f"server    : {archive}")
        print(f"size      : {archive.stat().st_size / 1024 / 1024:.1f} MB")
    print("\nPer-user install: no administrator prompt. The app keeps no data of its own;")
    print("it signs in to a server.")

    if args.open:
        subprocess.run(["explorer.exe", f"/select,{archive or setup}"], check=False)


if __name__ == "__main__":
    main()
