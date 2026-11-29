"""Refuse identifying or distinctive details in an upstream transfer (#603 DOD-10d).

Fails (exit 1) on: the consumer's name or organization, repository paths,
PR/issue references (#123), long numbers (run, job or PR IDs; 5+ digits),
hex commit or blob prefixes (7+ hex chars), named internal cases (BS-nn),
internal release lines, and decimal percentages (distinctive measurements).
Illustrative small round numbers stay allowed.

Usage: python3 -I check_anonymized.py <file>
"""
import re
import sys

PATTERNS = {
    "consumer name": r"(?i)\blex\s*lean\b|\buor\b|uor-foundation|knapp",
    "repository path": r"\.github/|crates/|closure-603",
    "issue or PR reference": r"(?<![\w&])#\d{2,}\b",
    "long number (ID)": r"\b\d{5,}\b",
    "hex identity": r"\b(?=[0-9a-f]*[a-f])(?=[0-9a-f]*\d)[0-9a-f]{7,40}\b",
    "internal case name": r"\bBS-\d+\b",
    "internal release line": r"release/v\d",
    "distinctive percentage": r"\b\d+\.\d+\s?%",
}
text = open(sys.argv[1], encoding="utf-8").read()
hits = [(name, m.group(0), text.count("\n", 0, m.start()) + 1)
        for name, pat in PATTERNS.items() for m in re.finditer(pat, text)]
for name, match, line in hits:
    print(f"line {line}: {name}: {match!r}")
print(f"{len(hits)} finding(s)")
sys.exit(1 if hits else 0)
