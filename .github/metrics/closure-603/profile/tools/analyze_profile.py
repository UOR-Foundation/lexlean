"""Phase breakdown of one profile_case.py run (measured; local host).

Phases come from three independent sources and each is labelled with it:
  marker   the case's own eprintln! lines, with the profiler's monotonic
           arrival time (and the case's own started.elapsed() in the text)
  process  first/last observation of subprocesses by comm/crate, at the
           sampling interval (so bounds are +/- one interval)
  sampler  whole-tree CPU seconds and RSS, host memory, swap and disk

Usage: python3 -I analyze_profile.py <outdir> [cores]
"""
import collections
import json
import os
import re
import sys


def load(out):
    samples = [json.loads(l) for l in open(os.path.join(out, "samples.jsonl")) if l.strip()]
    procs = [json.loads(l) for l in open(os.path.join(out, "processes.jsonl")) if l.strip()]
    lines = []
    for raw in open(os.path.join(out, "output.log")):
        t, _, text = raw.strip("\n").lstrip().partition(" ")
        try:
            lines.append((float(t), text))
        except ValueError:
            pass
    summary = json.load(open(os.path.join(out, "summary.json"))) if os.path.exists(os.path.join(out, "summary.json")) else {}
    return samples, procs, lines, summary


def cpu_between(samples, a, b):
    inside = [s for s in samples if a <= s["t"] <= b]
    if len(inside) < 2:
        return 0.0, 0.0
    # Tree CPU is the sum over LIVE processes, so exited children drop out;
    # sum positive per-interval increments plus the CPU of processes that
    # exited in the window (from processes.jsonl) is done by the caller.
    return inside[0]["t"], inside[-1]["t"]


def main():
    out = sys.argv[1]
    cores = int(sys.argv[2]) if len(sys.argv) > 2 else os.cpu_count()
    samples, procs, lines, summary = load(out)
    markers = [(t, text) for t, text in lines if re.match(r"BS-\d+:", text)]
    report = {"summary": summary, "cores": cores, "markers": [{"t": round(t, 1), "text": text[:200]} for t, text in markers]}

    by_kind = collections.defaultdict(list)
    for p in procs:
        crate = p.get("crate") or ""
        if p["comm"] == "rustc":
            kind = "rustc:harness" if crate.startswith("run_") else f"rustc:{crate or '?'}"
        elif p["comm"].startswith("run_"):
            kind = "harness-exec"
        else:
            kind = p["comm"]
        by_kind[kind].append(p)

    def span(ps):
        return (min(p["first"] for p in ps), max(p["last"] for p in ps)) if ps else (None, None)

    kinds = {}
    for kind, ps in sorted(by_kind.items(), key=lambda kv: span(kv[1])[0]):
        a, b = span(ps)
        kinds[kind] = {"processes": len(ps), "first": round(a, 1), "last": round(b, 1),
                       "window_s": round(b - a, 1), "cpu_s": round(sum(p["cpu"] for p in ps), 1),
                       "peak_rss_mib": round(max(p["peak_rss"] for p in ps) / 2**20, 1),
                       "observed_life_s": round(sum(p["last"] - p["first"] for p in ps), 1)}
    report["process_kinds"] = kinds

    # Build window = first..last rustc; CPU of all processes observed in it.
    rust = [p for p in procs if p["comm"] in ("rustc", "cc", "ld", "cargo", "collect2", "ld.lld", "ld.bfd")]
    if rust:
        a, b = span([p for p in procs if p["comm"] == "rustc"])
        in_window = [p for p in procs if p["first"] >= a - 1 and p["last"] <= b + 1 and p["comm"] != "conformance-298"]
        cpu = sum(p["cpu"] for p in in_window)
        wall = b - a
        conc = [s["live"].get("rustc", 0) for s in samples if a <= s["t"] <= b]
        report["build"] = {"first_rustc": round(a, 1), "last_rustc": round(b, 1), "wall_s": round(wall, 1),
                           "child_cpu_s": round(cpu, 1), "mean_busy_cores": round(cpu / wall, 2) if wall else None,
                           "utilization_of_host": round(cpu / wall / cores, 3) if wall else None,
                           "rustc_concurrency_hist": dict(collections.Counter(conc)),
                           "harness_crates": kinds.get("rustc:harness", {}).get("processes")}
        hr = sorted(p["last"] - p["first"] for p in by_kind.get("rustc:harness", []))
        if hr:
            report["build"]["harness_rustc_observed_s"] = {"p50": hr[len(hr) // 2], "p90": hr[int(len(hr) * 0.9)], "max": hr[-1]}
    ex = by_kind.get("harness-exec", [])
    if ex:
        a, b = span(ex)
        report["harness_exec"] = {"binaries_observed": len(ex), "first": round(a, 1), "last": round(b, 1),
                                  "wall_s": round(b - a, 1), "cpu_s": round(sum(p["cpu"] for p in ex), 1),
                                  "max_concurrency": max((s["live"].get(k, 0) for s in samples for k in s["live"] if k.startswith("run_")), default=0)}
    # Parent (the test process itself) CPU over time: the in-process phases.
    parent = [p for p in procs if p["comm"].startswith("conformance")]
    if parent:
        report["test_process"] = {"cpu_s": round(sum(p["cpu"] for p in parent), 1),
                                  "peak_rss_mib": round(max(p["peak_rss"] for p in parent) / 2**20, 1)}
    disk = [s["disk_free_bytes"] for s in samples]
    tmp = [s["tmp"] for s in samples]
    report["disk"] = {"start_free_gib": round(disk[0] / 2**30, 2), "min_free_gib": round(min(disk) / 2**30, 2),
                      "peak_tmp_gib": round(max(tmp) / 2**30, 2)} if disk else {}
    report["memory"] = {"min_avail_gib": round(min(s["mem_avail_kib"] for s in samples) / 2**20, 2),
                        "max_swap_gib": round(max(s["swap_used_kib"] for s in samples) / 2**20, 2),
                        "peak_tree_rss_gib": round(max(s["rss"] for s in samples) / 2**30, 2)} if samples else {}
    json.dump(report, sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main()
