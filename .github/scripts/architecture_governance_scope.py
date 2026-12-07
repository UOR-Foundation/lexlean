"""Independent governance-only qualification scope. No product or CI policy changes."""
from architecture_impact import classify
import subprocess
import sys

def verify(base, head):
    if classify(base, head) != "governance":
        return False
    # Require an unchanged protected policy and implementation boundary.
    return subprocess.check_output(["git","diff","--name-only",base,head,"--",".github","spec","model","crates","expected","Cargo.toml","Cargo.lock","SPEC.md","CONFORMANCE.md","ERRORS.md"]) == b""

if __name__ == "__main__":
    if len(sys.argv)!=3 or not verify(*sys.argv[1:]):
        raise SystemExit("governance-only scope refused")
    print("GOVERNANCE_SCOPE_VERIFIED")
