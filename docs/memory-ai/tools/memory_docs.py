#!/usr/bin/env python3
"""
memory_docs.py - manage a project's AI memory bank + reproduction spec.

A superset knowledge base: it both (a) describes what the code does completely
enough that another agent can understand and rebuild an equivalent system, and
(b) holds the project's durable conventions and the transient "where the work is
now" state. Docs hold prose, tables, and signatures-as-text - never pasted
source code.

Categories:
    architecture  module/file layout, layering, dependencies, build + config + env
    data          data model, schema, state, message/file formats, invariants
    interface     public contracts: API, CLI, function signatures, events, config keys
    behavior      what each unit must do: logic, algorithms, control/data flow, edge cases
    rule          conventions, procedures, how-to ("how we do X") - not code description
The first four are the reproduction order (rebuild bottom-up); `rule` is the
convention/memory layer read alongside them. Decision records live under adr/.

Two transient state files (progress.md, active-context.md) sit at the bank root:
they hold the current work state, are overwritten as work moves, and are exempt
from the category naming + frontmatter rules.

Every durable statement carries a confidence (reversa-style triage): confirmed
(cited from code, file:line), inferred (deduced from a pattern - verify), or gap
(unresolved, needs a human before rebuild).

Subcommands:
    init      Create docs/memory-ai/ with the category folders, overview.md, and
              the two state files, then regenerate the map.
    overview  Rescan the category folders and rewrite the map table inside the
              BEGIN:MAP / END:MAP markers of overview.md.
    digest    Export active durable docs + state to memory.md (opt-in full read).
    search/get/timeline/context  Retrieve selected memory with bounded startup context.
    checkpoint  Archive immutable session outcomes and observations from JSON.
    sync-status/sync-mark  Inspect Git changes and mark a fully reviewed snapshot.
    validate  Check every durable doc against the naming + frontmatter rules,
              link targets, map sync, order collisions, and state files. Exit 1 on FAIL.
    coverage  Traceability check: map each doc's cited `source:` paths against
              the source tree and report source files no doc covers (gaps).
    scan-plan Print a JSON plan of balanced reader slices for `generate` mode.
    diagnose  Print a JSON migration/enrichment report for `improve` mode
              (read-only; also used as the STEP 0 precheck).
    install-tool  Copy this CLI into docs/memory-ai/tools/ so CLAUDE.md can run
              it from the repository on machines without the skill.

Usage:
    python memory_docs.py init      [--root PATH]
    python memory_docs.py overview  [--root PATH]
    python memory_docs.py digest    [--root PATH]
    python memory_docs.py validate  [--root PATH] [--stale-days N] [--max-lines N] [--strict]
    python memory_docs.py coverage  [--root PATH] [--strict]
    python memory_docs.py scan-plan [--root PATH] [--slices N]
    python memory_docs.py diagnose  [--root PATH] [--max-lines N]
    python memory_docs.py install-tool [--root PATH]

--root defaults to the current directory. The bank lives at <root>/docs/memory-ai/.
"""

import argparse
import datetime
import json
import os
import re
import sys
import hashlib
import tempfile
from pathlib import Path

# The first four folders are the reproduction order: scaffold the tree, fix the
# data shapes, pin the contracts, then fill in the behaviour. `rule` is the
# convention layer. overview + digest emit docs in this order.
CATEGORIES = ("architecture", "data", "interface", "behavior", "rule")
# Singleton transient-state files at the bank root (not category docs): they hold
# "where the work is now", overwritten as work moves, and are exempt from the
# category naming + frontmatter rules.
STATE_FILES = ("progress.md", "active-context.md")
MEMORY_DIR = Path("docs") / "memory-ai"

# `install-tool` vendors this CLI into the project so the CLAUDE.md block runs a
# path inside the repository and works on a machine without the skill installed.
# Bump TOOL_REVISION on every change to memory_docs.py or memory_runtime.py: a
# project keeps the highest revision any teammate installed, and a skill carrying
# an older revision never downgrades it.
TOOL_REVISION = 1
TOOL_DIR = MEMORY_DIR / "tools"
TOOL_FILES = ("memory_docs.py", "memory_runtime.py")
TOOL_REVISION_RE = re.compile(r"^TOOL_REVISION\s*=\s*(\d+)", re.M)

# Per-fact / per-doc confidence triage (reversa-style).
CONFIDENCE_VALUES = ("confirmed", "inferred", "gap")

# Directories never worth reading when planning project-scan slices.
NOISE_DIRS = {
    ".git", "build", "out", "dist", "node_modules", ".venv", "venv",
    "__pycache__", "vendor", "third_party", ".idea", ".mypy_cache",
    ".pytest_cache", ".ruff_cache",
}

# File extension -> language tag, used only to hint a slice's content.
EXT_LANG = {
    ".c": "c", ".h": "c", ".cpp": "cpp", ".hpp": "cpp", ".cc": "cpp",
    ".cxx": "cpp", ".hxx": "cpp", ".py": "python", ".md": "markdown",
    ".yml": "yaml", ".yaml": "yaml", ".json": "json", ".sh": "shell",
    ".cmake": "cmake", ".html": "html", ".rs": "rust", ".cs": "csharp",
}
# Extensions that count as reproducible source for `coverage` (exclude docs/config-only).
SOURCE_EXTS = {
    ".c", ".h", ".cpp", ".hpp", ".cc", ".cxx", ".hxx", ".py", ".rs", ".cs",
    ".go", ".java", ".js", ".ts", ".ino",
}

MAP_BEGIN = "<!-- BEGIN:MAP (auto-generated by memory_docs.py overview - do not edit by hand) -->"
MAP_END = "<!-- END:MAP -->"
# Match either the canonical marker or any BEGIN:MAP comment, so a hand-seeded
# overview with a slightly different comment text is still recognized.
MAP_BLOCK_RE = re.compile(
    r"<!--\s*BEGIN:MAP.*?-->.*?<!--\s*END:MAP\s*-->", re.DOTALL
)

# Accepts semantic kebab names and legacy `NN-` order prefixes (kept so older
# banks still validate; reading order now comes from the `order` frontmatter).
NAME_RE = re.compile(r"^(\d{2}-)?[a-z0-9]+(-[a-z0-9]+)*\.md$")
ADR_RE = re.compile(r"^adr-\d{4}-[a-z0-9]+(-[a-z0-9]+)*\.md$")
REQUIRED_FM = ("title", "category", "purpose", "status", "updated", "source", "confidence")

# Relative markdown links in a doc body, checked for broken targets.
MD_LINK_RE = re.compile(r"\]\(([^)]+)\)")

# High-signal secret patterns; flagged (never echoed) so keys never get committed
# into a doc, especially by generate/improve reading source.
SECRET_RES = (
    re.compile(r"sk-[A-Za-z0-9]{16,}"),
    re.compile(r"ghp_[A-Za-z0-9]{20,}"),
    re.compile(r"AKIA[0-9A-Z]{16}"),
    re.compile(r"xox[baprs]-[A-Za-z0-9-]{10,}"),
    re.compile(r"-----BEGIN (?:[A-Z ]+ )?PRIVATE KEY-----"),
    re.compile(r"""(?i)(?:api[_-]?key|secret|token|passwd|password)\s*[:=]\s*['"][^'"]{8,}['"]"""),
)


def _md_links(text: str):
    """Relative .md link targets in a doc body (skip http/mailto/anchor-only)."""
    out = []
    for m in MD_LINK_RE.finditer(text):
        target = m.group(1).split("#", 1)[0].strip()
        if not target or target.startswith(("http://", "https://", "mailto:")):
            continue
        if target.endswith(".md"):
            out.append(target)
    return out

def _map_row_cells(block: str):
    """Yield (rel_path, purpose, status) for each data row of a map block.

    Tolerates extra trailing columns so a widened map table still parses."""
    for line in block.splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 4 or set(cells[0]) <= set("- "):
            continue        # separator row
        links = _md_links(cells[1])
        if links:
            yield links[0], cells[2], cells[3]


DEFAULT_OVERVIEW = """# Project Memory - Overview

> Single source of truth map for this project's memory bank. Read this first,
> then open only the file you need. The bank describes what the code does and how
> we build it - in prose, never pasted source.

## How to use

Read the transient state first (progress.md, active-context.md - where the work
is now), then the durable docs in this order to rebuild or understand bottom-up:

- `architecture/` - module/file layout, layering, dependencies, build + config + env.
- `data/`         - data model, schema, state, formats, invariants, constants.
- `interface/`    - public contracts: API, CLI, signatures, events, config keys.
- `behavior/`     - what each unit must do: logic, algorithms, flow, edge cases.
- `rule/`         - conventions, procedures, how-to ("how we do X").

Trust each durable statement by its confidence marker: 🟢 confirmed (cited from
code), 🟡 inferred (verify), 🔴 gap (needs a human before you rely on it).

## Map

{begin}
| Category | File | Purpose | Status | Keywords |
|----------|------|---------|--------|----------|
| _(empty)_ | - | add docs under architecture/ data/ interface/ behavior/ rule/ | - | - |
{end}
""".format(begin=MAP_BEGIN, end=MAP_END)


def fingerprint(path: Path) -> str:
    # Directories (e.g. git submodule gitlinks) have no content to hash.
    if not path.is_file():
        return "missing"
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_file(path: Path, content: str, expected: str | None = None) -> None:
    """Atomic replacement; optional revision guard, plus a cooperating-writer lock."""
    if any(rx.search(content) for rx in SECRET_RES) or re.search(r"<private\b", content, re.I):
        raise ValueError("possible secret or private content; redact before writing")
    path.parent.mkdir(parents=True, exist_ok=True)
    lock = path.with_name(path.name + ".lock")
    try:
        fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
    except FileExistsError:
        raise ValueError(f"writer lock exists: {lock.name}; inspect before retrying") from None
    os.close(fd)
    temp = None
    try:
        if expected is not None and fingerprint(path) != expected:
            raise ValueError(f"concurrent update: {path.name}; re-read before retrying")
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", newline="\n",
                                         dir=path.parent, delete=False) as fh:
            temp = Path(fh.name)
            fh.write(content)
            fh.flush()
            os.fsync(fh.fileno())
        os.replace(temp, path)
    finally:
        if temp is not None and temp.exists():
            temp.unlink()
        lock.unlink()


def privacy_problems(base: Path, include_generated: bool = True) -> list[str]:
    """Scan all bank text, including state/history. Never echo matched values."""
    problems = []
    for path in sorted(base.rglob("*")):
        if not path.is_file() or path.suffix not in (".md", ".json", ".jsonl"):
            continue
        if not include_generated and path.name in ("overview.md", "memory.md"):
            continue
        text = path.read_text(encoding="utf-8")
        if any(rx.search(text) for rx in SECRET_RES) or re.search(r"<private\b", text, re.I):
            problems.append(f"{path.relative_to(base).as_posix()}: possible secret/private content; redact")
    return problems


def source_paths(fm: dict) -> list[str]:
    paths = []
    for part in fm.get("source", "").split(","):
        p = re.sub(r":\d+(-\d+)?$", "", part.strip().strip("`").replace("\\", "/"))
        if p and p != "conversation" and not p.startswith(("https://", "http://")):
            paths.append(p.rstrip("/"))
    return paths


def current_doc(fm: dict) -> bool:
    return fm.get("status") == "active" and not fm.get("superseded_by")


def strip_frontmatter(text: str) -> str:
    """Return the doc body with a leading `--- ... ---` frontmatter block removed."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return text.strip("\n")
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            return "\n".join(lines[i + 1:]).strip("\n")
    return text.strip("\n")   # unterminated block -> leave as-is


def parse_frontmatter(text: str) -> dict:
    """Parse a simple `key: value` YAML frontmatter block. Returns {} if absent."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return {}
    fm = {}
    for line in lines[1:]:
        if line.strip() == "---":
            break
        m = re.match(r"^([A-Za-z][\w-]*)\s*:\s*(.*)$", line)
        if m:
            value = m.group(2).strip()
            if value.startswith('"'):
                try:
                    value = json.loads(value)
                except json.JSONDecodeError:
                    value = value.strip('"')
            elif value.startswith("'"):
                value = value.strip("'")
            else:
                value = re.split(r"\s+#", value, maxsplit=1)[0].strip()
            fm[m.group(1)] = str(value)
    return fm


def find_template(name: str) -> Path | None:
    p = Path(__file__).resolve().parent.parent / "templates" / name
    return p if p.is_file() else None


def collect_rows(base: Path):
    """Return [(category, rel_path, purpose, status, keywords)] for every durable doc,
    ordered by category (reproduction order, rule last) then the frontmatter
    `order` field, then file name.

    `order` decouples reading order from the file name, so reordering a doc never
    forces a rename (which would break the relative cross-links)."""
    rows = []
    folders = list(CATEGORIES)
    if (base / "adr").is_dir():
        folders.append("adr")
    for cat in folders:
        d = base / cat
        if not d.is_dir():
            continue
        entries = []
        for f in d.glob("*.md"):
            fm = parse_frontmatter(f.read_text(encoding="utf-8"))
            try:
                order = int(fm.get("order", ""))
            except (TypeError, ValueError):
                order = 9999
            entries.append((order, f.name, f, fm))
        for _order, _name, f, fm in sorted(entries, key=lambda e: (e[0], e[1])):
            rel = f.relative_to(base).as_posix()
            rows.append((cat, rel, fm.get("purpose", "-"), fm.get("status", "-"),
                         fm.get("keywords", "-") or "-"))
    return rows


def build_map_block(rows) -> str:
    # `Keywords` is the last column on purpose: it keeps the Purpose/Status cell
    # positions stable for older maps and for _map_row_cells.
    table = ["| Category | File | Purpose | Status | Keywords |",
             "|----------|------|---------|--------|----------|"]
    if rows:
        for cat, rel, purpose, status, keywords in rows:
            table.append(
                f"| {cat} | [{rel}]({rel}) | {purpose} | {status} | {keywords} |")
    else:
        table.append(
            "| _(empty)_ | - | add docs under architecture/ data/ interface/ behavior/ rule/ | - | - |")
    return MAP_BEGIN + "\n" + "\n".join(table) + "\n" + MAP_END


def cmd_overview(root: Path) -> int:
    base = root / MEMORY_DIR
    issues = privacy_problems(base, include_generated=False)
    if issues:
        print("FAIL: " + "; ".join(issues), file=sys.stderr)
        return 1
    overview = base / "overview.md"
    if not overview.exists():
        print(f"ERROR: {overview} not found. Run 'init' first.", file=sys.stderr)
        return 1
    rows = collect_rows(base)
    block = build_map_block(rows)
    revision = fingerprint(overview)
    text = overview.read_text(encoding="utf-8")
    if MAP_BLOCK_RE.search(text):
        new = MAP_BLOCK_RE.sub(lambda _m: block, text, count=1)
    else:
        new = text.rstrip() + "\n\n## Map\n\n" + block + "\n"
    write_file(overview, new, expected=revision)
    print(f"overview.md updated: {len(rows)} doc(s) mapped.")
    return 0


def cmd_digest(root: Path, include_inactive: bool = False) -> int:
    """Export active durable docs and state for an explicit full read.

    Startup uses bounded context instead. History is retrieved separately.
    Include inactive docs only when explicitly requested for historical export."""
    base = root / MEMORY_DIR
    if not base.is_dir():
        print(f"ERROR: no {MEMORY_DIR} under {root}. Run 'init' first.", file=sys.stderr)
        return 1
    issues = privacy_problems(base, include_generated=False)
    if issues:
        print("FAIL: " + "; ".join(issues), file=sys.stderr)
        return 1
    revision = fingerprint(base / "memory.md")
    today = datetime.date.today().isoformat()
    rows = [r for r in collect_rows(base) if include_inactive or current_doc(
        parse_frontmatter((base / r[1]).read_text(encoding="utf-8")))]
    out = [
        "# Project Memory - Full Read",
        "",
        "> Auto-generated by `memory_docs.py digest`. Do NOT edit by hand - edit the",
        "> source docs under docs/memory-ai/ and re-run `digest`. This file concatenates",
        "> active bank for explicit full export, not session startup. Use context/search first.",
        "> Transient state comes first, then durable docs in reproduction order:",
        "> architecture -> data -> interface -> behavior -> rule (then adr/).",
        "> Confidence per doc: 🟢 confirmed | 🟡 inferred (verify) | 🔴 gap (needs a human).",
        "",
        f"_Generated {today} - {len(rows)} durable doc(s)._",
    ]

    # --- transient state layer first (where the work is right now) ---
    state_bodies = []
    for name in STATE_FILES:
        f = base / name
        if f.is_file():
            state_bodies.append((name, strip_frontmatter(f.read_text(encoding="utf-8"))))
    if state_bodies:
        out.append("\n## State (transient)\n")
        for name, body in state_bodies:
            out.append(f"### {name}\n")
            out.append(body if body else "_(empty)_")
            out.append("")

    if rows:
        out.append("\n## Memory\n")
        for cat, rel, purpose, status, keywords in rows:
            f = base / rel
            text = f.read_text(encoding="utf-8")
            fm = parse_frontmatter(text)
            title = fm.get("title") or Path(rel).stem
            conf = (fm.get("confidence", "") or "gap").strip().lower()
            tag = {"inferred": "  🟡 [inferred - verify]",
                   "gap": "  🔴 [GAP - needs human input]",
                   "confirmed": "  [confirmed]"}.get(conf, "  [unknown - verify]")
            out.append(f"### [{cat}] {title}{tag}")
            meta = [f"`{rel}`"]
            if purpose and purpose != "-":
                meta.append(purpose)
            if status and status != "-":
                meta.append(f"status: {status}")
            src = (fm.get("source", "") or "").strip()
            if src:
                meta.append(f"source: {src}")
            if keywords and keywords != "-":
                meta.append(f"keywords: {keywords}")
            out.append("*" + " - ".join(meta) + "*\n")
            out.append(strip_frontmatter(text))
            out.append("")
    else:
        out.append("\n## Memory\n")
        out.append("_(empty - add docs under architecture/ data/ interface/ behavior/ rule/)_")

    write_file(base / "memory.md", "\n".join(out).rstrip() + "\n", expected=revision)
    print(f"memory.md written: {len(rows)} durable doc(s).")
    return 0


def cmd_init(root: Path) -> int:
    base = root / MEMORY_DIR
    created = []
    for cat in CATEGORIES:
        d = base / cat
        d.mkdir(parents=True, exist_ok=True)
        created.append(str((base / cat).relative_to(root)))
    overview = base / "overview.md"
    if not overview.exists():
        tpl = find_template("overview.md")
        content = tpl.read_text(encoding="utf-8") if tpl else DEFAULT_OVERVIEW
        write_file(overview, content)
        created.append(str(overview.relative_to(root)))
    for name in STATE_FILES:
        dst = base / name
        if not dst.exists():
            tpl = find_template(name)
            if tpl:
                write_file(dst, tpl.read_text(encoding="utf-8"))
                created.append(str(dst.relative_to(root)))
    print(f"Initialized memory bank at {base}")
    for c in created:
        print(f"  + {c}")
    return cmd_overview(root)


def installed_tool_revision(root: Path) -> int | None:
    """Revision of the project's vendored CLI; None when absent, 0 when unstamped."""
    path = root / TOOL_DIR / "memory_docs.py"
    if not path.is_file():
        return None
    m = TOOL_REVISION_RE.search(path.read_text(encoding="utf-8", errors="replace"))
    return int(m.group(1)) if m else 0


def _copy_bytes(src: Path, dst: Path) -> None:
    """Atomic byte-exact copy. Not write_file: the CLI's own secret regexes are
    source text that must not be rejected or newline-translated."""
    data = src.read_bytes()
    with tempfile.NamedTemporaryFile(dir=dst.parent, delete=False) as fh:
        temp = Path(fh.name)
        fh.write(data)
        fh.flush()
        os.fsync(fh.fileno())
    try:
        os.replace(temp, dst)
    finally:
        temp.unlink(missing_ok=True)


def cmd_install_tool(root: Path) -> int:
    """Copy this CLI into <root>/docs/memory-ai/tools/ so the project can run it
    without the skill. Never replaces a copy with a higher TOOL_REVISION."""
    src_dir = Path(__file__).resolve().parent
    dst_dir = (root / TOOL_DIR).resolve()
    rel = TOOL_DIR.as_posix()
    if src_dir == dst_dir:
        print(f"{rel}: already running the project copy (revision {TOOL_REVISION}).")
        return 0
    current = installed_tool_revision(root)
    if current is not None and current > TOOL_REVISION:
        print(f"{rel}: kept project copy revision {current}; this skill carries "
              f"revision {TOOL_REVISION}. Update the skill to refresh it.")
        return 0
    dst_dir.mkdir(parents=True, exist_ok=True)
    changed = []
    for name in TOOL_FILES:
        src, dst = src_dir / name, dst_dir / name
        if not dst.is_file() or dst.read_bytes() != src.read_bytes():
            _copy_bytes(src, dst)
            changed.append(name)
    ignore = dst_dir / ".gitignore"
    if not ignore.exists():
        ignore.write_text("__pycache__/\n", encoding="utf-8", newline="\n")
        changed.append(".gitignore")
    if changed:
        was = "none" if current is None else f"revision {current}"
        print(f"{rel}: installed revision {TOOL_REVISION} (was {was}): {', '.join(changed)}")
    else:
        print(f"{rel}: revision {TOOL_REVISION} already current.")
    return 0


def cmd_validate(root: Path, stale_days: int, max_lines: int, strict: bool = False) -> int:
    base = root / MEMORY_DIR
    if not base.is_dir():
        print(f"ERROR: no {MEMORY_DIR} under {root}", file=sys.stderr)
        return 1
    problems = privacy_problems(base)
    warnings = []   # -> WARN (exit 0): quality / staleness / uncertainty
    checked = 0
    today = datetime.date.today()
    seen_purpose = {}
    seen_order = {}
    folders = list(CATEGORIES) + ["sessions", "observations"]
    if (base / "adr").is_dir():
        folders.append("adr")
    for cat in folders:
        d = base / cat
        if not d.is_dir():
            continue
        for f in sorted(d.glob("*.md")):
            checked += 1
            text = f.read_text(encoding="utf-8")
            fm = parse_frontmatter(text)

            # --- name + frontmatter (FAIL) ---
            pattern = ADR_RE if cat == "adr" else NAME_RE
            if not pattern.match(f.name):
                want = "adr-NNNN-kebab.md" if cat == "adr" else "kebab-case.md"
                problems.append(f"{cat}/{f.name}: bad file name (want {want})")
            for key in REQUIRED_FM:
                if not fm.get(key):
                    problems.append(f"{cat}/{f.name}: missing frontmatter '{key}'")
            declared = fm.get("category")
            # ADR docs live under adr/ but declare their reproduction category.
            if declared and cat != "adr" and declared != cat:
                problems.append(
                    f"{cat}/{f.name}: frontmatter category '{declared}' != folder '{cat}'")
            elif cat == "adr" and declared and declared not in CATEGORIES:
                problems.append(
                    f"{cat}/{f.name}: frontmatter category '{declared}' not one of {CATEGORIES}")

            # --- broken relative .md links (FAIL) ---
            for tgt in _md_links(text):
                if not (f.parent / tgt).resolve().exists():
                    problems.append(f"{cat}/{f.name}: broken link -> {tgt}")

            # --- line-count cap (WARN, or FAIL under --strict) ---
            n_lines = text.count("\n") + (0 if text.endswith("\n") else 1)
            if n_lines > max_lines:
                # --strict promotes this to a hard FAIL so an oversized doc must be
                # split (one concept per file) before the bank passes; default stays
                # WARN so a legacy bank with a big doc is not broken retroactively.
                msg = f"{cat}/{f.name}: {n_lines} lines (> {max_lines}); split it into one-concept files"
                (problems if strict else warnings).append(msg)

            # --- staleness (WARN; only if 'updated' present) ---
            upd = (fm.get("updated", "") or "").strip()
            if upd:
                m = re.match(r"^(\d{4})-(\d{2})-(\d{2})$", upd)
                if not m:
                    warnings.append(f"{cat}/{f.name}: invalid 'updated' date '{upd}'")
                else:
                    try:
                        d_upd = datetime.date(int(m[1]), int(m[2]), int(m[3]))
                        age = (today - d_upd).days
                        if age > stale_days:
                            warnings.append(
                                f"{cat}/{f.name}: stale ({age}d since updated)")
                    except ValueError:
                        warnings.append(
                            f"{cat}/{f.name}: invalid 'updated' date '{upd}'")

            # --- confidence marker (WARN) ---
            # reversa-style triage. `inferred` was guessed from a pattern, not read
            # from code; `gap` is a hole the reader could not resolve. Both must be
            # flagged so they never silently harden into assumed truth when the bank
            # is used to rebuild.
            conf = (fm.get("confidence", "") or "").strip().lower()
            if conf and conf not in CONFIDENCE_VALUES:
                problems.append(
                    f"{cat}/{f.name}: invalid 'confidence' '{conf}' (want {'|'.join(CONFIDENCE_VALUES)})")
            elif conf == "inferred":
                warnings.append(
                    f"{cat}/{f.name}: confidence: inferred - verify against source, set confirmed once checked")
            elif conf == "gap":
                warnings.append(
                    f"{cat}/{f.name}: confidence: gap - unresolved, needs human input before rebuild")
            if fm.get("status") not in ("draft", "active", "deprecated", "conflict"):
                problems.append(f"{cat}/{f.name}: invalid status")
            if conf == "confirmed":
                try:
                    datetime.date.fromisoformat(fm.get("verified_at", ""))
                except ValueError:
                    problems.append(f"{cat}/{f.name}: confirmed requires verified_at (YYYY-MM-DD)")
            for cited in source_paths(fm):
                target = (root / cited).resolve()
                if not target.is_relative_to(root):
                    problems.append(f"{cat}/{f.name}: outside-project source: {cited}")
                elif not target.exists():
                    historical = cat in ("sessions", "observations") or not current_doc(fm)
                    (warnings if historical else problems).append(
                        f"{cat}/{f.name}: source no longer exists: {cited}")
            replacement = fm.get("superseded_by")
            if replacement:
                target = (base / replacement).resolve()
                if not target.is_relative_to(base.resolve()) or not target.is_file() or target == f.resolve():
                    problems.append(f"{cat}/{f.name}: invalid superseded_by target")

            # --- duplicate reading order within a category (WARN) ---
            try:
                order = int(fm.get("order", ""))
            except (TypeError, ValueError):
                order = None
            if order is not None:
                key = (cat, order)
                if key in seen_order:
                    warnings.append(
                        f"{cat}/{f.name}: duplicate order {order} (also {seen_order[key]})")
                else:
                    seen_order[key] = f"{cat}/{f.name}"

            # --- duplicate purpose (WARN) ---
            purpose = (fm.get("purpose", "") or "").strip().lower()
            if purpose:
                if purpose in seen_purpose:
                    warnings.append(
                        f"{cat}/{f.name}: duplicate purpose of {seen_purpose[purpose]}")
                else:
                    seen_purpose[purpose] = f"{cat}/{f.name}"

            # --- lookup keywords (WARN, interface only: an interface doc is opened
            # to find a named contract - symbol, config key, event - and `purpose`
            # prose rarely contains that name) ---
            if cat == "interface" and not (fm.get("keywords", "") or "").strip():
                warnings.append(
                    f"{cat}/{f.name}: no 'keywords' (list the contract names this doc is looked up by)")

            # --- provenance (WARN; a fact with no cited source is unverifiable,
            # cannot be dedup-checked on the next 'generate', and cannot be scored
            # by 'coverage') ---
            if not (fm.get("source", "") or "").strip():
                warnings.append(
                    f"{cat}/{f.name}: no 'source' (cite the project path the fact came from)")


    # --- overview.md map in sync with the tree (WARN; fixed by 'overview') ---
    overview = base / "overview.md"
    if not overview.exists():
        warnings.append("overview.md missing (run 'overview')")
    else:
        m = MAP_BLOCK_RE.search(overview.read_text(encoding="utf-8"))
        if not m:
            warnings.append("overview.md has no BEGIN:MAP/END:MAP block (run 'overview')")
        else:
            block = m.group(0)
            mapped = set(_md_links(block))
            rows = collect_rows(base)
            on_disk = {rel for _cat, rel, _p, _s, _k in rows}
            for rel in sorted(on_disk - mapped):
                warnings.append(f"overview.md map missing entry: {rel} (run 'overview')")
            for rel in sorted(mapped - on_disk):
                warnings.append(f"overview.md map lists deleted file: {rel} (run 'overview')")
            # A path-set diff misses the commonest drift: the file is still listed
            # but its purpose/status was edited without re-running 'overview', so
            # the map states something the doc no longer says. The agent reads the
            # map first, so a row that lies is a real fault, not cosmetic.
            actual = {rel: (p, s) for _c, rel, p, s, _k in rows}
            for rel, purpose, status in _map_row_cells(block):
                if rel not in actual:
                    continue  # already reported as a deleted file above
                for field, mapped_val, real in (("purpose", purpose, actual[rel][0]),
                                                ("status", status, actual[rel][1])):
                    if mapped_val != real.strip():
                        warnings.append(
                            f"overview.md map out of sync: {rel} {field} differs "
                            f"from frontmatter (run 'overview')")

    # --- transient state files present (WARN; seeded by 'init'/'improve') ---
    for name in STATE_FILES:
        if not (base / name).exists():
            warnings.append(f"{name}: state file missing (run 'init' or 'improve' to add it)")
        else:
            state_text = (base / name).read_text(encoding="utf-8")
            if len(state_text.splitlines()) > max_lines:
                (problems if strict else warnings).append(f"{name}: oversized state; summarize into sessions/")
            for target in _md_links(state_text):
                if not (base / target).resolve().exists():
                    problems.append(f"{name}: broken link -> {target}")

    print(f"Validated {checked} doc(s) in {base}.")
    for w in warnings:
        print(f"  WARN: {w}")
    if problems:
        print(f"FAIL: {len(problems)} problem(s):")
        for p in problems:
            print(f"  - {p}")
        return 1
    if warnings:
        print(f"PASS with {len(warnings)} warning(s).")
        return 0
    print("PASS: all docs follow the naming + frontmatter rules.")
    return 0


def _cited_sources(base: Path):
    """Every relative source path cited in a doc's `source:` frontmatter,
    as a set of posix strings. Skips 'conversation' and non-path citations."""
    cited = set()
    folders = list(CATEGORIES)
    if (base / "adr").is_dir():
        folders.append("adr")
    for cat in folders:
        d = base / cat
        if not d.is_dir():
            continue
        for f in d.glob("*.md"):
            src = parse_frontmatter(f.read_text(encoding="utf-8")).get("source", "")
            for part in src.split(","):
                p = part.strip().strip("`").replace("\\", "/")
                # strip a trailing :line or :line-range citation (file.c:42)
                p = re.sub(r":\d+(-\d+)?$", "", p)
                if not p or p.lower() == "conversation":
                    continue
                cited.add(p.rstrip("/"))
    return cited


def cmd_coverage(root: Path, strict: bool) -> int:
    """Exact-file citation coverage, not semantic reproduction completeness.

    Directory citations are reported separately. --strict fails on uncited files.
    Confirmed/date metadata reports claimed verification, not proof of truth."""
    base = root / MEMORY_DIR
    if not base.is_dir():
        print(f"ERROR: no {MEMORY_DIR} under {root}. Run 'init' first.", file=sys.stderr)
        return 1
    cited = set()
    verified = set()
    categories = set()
    for cat, rel, *_ in collect_rows(base):
        fm = parse_frontmatter((base / rel).read_text(encoding="utf-8"))
        if not current_doc(fm):
            continue
        paths = source_paths(fm)
        cited.update(paths)
        categories.add(fm.get("category"))
        if fm.get("confidence") == "confirmed":
            try:
                datetime.date.fromisoformat(fm.get("verified_at", ""))
            except ValueError:
                continue
            verified.update(p for p in paths if (root / p).is_file())

    def is_covered(rel_posix: str) -> bool:
        return rel_posix in cited

    covered, uncovered = [], []
    for dirpath, dirnames, filenames in os.walk(root):
        rel_dir = Path(dirpath).resolve().relative_to(root).as_posix()
        if rel_dir == MEMORY_DIR.as_posix() or rel_dir.startswith(MEMORY_DIR.as_posix() + "/"):
            dirnames[:] = []
            continue
        dirnames[:] = [d for d in dirnames if d not in NOISE_DIRS]
        for fn in filenames:
            if Path(fn).suffix.lower() not in SOURCE_EXTS:
                continue
            rel = (Path(dirpath) / fn).resolve().relative_to(root).as_posix()
            (covered if is_covered(rel) else uncovered).append(rel)

    total = len(covered) + len(uncovered)
    pct = round(100.0 * len(covered) / total, 1) if total else 100.0
    report = {
        "source_files": total,
        "covered": len(covered),
        "uncovered": len(uncovered),
        "coverage_pct": pct,
        "metric": "exact-file citation coverage, not reproduction completeness",
        "verified_source_files": len(set(covered) & verified),
        "directory_citations": sorted(p for p in cited if (root / p).is_dir()),
        "missing_reproduction_categories": [c for c in CATEGORIES[:4] if c not in categories],
        "contract_behavior_gaps": "requires semantic review; not measured by file citations",
        "docs_cite": sorted(cited)[:100],
        "uncovered_files": sorted(uncovered)[:200],
    }
    print(json.dumps(report, indent=2))
    if strict and uncovered:
        print(f"FAIL: {len(uncovered)} source file(s) no doc covers.",
              file=sys.stderr)
        return 1
    return 0


def _scan_dir(top: Path, root: Path):
    """Walk a top-level dir, counting files and tallying languages.

    Skips NOISE_DIRS and the bank itself. Returns (file_count, {lang: n})."""
    count = 0
    tally: dict = {}
    for dirpath, dirnames, filenames in os.walk(top):
        rel = Path(dirpath).resolve().relative_to(root).as_posix()
        if rel == MEMORY_DIR.as_posix() or rel.startswith(MEMORY_DIR.as_posix() + "/"):
            dirnames[:] = []
            continue
        dirnames[:] = [d for d in dirnames if d not in NOISE_DIRS]
        for fn in filenames:
            count += 1
            lang = EXT_LANG.get(Path(fn).suffix.lower())
            if lang:
                tally[lang] = tally.get(lang, 0) + 1
    return count, tally


def cmd_scan_plan(root: Path, slices: int) -> int:
    """Print a JSON slice plan: balanced groups of top-level paths for N readers."""
    groups = []
    root_files = []
    for entry in sorted(root.iterdir()):
        if entry.name in NOISE_DIRS:
            continue
        if entry.is_dir():
            cnt, tally = _scan_dir(entry, root)
            if cnt == 0:
                continue
            hint = ", ".join(
                k for k, _ in sorted(tally.items(), key=lambda x: -x[1])[:3]
            ) or "mixed"
            groups.append({"paths": [entry.name], "file_count": cnt, "hint": hint})
        elif entry.is_file():
            root_files.append(entry.name)
    if root_files:
        groups.append({"paths": sorted(root_files),
                       "file_count": len(root_files),
                       "hint": "root config/docs"})

    n = len(groups)
    if n == 0:
        print("[]")
        return 0
    target = slices if slices > 0 else max(1, min(10, n))
    target = min(target, n)

    # Greedy bin-pack groups into `target` bins by descending file count.
    groups.sort(key=lambda g: -g["file_count"])
    bins = [{"paths": [], "file_count": 0, "hints": set()} for _ in range(target)]
    for g in groups:
        b = min(bins, key=lambda x: x["file_count"])
        b["paths"].extend(g["paths"])
        b["file_count"] += g["file_count"]
        for h in g["hint"].split(", "):
            b["hints"].add(h)

    plan = []
    for i, b in enumerate(sorted(bins, key=lambda x: -x["file_count"]), 1):
        plan.append({
            "label": f"slice-{i}",
            "paths": sorted(b["paths"]),
            "file_count": b["file_count"],
            "hint": ", ".join(sorted(h for h in b["hints"] if h)),
        })
    print(json.dumps(plan, indent=2))
    return 0


def _detect_external(root: Path):
    """Detect external memory/spec systems worth importing (improve mode)."""
    found = []
    mb = root / "memory-bank"
    if mb.is_dir():
        found.append({"kind": "cline", "path": "memory-bank",
                      "files": sorted(p.name for p in mb.glob("*.md"))})
    for rel in (".clinerules", ".cursor/rules", ".specify/memory", ".roo",
                "_reversa_sdd", "docs/spec-ai"):
        if (root / rel).exists():
            found.append({"kind": rel.strip("._"), "path": rel})
    docs = root / "docs"
    stray = []
    if docs.is_dir():
        for dirpath, dirnames, filenames in os.walk(docs):
            rel_dir = Path(dirpath).resolve().relative_to(root).as_posix()
            if rel_dir == MEMORY_DIR.as_posix() or rel_dir.startswith(MEMORY_DIR.as_posix() + "/"):
                dirnames[:] = []
                continue
            dirnames[:] = [d for d in dirnames if d not in NOISE_DIRS]
            for fn in filenames:
                if fn.endswith(".md"):
                    stray.append((Path(dirpath) / fn).resolve().relative_to(root).as_posix())
    if stray:
        found.append({"kind": "stray-docs", "path": "docs", "files": sorted(stray)[:50]})
    return found


def cmd_diagnose(root: Path, max_lines: int) -> int:
    """Emit a JSON migration/enrichment report for `improve` mode: legacy names,
    oversized docs, missing order, missing state, and external memory/spec.
    Read-only, so it doubles as the STEP 0 precheck."""
    base = root / MEMORY_DIR
    report = {
        "has_bank": base.is_dir(),
        "has_claude_md": (root / "CLAUDE.md").is_file(),
        "legacy_names": [],   # NN- prefix -> migrate to order:
        "oversized": [],      # over the line cap -> split
        "missing_order": [],  # durable doc with no order: (info)
        "missing_state": [],  # progress.md / active-context.md absent
        "external": [],       # external memory/spec to import
    }
    if base.is_dir():
        folders = list(CATEGORIES)
        if (base / "adr").is_dir():
            folders.append("adr")
        for cat in folders:
            d = base / cat
            if not d.is_dir():
                continue
            for f in sorted(d.glob("*.md")):
                rel = f.relative_to(base).as_posix()
                text = f.read_text(encoding="utf-8")
                if re.match(r"^\d{2}-", f.name):
                    report["legacy_names"].append(rel)
                n_lines = text.count("\n") + (0 if text.endswith("\n") else 1)
                if n_lines > max_lines:
                    report["oversized"].append({"file": rel, "lines": n_lines})
                if cat != "adr" and not parse_frontmatter(text).get("order"):
                    report["missing_order"].append(rel)
        for name in STATE_FILES:
            if not (base / name).exists():
                report["missing_state"].append(name)
    report["external"] = _detect_external(root)
    # STEP 5 must run when the vendored CLI is missing/older or CLAUDE.md still
    # points at a skill install path that teammates do not have.
    report["tool"] = {"installed_revision": installed_tool_revision(root),
                      "skill_revision": TOOL_REVISION}
    claude_md = root / "CLAUDE.md"
    text = claude_md.read_text(encoding="utf-8", errors="replace") if claude_md.is_file() else ""
    report["claude_md_uses_skill_path"] = bool(
        re.search(r"scripts/memory_docs\.py", text)
        and f"{TOOL_DIR.as_posix()}/memory_docs.py" not in text)
    print(json.dumps(report, indent=2))
    return 0


def main() -> int:
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    parser = argparse.ArgumentParser(description="Manage docs/memory-ai/.")
    sub = parser.add_subparsers(dest="command", required=True)
    import memory_runtime
    memory_runtime.add_commands(sub)
    for name in ("init", "overview", "digest", "install-tool"):
        sp = sub.add_parser(name)
        sp.add_argument("--root", default=".", help="Project root (default: .)")
        if name == "digest":
            sp.add_argument("--include-inactive", action="store_true")
    sp = sub.add_parser("validate")
    sp.add_argument("--root", default=".", help="Project root (default: .)")
    sp.add_argument("--stale-days", type=int, default=180,
                    help="Warn if a doc's 'updated' is older than this (default: 180)")
    sp.add_argument("--max-lines", type=int, default=300,
                    help="Warn if a doc exceeds this many lines (default: 300)")
    sp.add_argument("--strict", action="store_true",
                    help="Make an oversized doc a FAIL (exit 1), not a WARN, so it must be split")
    sp = sub.add_parser("coverage")
    sp.add_argument("--root", default=".", help="Project root (default: .)")
    sp.add_argument("--strict", action="store_true",
                    help="Exit 1 if any source file is uncovered by the bank")
    sp = sub.add_parser("diagnose")
    sp.add_argument("--root", default=".", help="Project root (default: .)")
    sp.add_argument("--max-lines", type=int, default=300,
                    help="Flag docs longer than this (default: 300)")
    sp = sub.add_parser("scan-plan")
    sp.add_argument("--root", default=".", help="Project root (default: .)")
    sp.add_argument("--slices", type=int, default=0,
                    help="Number of reader slices (default: auto, up to 10 by repo size)")
    args = parser.parse_args()
    root = Path(args.root).resolve()
    if args.command in memory_runtime.COMMANDS:
        return memory_runtime.run(root, args, sys.modules[__name__])
    if args.command == "digest":
        return cmd_digest(root, args.include_inactive)
    if args.command == "scan-plan":
        return cmd_scan_plan(root, args.slices)
    if args.command == "diagnose":
        return cmd_diagnose(root, args.max_lines)
    if args.command == "validate":
        return cmd_validate(root, args.stale_days, args.max_lines, args.strict)
    if args.command == "coverage":
        return cmd_coverage(root, args.strict)
    return {
        "init": cmd_init,
        "overview": cmd_overview,
        "digest": cmd_digest,
        "install-tool": cmd_install_tool,
    }[args.command](root)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        sys.exit(1)
