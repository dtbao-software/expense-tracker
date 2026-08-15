"""Set the release version from its single source of truth.

    python docs/scripts/bump-version.py 0.2.0

`src-tauri/Cargo.toml` owns the version. Neither tauri.conf.json nor package.json
carries one: Tauri falls back to the Cargo package version, and the npm package is
private so npm never needs it. This script writes Cargo.toml and every place that
merely *displays* the version, so those can never drift.

It deliberately does not commit and does not tag. It prints the two commands to run
next. A script that edits files can be reviewed with `git diff`; a script that
pushes a tag cannot be taken back.
"""

from __future__ import annotations

import argparse
import datetime as dt
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CARGO = ROOT / "src-tauri" / "Cargo.toml"
LOCK = ROOT / "src-tauri" / "Cargo.lock"
README = ROOT / "README.md"
CHANGELOG = ROOT / "CHANGELOG.md"

SEMVER = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
# Only the version line inside [package]; a dependency's version must not match.
CARGO_VERSION = re.compile(r'(?m)^(version\s*=\s*")([^"]+)(")')
BADGE = re.compile(r"(badge/version-)([0-9]+\.[0-9]+\.[0-9]+)(-)")
UNRELEASED = re.compile(r"(?m)^## \[Unreleased\]\s*$")


def fail(message: str) -> None:
    print(f"[x] {message}", file=sys.stderr)
    sys.exit(1)


def parse(version: str) -> tuple[int, int, int]:
    m = SEMVER.match(version)
    if not m:
        fail(f"not a semver version: {version!r} (expected X.Y.Z)")
    return tuple(int(g) for g in m.groups())  # type: ignore[return-value]


def current_version() -> str:
    text = CARGO.read_text(encoding="utf-8")
    package = text.split("[package]", 1)[-1].split("\n[", 1)[0]
    m = CARGO_VERSION.search(package)
    if not m:
        fail(f"no version found in the [package] section of {CARGO}")
    return m.group(2)


def write_cargo(new: str) -> None:
    text = CARGO.read_text(encoding="utf-8")
    head, sep, rest = text.partition("[package]")
    if not sep:
        fail(f"no [package] section in {CARGO}")
    body, sep2, tail = rest.partition("\n[")
    body, count = CARGO_VERSION.subn(rf'\g<1>{new}\g<3>', body, count=1)
    if count != 1:
        fail(f"could not rewrite the version line in {CARGO}")
    CARGO.write_text(head + sep + body + sep2 + tail, encoding="utf-8")
    print(f"[+] {CARGO.relative_to(ROOT)} -> {new}")


def refresh_lock(new: str) -> None:
    """Cargo.lock records the package's own version; a stale lock fails
    `cargo build --locked`. Patched in place rather than by shelling out to cargo,
    which needs the network to re-resolve and would fail offline."""
    if not LOCK.exists():
        return
    text = LOCK.read_text(encoding="utf-8")
    pattern = re.compile(
        r'(?ms)^(\[\[package\]\]\nname = "quan-ly-chi-tieu"\nversion = ")([^"]+)(")'
    )
    text, count = pattern.subn(rf"\g<1>{new}\g<3>", text, count=1)
    if count != 1:
        print("[!] no quan-ly-chi-tieu entry in Cargo.lock - refresh it yourself")
        return
    LOCK.write_text(text, encoding="utf-8")
    print(f"[+] {LOCK.name} -> {new}")


def write_badge(new: str) -> None:
    if not README.exists():
        return
    text = README.read_text(encoding="utf-8")
    text, count = BADGE.subn(rf"\g<1>{new}\g<3>", text)
    if count:
        README.write_text(text, encoding="utf-8")
        print(f"[+] {README.name} badge -> {new}")
    else:
        print(f"[!] no version badge found in {README.name}")


def write_changelog(new: str) -> None:
    if not CHANGELOG.exists():
        print(f"[!] {CHANGELOG.name} missing - skipped")
        return
    text = CHANGELOG.read_text(encoding="utf-8")
    if re.search(rf"(?m)^## \[{re.escape(new)}\]", text):
        fail(f"{CHANGELOG.name} already has a section for {new}")
    if not UNRELEASED.search(text):
        fail(f"no '## [Unreleased]' heading in {CHANGELOG.name}")
    today = dt.date.today().isoformat()
    text = UNRELEASED.sub(f"## [Unreleased]\n\n## [{new}] - {today}\n", text, count=1)
    CHANGELOG.write_text(text, encoding="utf-8")
    print(f"[+] {CHANGELOG.name} -> released {new} on {today}")


def main() -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("version", help="the new version, X.Y.Z")
    parser.add_argument(
        "--allow-same",
        action="store_true",
        help="accept the version already in Cargo.toml (marking a release without a bump)",
    )
    args = parser.parse_args()

    new = args.version.lstrip("v")
    parse(new)
    old = current_version()

    if parse(new) < parse(old):
        fail(f"refusing to go backwards: {old} -> {new}")
    if new == old and not args.allow_same:
        fail(f"already at {old}; pass --allow-same to release it as is")

    write_cargo(new)
    refresh_lock(new)
    write_badge(new)
    write_changelog(new)

    print("\nNothing was committed and no tag was created. Next:")
    print(f"    git commit -am 'chore(release): v{new}'")
    print(f"    git tag v{new} && git push origin v{new}")
    print("The tag push is what builds and publishes the installer.")


if __name__ == "__main__":
    main()
