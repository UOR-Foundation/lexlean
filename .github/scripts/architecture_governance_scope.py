"""Independent governance-only qualification scope. No product or CI policy changes."""
from architecture_impact import classify
import subprocess
import re
import sys

def verify(base, head):
    raw = subprocess.check_output(['git', 'diff-tree', '-r', '--raw', '-z', '--no-renames', base, head, '--'])
    records = raw.split(b'\0')
    if records[-1] or len(records) < 3 or (len(records) - 1) % 2:
        return False
    for meta, path in zip(records[:-1:2], records[1:-1:2]):
        if not re.fullmatch(rb':(?:100644 100644 [0-9a-f]+ [0-9a-f]+ M|000000 100644 [0-9a-f]+ [0-9a-f]+ A)', meta):
            return False
        if not re.fullmatch(rb'(?:README\.md|ARCHITECTURE_INDEX\.md|GOVERNANCE\.md|docs/README\.md|docs/(?:adr|architecture|guides)/(?:[A-Za-z0-9_][A-Za-z0-9_.-]*/)*[A-Za-z0-9_][A-Za-z0-9_.-]*\.md)', path):
            return False
        if any(p.endswith(b'.') or re.fullmatch(rb'(?:CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9])', p.split(b'.')[0].upper()) for p in path.split(b'/')):
            return False
    # Refuse case-fold collisions, including directory aliases, in the candidate.
    listing = subprocess.check_output(['git', 'ls-tree', '-r', '-z', '--name-only', head])
    seen = {}
    for path in listing.split(b'\0'):
        if not path:
            continue
        prefix = b''
        for part in path.split(b'/'):
            prefix += b'/' + part
            key = prefix.lower()
            if key in seen and seen[key] != prefix:
                return False
            seen[key] = prefix
    if classify(base, head) != "governance":
        return False
    # Require an unchanged protected policy and implementation boundary.
    return subprocess.check_output(["git","diff","--name-only",base,head,"--",".github","spec","model","crates","expected","Cargo.toml","Cargo.lock","SPEC.md","CONFORMANCE.md","ERRORS.md"]) == b""

if __name__ == "__main__":
    if len(sys.argv)!=3 or not verify(*sys.argv[1:]):
        raise SystemExit("governance-only scope refused")
    print("GOVERNANCE_SCOPE_VERIFIED")
