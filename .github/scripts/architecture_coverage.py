#!/usr/bin/env python3
"""Read-only exact-tree architecture coverage report; never grants admission."""
import argparse
import json
import re
import subprocess

HEADER = "| Domain | Owner | Status | Paths | Record |"
SEPARATOR = "| --- | --- | --- | --- | --- |"
PROTECTED = ("ARCHITECTURE_INDEX.md", "GOVERNANCE.md", "SECURITY.md",
             "AGENTS.md", "MAINTAINERS.md", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md",
             "LICENSE", "LICENSE-APACHE", "LICENSE-MIT", "docs/README.md", "docs/adr/", "docs/architecture/", ".github/")

def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout

def commit(value):
    if not re.fullmatch(r"[0-9a-f]{40}", value):
        raise ValueError("full commit SHA required")
    if git("cat-file", "-t", value).strip() != b"commit":
        raise ValueError("not a commit")
    return value

def parse(text):
    lines = text.splitlines()
    if lines.count(HEADER) != 1:
        raise ValueError("expected exactly one owner table")
    start = lines.index(HEADER)
    if lines[start+1] != SEPARATOR:
        raise ValueError("invalid table separator")
    rows = {}
    for line in lines[start+2:]:
        if not line.startswith("|"):
            break
        cells = [x.strip() for x in line.strip("|").split("|")]
        if len(cells) != 5 or not all(cells):
            raise ValueError("malformed owner row")
        domain, owner, status, paths, record = cells
        if domain in rows or not re.fullmatch(r"[a-z][a-z0-9-]*", domain):
            raise ValueError("invalid or duplicate domain")
        scopes = [p.strip() for p in paths.split(",")]
        if any(not re.fullmatch(r"[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*/?", p)
               or any(c in (".", "..") for c in p.split("/")) for p in scopes):
            raise ValueError("invalid scope")
        if status not in ("proposed", "accepted", "superseded"):
            raise ValueError("invalid decision status")
        rows[domain] = (owner, status, scopes, record)
    if not rows:
        raise ValueError("empty owner table")
    return rows

def matches(path, scope):
    return path.startswith(scope) if scope.endswith("/") else path == scope

def classify(path, old, new, rows):
    domains = sorted(d for d, row in rows.items()
                     if any(matches(path, p) for p in row[2]))
    reasons = ["owner_decision_review_required"]
    if not domains:
        reasons.append("unmapped")
    if len(domains) > 1:
        reasons.append("overlapping_domains")
    if any(rows[d][0] == "NOT_ESTABLISHED" or rows[d][1] != "accepted" for d in domains):
        reasons.append("authority_not_established")
    if any(matches(path.lower(), p.lower()) for p in PROTECTED):
        reasons.append("protected_policy")
    if old != new:
        reasons.append("mode_or_presence_changed")
    if any(x not in ("000000", "100644", "100755") for x in (old, new)):
        reasons.append("nonregular_file")
    return dict(path=path, oldmode=old, newmode=new, domains=domains, reasons=reasons)

def report(base, head, index):
    base, head, index = map(commit, (base, head, index))
    rows = parse(git("show", index + ":docs/README.md").decode("utf-8"))
    fields = git("diff", "--raw", "-z", "--no-renames", "--no-abbrev",
                 base, head, "--").split(b"\0")
    if fields[-1] != b"" or (len(fields)-1) % 2:
        raise ValueError("invalid raw diff")
    changes = []
    for meta, path in zip(fields[:-1:2], fields[1:-1:2]):
        parts = meta.decode("ascii").split()
        if len(parts) != 5 or not parts[0].startswith(":"):
            raise ValueError("invalid diff metadata")
        changes.append(classify(path.decode("utf-8"), parts[0][1:], parts[1], rows))
    return dict(schema="lexlean/architecture-coverage/1", base=base, head=head,
                index=index, mode="report-only", admission=False, changes=changes)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("base", "head", "index"):
        p.add_argument("--" + name, required=True)
    a = p.parse_args()
    try:
        value = report(a.base, a.head, a.index)
    except (ValueError, IndexError, UnicodeError, subprocess.CalledProcessError) as e:
        p.exit(2, "architecture report refused: " + str(e) + "\n")
    print(json.dumps(value, sort_keys=True, indent=2))

if __name__ == "__main__":
    main()
