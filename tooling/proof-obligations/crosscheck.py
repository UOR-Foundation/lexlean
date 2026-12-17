#!/usr/bin/env python3
"""Hold the declaration IDs (SPEC.md 21.9) to what Lean's kernel saw change.

    crosscheck.py OLD NEW REPLAYS_LOG LEAN_PREFIX

OLD and NEW are each a `lexlean/proof-obligations/1` document, or a project directory whose build
published `declarations/` files (the same IDs). REPLAYS_LOG is delta-replay's output for the same
edit: its `delta NAME` lines are the kernel constants whose content changed between the two builds,
and those that reach one. LEAN_PREFIX is the project's module prefix.

A verdict kept under a declaration ID is sound to reuse only if an unchanged ID means unchanged
kernel constants. So every constant of the delta must belong to a declaration whose ID changed: the
constant is the declaration's Lean name, or a name the elaborator made beneath or beside it
(`decl._proof_1`, `decl.match_1`, `decl._unary`, `instDecidable...` of an owner). Exits 1 and names
the constant when one does not.
"""
import glob, json, os, sys


def load(path, prefix):
    """Lean name -> ID."""
    out = {}
    if os.path.isdir(path):
        base = glob.glob(os.path.join(path, ".lexlean/build/*/declarations"))[0]
        for directory, _, files in os.walk(base):
            for name in files:
                doc = json.load(open(os.path.join(directory, name)))
                module = os.path.relpath(os.path.join(directory, name), base)[: -len(".json")].replace(os.sep, ".")
                for row in doc["declarations"]:
                    out[f"{module}.{row['name']}"] = row["id"]
    else:
        for module in json.load(open(path))["modules"]:
            for row in module["obligations"]:
                out[row["lean_name"]] = row["id"]
    return out


def owner(constant, names):
    """The declaration a kernel constant belongs to: the longest declared name it extends. A private auxiliary
    constant is named `_private.<Module>.<n>.<Name>...` (Lean's private-name mangling); its owner is read from <Name>."""
    if constant.startswith("_private."):
        parts = constant.split(".")
        for at in range(1, len(parts)):
            if parts[at].isdigit():
                constant = ".".join(parts[at + 1:])
                break
    parts = constant.split(".")
    for end in range(len(parts), 0, -1):
        candidate = ".".join(parts[:end])
        if candidate in names:
            return candidate
    return None


old, new = load(sys.argv[1], sys.argv[4]), load(sys.argv[2], sys.argv[4])
changed = {name for name, ident in new.items() if old.get(name) != ident}
delta = [line.split(" ", 1)[1].strip() for line in open(sys.argv[3]) if line.startswith("delta ")]
# The log holds one delta list per replay (the edit, the planted run, the no-edit run); the first is the edit's.
first = []
for line in open(sys.argv[3]):
    if line.startswith("module=") and first:
        break
    if line.startswith("delta "):
        first.append(line.split(" ", 1)[1].strip())
missed = []
for constant in first:
    decl = owner(constant, new)
    if decl is None or decl not in changed:
        missed.append((constant, decl))
print(json.dumps({
    "declarations": len(new),
    "ids_changed": sorted(changed),
    "kernel_constants_in_delta": len(first),
    "constants_outside_changed_ids": missed,
}, indent=1))
sys.exit(1 if missed or not first else 0)
