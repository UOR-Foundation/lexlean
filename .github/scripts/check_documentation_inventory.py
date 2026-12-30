#!/usr/bin/env python3
"""The documentation inventory of a commit is complete and true (SPEC.md §9.4, #598).

`.github/documentation-inventory.tsv` classes every tracked path that looks
like documentation, an asset, a license or a site configuration;
`.github/ci-impact.sh` reads the copy a qualified baseline commits to decide
which changes take the documentation route. The route is only as sound as
that file, so the `documentation` job, which every whole gate and every run on
the route holds, refuses a commit whose inventory:

* is malformed: a row that is not `class<TAB>path<TAB>readers`, an unknown
  class, a path that is not plain ASCII, a path twice;
* names a path the commit does not track, or a documentation path that is not
  a regular file of mode 100644;
* misses a tracked path of the documentation shape below, so a new document,
  asset or license cannot slip past it;
* puts a path in a documentation class it does not fit, or leaves a path the
  route's audits read (README.md, Markdown under docs/, the two logos) in a
  class of the full gate, so the inventory and SPEC.md §9.4 say the same;
* has a documentation path that a reader outside the route's audits reads: a
  manifest's `readme` or `license-file` (README.md as the `readme` of the
  shipped crate is RP-12's, which runs on the route), or an `include_str!`,
  `include_bytes!` or `include!` that names its file name;
* disagrees with the link audit's lists in `xtask/src/audit.rs`, which must
  read every documentation path.

It reads the commit's tree through Git, never the working tree, so what it
checks is what a later classification reads. Usage, from the repository:

    check_documentation_inventory.py [COMMIT]   (default HEAD)
"""

from __future__ import annotations

import re
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import PurePosixPath

INVENTORY = ".github/documentation-inventory.tsv"
DOCUMENTATION_CLASSES = ("readme", "guide", "logo")
CLASSES = DOCUMENTATION_CLASSES + (
    "banner",
    "generated",
    "contract",
    "release",
    "license",
    "ci",
    "authority",
    "compiled",
    "fixture",
)
LOGOS = ("assets/lexlean-logo.png", "assets/lexlean-logo.svg")
BANNERS = ("assets/readme-banner.png", "assets/readme-banner.webp")
ROW_PATH = re.compile(r"[A-Za-z0-9_.][A-Za-z0-9._-]*(/[A-Za-z0-9_.][A-Za-z0-9._-]*)*", re.ASCII)

# What looks like documentation: by extension, by a conventional file name,
# under the two documentation directories, or a documentation site's
# configuration. Wider than the route on purpose: everything matched is
# classed, most of it into the full gate.
DOC_EXTENSIONS = {
    "md", "markdown", "mdx", "rst", "adoc", "txt", "html", "htm", "pdf",
    "png", "svg", "jpg", "jpeg", "gif", "webp", "ico",
}
DOC_NAMES = {
    "copying", "notice", "changelog", "changes", "authors", "contributing",
    "security", "codeowners",
}
SITE_CONFIGS = {
    "mkdocs.yml", "mkdocs.yaml", "book.toml", "_config.yml",
    ".readthedocs.yml", ".readthedocs.yaml", "docusaurus.config.js",
}
INCLUDE = re.compile(r"\binclude(?:_str|_bytes)?!\s*\(([^;]*)")
LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"')


def is_doclike(path: str) -> bool:
    base = path.rsplit("/", 1)[-1].lower()
    extension = base.rsplit(".", 1)[-1] if "." in base else ""
    return (
        extension in DOC_EXTENSIONS
        or base in DOC_NAMES
        or base.startswith(("license", "licence"))
        or path.startswith(("docs/", "assets/"))
        or base in SITE_CONFIGS
    )


WINDOWS_DEVICE = re.compile(r"(CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9])", re.ASCII | re.IGNORECASE)


def portable(path: str) -> bool:
    """Whether every component of path can be checked out on Windows, as
    `portable_path` in `.github/ci-impact.sh` decides it: no component ends in
    `.`, and no component's stem (the part before its first `.`) is a reserved
    device name in any case."""
    return all(
        not part.endswith(".") and not WINDOWS_DEVICE.fullmatch(part.split(".", 1)[0])
        for part in path.split("/")
    )


def architecture_record(path: str) -> bool:
    lower = path.lower()
    return lower in ("docs/readme.md", "docs/adr", "docs/architecture") or lower.startswith(
        ("docs/adr/", "docs/architecture/")
    )


def fits(klass: str, path: str) -> bool:
    """The shape of path each documentation class may hold, as the classifier
    (`documentation_class` in `.github/ci-impact.sh`) confines it."""
    if klass == "readme":
        return path == "README.md"
    if klass == "guide":
        return path.startswith("docs/") and path.endswith(".md") and not architecture_record(path)
    if klass == "logo":
        return path in LOGOS
    return False


def documentation_shape(path: str) -> str | None:
    """The documentation class SPEC.md §9.4 gives a tracked path, if any."""
    for klass in DOCUMENTATION_CLASSES:
        if fits(klass, path):
            return klass
    return None


def git(*args: str) -> bytes:
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout


def parse(text: str) -> tuple[dict[str, str], list[str]]:
    rows: dict[str, str] = {}
    problems: list[str] = []
    for number, line in enumerate(text.split("\n"), 1):
        if line == "" or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 3 or not all(fields):
            problems.append(f"{INVENTORY}:{number}: not `class<TAB>path<TAB>readers`")
            continue
        klass, path, _readers = fields
        if klass not in CLASSES:
            problems.append(f"{INVENTORY}:{number}: unknown class `{klass}`")
        if not (ROW_PATH.fullmatch(path) and len(path.encode()) <= 200):
            problems.append(f"{INVENTORY}:{number}: {path!r} is not a plain path (ASCII letters, digits, ., _ and -)")
        if path in rows:
            problems.append(f"{INVENTORY}:{number}: {path} is classed twice")
        rows[path] = klass
    if not rows and not problems:
        problems.append(f"{INVENTORY}: has no row")
    return rows, problems


def resolve(base: str, relative: str) -> str:
    """`relative` from the directory `base`, lexically, as a repository path."""
    parts: list[str] = []
    for part in PurePosixPath(base, relative).parts:
        if part in ("", "."):
            continue
        if part == "..":
            if parts:
                parts.pop()
            continue
        parts.append(part)
    return "/".join(parts)


def audit_lists(source: str) -> tuple[list[str], list[str], list[str]]:
    def strings(name: str) -> list[str]:
        match = re.search(rf"pub const {name}: [^=]*= \[(.*?)\];", source, re.S)
        return LITERAL.findall(match.group(1)) if match else []

    images = [path for path in strings("DOCUMENTATION_IMAGES") if "/" in path]
    return strings("LINKED_DOCUMENTS"), strings("LINKED_TREES"), images


def banner_problem(path: str, data: bytes) -> str | None:
    """Check the image envelope, not decoded pixel content."""
    if path.endswith('.png'):
        return None if data.startswith(b'\x89PNG\r\n\x1a\n') else 'does not begin with the PNG signature'
    if (len(data) < 20 or data[:4] != b'RIFF' or data[8:12] != b'WEBP'
            or int.from_bytes(data[4:8], 'little') + 8 != len(data)
            or data[12:16] not in (b'VP8 ', b'VP8L', b'VP8X')):
        return 'does not have a valid WebP RIFF header'
    size = int.from_bytes(data[16:20], 'little')
    if size == 0 or 20 + size + size % 2 > len(data):
        return 'has an invalid WebP first chunk length'
    return None


def check(commit: str) -> tuple[list[str], Counter]:
    problems: list[str] = []
    try:
        text = git("cat-file", "blob", f"{commit}:{INVENTORY}").decode("utf-8")
    except (subprocess.CalledProcessError, UnicodeDecodeError) as error:
        return [f"{INVENTORY}: cannot be read at {commit}: {error}"], Counter()
    rows, problems = parse(text)
    entries: dict[str, str] = {}
    for record in git("ls-tree", "-r", "-z", "--full-tree", commit).split(b"\0"):
        if not record:
            continue
        meta, _, raw = record.partition(b"\t")
        mode = meta.split(b" ", 1)[0].decode()
        entries[raw.decode("utf-8", "surrogateescape")] = mode
    for path, klass in sorted(rows.items()):
        if path not in entries:
            problems.append(f"{path}: classed `{klass}`, and the commit does not track it")
            continue
        if klass == "banner" and path not in BANNERS:
            problems.append(f"{path}: does not fit the full-gate banner class")
        if klass in DOCUMENTATION_CLASSES:
            if not fits(klass, path):
                problems.append(f"{path}: does not fit the documentation class `{klass}`")
            if not portable(path):
                problems.append(f"{path}: classed `{klass}` but not a name every supported host can check out")
            if entries[path] != "100644":
                problems.append(f"{path}: classed `{klass}` but of mode {entries[path]}, not a regular file of mode 100644")
    for path in sorted(entries):
        shape = documentation_shape(path)
        if architecture_record(path) and (rows.get(path) != "contract" or entries[path] != "100644"):
            problems.append(f"{path}: architecture record requires contract class and regular mode 100644")
        if is_doclike(path) and path not in rows:
            problems.append(f"{path!r}: looks like documentation and the inventory does not class it")
        elif shape and rows.get(path) != shape:
            problems.append(
                f"{path}: SPEC.md §9.4 makes it the documentation class `{shape}`, the inventory says `{rows.get(path)}`"
            )
    # The banner pair is optional on older trees; once present or referenced,
    # both exact paths must be registered regular blobs of their stated types.
    # The banner class never enters DOCUMENTATION_CLASSES.
    readme = git("cat-file", "blob", f"{commit}:README.md") if "README.md" in entries else b""
    if any(path in entries or path.encode() in readme for path in BANNERS):
        for path in BANNERS:
            if rows.get(path) != "banner":
                problems.append(f"{path}: canonical banner requires full-gate banner class")
            if entries.get(path) != "100644":
                problems.append(f"{path}: canonical banner requires regular mode 100644")
                continue
            problem = banner_problem(path, git("cat-file", "blob", f"{commit}:{path}"))
            if problem:
                problems.append(f"{path}: {problem}")
    documentation = {path for path, klass in rows.items() if klass in DOCUMENTATION_CLASSES}
    names = {path.rsplit("/", 1)[-1] for path in documentation}

    # Readers outside the route's audits.
    for path in sorted(entries):
        if path.endswith(".rs"):
            source = git("cat-file", "blob", f"{commit}:{path}").decode("utf-8", "replace")
            for call in INCLUDE.finditer(source):
                for literal in LITERAL.findall(call.group(1)):
                    if literal.rsplit("/", 1)[-1] in names:
                        problems.append(f"{path}: compiles in `{literal}`, the file name of a documentation path")
        if path == "Cargo.toml" or path.endswith("/Cargo.toml"):
            base = path.rsplit("/", 1)[0] if "/" in path else ""
            try:
                manifest = tomllib.loads(git("cat-file", "blob", f"{commit}:{path}").decode("utf-8"))
            except (tomllib.TOMLDecodeError, UnicodeDecodeError) as error:
                problems.append(f"{path}: cannot be read: {error}")
                continue
            for table in (manifest.get("package", {}), manifest.get("workspace", {}).get("package", {})):
                for key in ("readme", "license-file"):
                    value = table.get(key)
                    if not isinstance(value, str):
                        continue
                    target = resolve(base, value)
                    sanctioned = key == "readme" and target == "README.md" and path == "crates/lexlean/Cargo.toml"
                    if target in documentation and not sanctioned:
                        problems.append(f"{path}: `{key}` reads the documentation path {target}")

    # The link audit reads every documentation path.
    try:
        audit = git("cat-file", "blob", f"{commit}:xtask/src/audit.rs").decode("utf-8")
    except subprocess.CalledProcessError:
        audit = ""
    linked, trees, images = audit_lists(audit)
    for path in sorted(documentation):
        klass = rows[path]
        read = (
            (klass == "readme" and path in linked)
            or (klass == "guide" and any(path.startswith(tree) for tree in trees))
            or (klass == "logo" and path in images)
        )
        if not read:
            problems.append(f"{path}: `{klass}`, and audit-documentation (xtask/src/audit.rs) does not read it")
    return problems, Counter(rows.values())


def main(argv: list[str]) -> int:
    commit = argv[1] if len(argv) > 1 else "HEAD"
    problems, classes = check(commit)
    if problems:
        print(f"documentation inventory of {commit}: {len(problems)} problems", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return 1
    summary = ", ".join(f"{klass} {classes[klass]}" for klass in CLASSES if classes[klass])
    print(f"documentation inventory of {commit}: {sum(classes.values())} paths classed ({summary})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
