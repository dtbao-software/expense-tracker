"""Set the release version from its single source of truth.

    python docs/scripts/bump-version.py 0.2.0

`package.json` owns the version: electron-builder reads it for the installer name,
the product metadata and the exe resource, so nothing else needs to carry one. This
script writes package.json and every place that merely *displays* the version, so
those can never drift.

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
PACKAGE = ROOT / "package.json"
README = ROOT / "README.md"
CHANGELOG = ROOT / "CHANGELOG.md"

SEMVER = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
# The manifest's own "version" key. Dependency entries are "<name>": "^x.y.z", so
# they never match this.
PACKAGE_VERSION = re.compile(r'(?m)^(\s*"version"\s*:\s*")([^"]+)(")')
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
    m = PACKAGE_VERSION.search(PACKAGE.read_text(encoding="utf-8"))
    if not m:
        fail(f'no "version" key found in {PACKAGE}')
    return m.group(2)


def write_package(new: str) -> None:
    """Patched with a regex rather than json.dump, which would reformat and reorder
    the whole manifest for a three-character change."""
    text = PACKAGE.read_text(encoding="utf-8")
    text, count = PACKAGE_VERSION.subn(rf"\g<1>{new}\g<3>", text, count=1)
    if count != 1:
        fail(f"could not rewrite the version line in {PACKAGE}")
    PACKAGE.write_text(text, encoding="utf-8")
    print(f"[+] {PACKAGE.name} -> {new}")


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
        help="accept the version already in package.json (marking a release without a bump)",
    )
    args = parser.parse_args()

    new = args.version.lstrip("v")
    parse(new)
    old = current_version()

    if parse(new) < parse(old):
        fail(f"refusing to go backwards: {old} -> {new}")
    if new == old and not args.allow_same:
        fail(f"already at {old}; pass --allow-same to release it as is")

    write_package(new)
    write_badge(new)
    write_changelog(new)

    print("\nNothing was committed and no tag was created. Next:")
    print(f"    git commit -am 'chore(release): v{new}'")
    print(f"    git tag v{new} && git push origin v{new}")
    print("The tag push is what builds and publishes the installer.")


if __name__ == "__main__":
    main()
