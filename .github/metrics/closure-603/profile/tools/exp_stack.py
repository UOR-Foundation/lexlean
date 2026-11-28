"""Stack-need equivalence of B2/B3 variants (PD-08 semantics).

For a few chunks, builds base, debug:none and group:G variants (same
snapshot and environment as exp_group.py), then bisects for each chunk the
least thread stack, in 64 KiB granules (stack_bounds::GRANULE), on which it
still finishes with the base variant's exact stdout. The harness takes the
stack from LEXLEAN_HARNESS_STACK, as the case's bisection does.

Usage: python3 -I exp_stack.py <snapshot> <outdir> <G> <pkg>:<first>-<last> ...
"""
import hashlib
import json
import os
import pathlib
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import exp_group  # noqa: E402  (the same workspace construction)

GRANULE = 64 << 10
HIGH = 64 << 20


def least(binary, args, want):
    def ok(stack):
        env = dict(os.environ, LEXLEAN_HARNESS_STACK=str(stack))
        r = subprocess.run([binary] + args, capture_output=True, env=env, timeout=120)
        return r.returncode == 0 and hashlib.sha256(r.stdout).hexdigest() == want
    if not ok(HIGH):
        return None
    lo, hi = 0, HIGH // GRANULE  # ok(hi*GRANULE) holds
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if ok(mid * GRANULE):
            hi = mid
        else:
            lo = mid
    return hi * GRANULE


def build(snap, out, variant, specs):
    sys.argv = ["exp_group.py", str(snap), str(out), variant, "0", "2", *specs]
    work = out / f"ws-{variant.replace(':', '')}-r0"
    # Reuse exp_group's construction but keep the target for bisection.
    keep = exp_group.shutil.rmtree
    exp_group.shutil.rmtree = lambda p, ignore_errors=False: None if str(p).endswith("target") else keep(p)
    try:
        exp_group.main()
    finally:
        exp_group.shutil.rmtree = keep
    return work


def main():
    snap, out, group = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), int(sys.argv[3])
    specs = sys.argv[4:]
    out.mkdir(parents=True, exist_ok=True)
    chunks = []
    for spec in specs:
        pkg, span = spec.split(":")
        a, b = (int(x) for x in span.split("-"))
        chunks += [(pkg, n) for n in range(a, b + 1)]
    ws = {v: build(snap, out, v, specs) for v in ("base", "debug:none", f"group:{group}")}
    base_out = json.loads((out / "outputs-base-r0.json").read_text())
    rows = []
    for pkg, n in chunks:
        key = f"{pkg}_{n}"
        want = base_out[key]["stdout_sha256"]
        row = {"chunk": key}
        row["base"] = least(str(ws["base"] / "target/debug" / f"run_{pkg}_{n}"), [], want)
        row["debug:none"] = least(str(ws["debug:none"] / "target/debug" / f"run_{pkg}_{n}"), [], want)
        first = (n // group) * group
        name = f"grp_{pkg}_{first}_{first + group - 1}"
        cands = sorted((ws[f"group:{group}"] / "target/debug").glob(f"grp_{pkg}_{first}_*"))
        cands = [c for c in cands if c.is_file() and os.access(c, os.X_OK)]
        row[f"group:{group}"] = least(str(cands[0]), [str(n - first)], want) if cands else None
        rows.append(row)
    for w in ws.values():
        exp_group.shutil.rmtree(w, ignore_errors=True)
    print(json.dumps({"granule": GRANULE, "rows": rows}, indent=1))


if __name__ == "__main__":
    main()
