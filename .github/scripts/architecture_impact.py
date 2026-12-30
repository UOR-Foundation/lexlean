"""Conservative impact classification from Git objects, not PR declarations."""
import subprocess
import re

# The repository's product source, generated expectations and their tests. A
# change here is functional: it needs an accepted decision and an independent
# exact-revision approval. CI, toolchain pins and repository policy are not
# listed, so a change to them stays unknown and takes protected review.
FUNCTIONAL = ("crates/","spec/","model/","expected/","api/","bootstrap/","compiler/",
              "examples/","features/","kappa/","kernel/","language/","lean/","oracle/",
              "schemas/","std-models/","std-reasoning/","stdlib/","tests/","tooling/","xtask/")

# These exact artwork and inventory owners affect qualification, so they
# take governance admission, never reduced descriptive documentation admission.
# Unrecognized assets and all other CI/policy paths remain unknown.
GOVERNANCE_ARTWORK = (
    "assets/readme-banner.png", "assets/readme-banner.webp",
    ".github/documentation-inventory.tsv", ".github/ci-impact.sh",
    ".github/scripts/check_documentation_inventory.py",
    ".github/scripts/test_documentation_inventory.py",
)

def git(*args):
    return subprocess.check_output(["git", *args])

def classify(base, head):
    for rev in (base, head):
        if not re.fullmatch("[0-9a-f]{40}", rev) or git("cat-file","-t",rev).strip() != b"commit":
            raise ValueError("invalid revision")
    raw = git("diff","--raw","-z","--no-renames",base,head,"--").split(b"\0")
    if raw[-1] != b"" or (len(raw)-1)%2:
        raise ValueError("invalid diff")
    kinds=set()
    for meta, name in zip(raw[:-1:2],raw[1:-1:2]):
        path=name.decode("utf-8")
        fields=meta.decode("ascii").split()
        if len(fields)!=5:
            return "unknown"
        modes = (fields[0][1:], fields[1])
        if path == ".github/ci-impact.sh":
            # The existing executable is a named governance owner. No mode
            # transition, addition or deletion of this executable is admitted.
            if modes != ("100755", "100755") or fields[4] != "M":
                return "unknown"
        elif any(mode not in ("000000", "100644") for mode in modes):
            return "unknown"
        if not re.fullmatch(r"[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*",path) or any(x in (".","..") for x in path.split("/")):
            return "unknown"
        if path in ("README.md",) or path.startswith("docs/guides/"):
            kinds.add("docs")
        elif path.startswith(("docs/adr/","docs/architecture/")) or path in ("ARCHITECTURE_INDEX.md","GOVERNANCE.md","docs/README.md") + GOVERNANCE_ARTWORK:
            kinds.add("governance")
        elif path.startswith(FUNCTIONAL) or path in ("Cargo.toml","Cargo.lock","SPEC.md","CONFORMANCE.md","ERRORS.md","CHANGELOG.md"):
            kinds.add("functional")
        else:
            return "unknown"
    if not kinds:
        return "unknown"
    if kinds <= {"docs","governance"}:
        return "governance" if "governance" in kinds else "docs"
    return "functional" if kinds == {"functional"} else "mixed"
