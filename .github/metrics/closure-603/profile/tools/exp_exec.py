"""B4: bounded parallel execution of a differential's harness binaries.

Input: a hardlinked snapshot of the binaries one rustc_differential built
(snapshot_on_build.sh), executed exactly as the case does: each binary in
its own fresh process, no arguments, the inherited environment (so the
harness takes its default 64 MiB thread stack), stdout captured.

Variants: serial (the case today) and parallel:N, N concurrent processes
at most. Every binary's stdout SHA-256 and exit status are compared with the
serial variant of the same repetition, and the serial outputs must not drift
across repetitions. The order of variants is shuffled per repetition with a
recorded seed, to break the fixed-order confound of the B2/B3 matrix.

Usage: python3 -I exp_exec.py <snapshot-bin-dir> <out.json> <reps> <N> [<N> ...]
"""
import hashlib
import json
import os
import pathlib
import random
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor


def run_one(path):
    t = time.monotonic()
    r = subprocess.run([str(path)], capture_output=True)
    return path.name, r.returncode, hashlib.sha256(r.stdout).hexdigest(), time.monotonic() - t


def mem_watch(stop, peak):
    while not stop.is_set():
        with open("/proc/meminfo") as f:
            info = {l.split(":")[0]: int(l.split()[1]) for l in f}
        peak["min_avail_kib"] = min(peak.get("min_avail_kib", 1 << 60), info["MemAvailable"])
        peak["swap_kib"] = max(peak.get("swap_kib", 0), info["SwapTotal"] - info["SwapFree"])
        time.sleep(0.25)


def variant(binaries, workers):
    stop, peak = threading.Event(), {}
    th = threading.Thread(target=mem_watch, args=(stop, peak), daemon=True)
    th.start()
    t0 = time.monotonic()
    if workers == 1:
        results = [run_one(b) for b in binaries]
    else:
        with ThreadPoolExecutor(max_workers=workers) as pool:
            results = list(pool.map(run_one, binaries))
    wall = time.monotonic() - t0
    stop.set()
    th.join()
    return wall, {n: {"exit": e, "stdout_sha256": d} for n, e, d, _ in results}, peak, sum(x[3] for x in results)


def main():
    bindir, out, reps = pathlib.Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
    levels = [int(x) for x in sys.argv[4:]]
    binaries = sorted(bindir.iterdir(), key=lambda p: (p.name.rsplit("_", 1)[0], int(p.name.rsplit("_", 1)[1])))
    seed = 0x603B4
    rng = random.Random(seed)
    doc = {"binaries": len(binaries), "levels": [1] + levels, "reps": reps, "seed": seed, "cells": [],
           "inventory_sha256": hashlib.sha256("\n".join(b.name for b in binaries).encode()).hexdigest(),
           "binary_sha256": {b.name: hashlib.sha256(b.read_bytes()).hexdigest() for b in binaries}}
    first_serial = None
    for rep in range(1, reps + 1):
        order = [1] + levels
        rng.shuffle(order)
        outputs = {}
        for workers in order:
            wall, outs, peak, summed = variant(binaries, workers)
            outputs[workers] = outs
            doc["cells"].append({"rep": rep, "workers": workers, "order": order, "wall_s": round(wall, 2),
                                 "summed_process_s": round(summed, 2), "min_avail_gib": round(peak["min_avail_kib"] / 2**20, 2),
                                 "max_swap_mib": round(peak["swap_kib"] / 1024, 1),
                                 "nonzero": sum(1 for o in outs.values() if o["exit"] != 0)})
        base = outputs[1]
        if first_serial is None:
            first_serial = base
        for workers, outs in outputs.items():
            cell = next(c for c in doc["cells"] if c["rep"] == rep and c["workers"] == workers)
            cell["identical_to_serial"] = outs == base
            cell["serial_stable_across_reps"] = base == first_serial
        doc.setdefault("outputs", {})[f"r{rep}"] = {str(k): v for k, v in outputs.items()}
    json.dump(doc, open(out, "w"), indent=1, sort_keys=True)
    for c in doc["cells"]:
        print(json.dumps({k: c[k] for k in ("rep", "workers", "wall_s", "nonzero", "identical_to_serial", "min_avail_gib")}))


if __name__ == "__main__":
    main()
