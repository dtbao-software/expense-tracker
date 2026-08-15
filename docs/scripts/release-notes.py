"""Print one version's section of CHANGELOG.md, for use as GitHub Release notes.

    python docs/scripts/release-notes.py 0.2.0

Reads the section between `## [<version>]` and the next `## ` heading. Exits
non-zero when that section does not exist, so a release cannot be published with
empty notes because someone forgot to run bump-version.py.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

CHANGELOG = Path(__file__).resolve().parents[2] / "CHANGELOG.md"


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: release-notes.py <version>")
    version = sys.argv[1].lstrip("v")

    text = CHANGELOG.read_text(encoding="utf-8")
    pattern = rf"(?ms)^## \[{re.escape(version)}\].*?$(.*?)(?=^## |\Z)"
    match = re.search(pattern, text)
    if not match:
        sys.exit(f"no '## [{version}]' section in {CHANGELOG.name}")

    body = match.group(1).strip()
    if not body:
        sys.exit(f"the '## [{version}]' section in {CHANGELOG.name} is empty")

    sys.stdout.write(body + "\n")


if __name__ == "__main__":
    main()
