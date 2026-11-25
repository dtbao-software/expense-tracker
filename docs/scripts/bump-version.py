"""Set the release version from its single source of truth.

    python docs/scripts/bump-version.py 0.2.0

The root `Cargo.toml` owns the version, in `[workspace.package]`; every workspace
member (the desktop app, the core, the server) inherits it with
`version.workspace = true`. Neither tauri.conf.json nor package.json carries one:
Tauri falls back to the Cargo package version, and the npm package is private so npm
never needs it. This script writes Cargo.toml and every place that merely
*displays* the version, so those can never drift.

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
CARGO = ROOT / "Cargo.toml"
LOCK = ROOT / "Cargo.lock"
SECTION = "[workspace.package]"
SECTION_HEADER = re.compile(r"(?m)^\[workspace\.package\][ \t]*$")
# Workspace members whose own version the lock records; absent ones are skipped.
MEMBERS = ("quan-ly-chi-tieu", "expense-core", "expense-server")
README = ROOT / "README.md"
CHANGELOG = ROOT / "CHANGELOG.md"

SEMVER = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
# Only the version line inside [workspace.package]; a dependency's must not match.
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


def split_section(text: str) -> tuple[str, str, str]:
    """(before, section body, after) around the [workspace.package] table.

    Matched as a header line, so a comment that merely mentions the table name
    cannot be mistaken for it."""
    m = SECTION_HEADER.search(text)
    if not m:
        fail(f"no {SECTION} section in {CARGO}")
    body, sep, tail = text[m.end():].partition("\n[")
    return text[: m.end()], body, sep + tail


def current_version() -> str:
    _, body, _ = split_section(CARGO.read_text(encoding="utf-8"))
    m = CARGO_VERSION.search(body)
    if not m:
        fail(f"no version found in the {SECTION} section of {CARGO}")
    return m.group(2)


def write_cargo(new: str) -> None:
    head, body, tail = split_section(CARGO.read_text(encoding="utf-8"))
    body, count = CARGO_VERSION.subn(rf'\g<1>{new}\g<3>', body, count=1)
    if count != 1:
        fail(f"could not rewrite the version line in {CARGO}")
    CARGO.write_text(head + body + tail, encoding="utf-8")
    print(f"[+] {CARGO.relative_to(ROOT)} -> {new}")


def refresh_lock(new: str) -> None:
    """Cargo.lock records each member's own version; a stale lock fails
    `cargo build --locked`. Patched in place rather than by shelling out to cargo,
    which needs the network to re-resolve and would fail offline."""
    if not LOCK.exists():
        return
    text = LOCK.read_text(encoding="utf-8")
    patched = []
    for name in MEMBERS:
        pattern = re.compile(
            rf'(?ms)^(\[\[package\]\]\nname = "{re.escape(name)}"\nversion = ")([^"]+)(")'
        )
        text, count = pattern.subn(rf"\g<1>{new}\g<3>", text, count=1)
        if count:
            patched.append(name)
    if not patched:
        print("[!] no workspace member found in Cargo.lock - refresh it yourself")
        return
    LOCK.write_text(text, encoding="utf-8")
    print(f"[+] {LOCK.name} -> {new} ({', '.join(patched)})")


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
        help="accept the version already in the root Cargo.toml (a release without a bump)",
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
