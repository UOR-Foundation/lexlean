"""DOD-8 extended batching model (#603): conditional, seeded Monte Carlo.

Everything here is a MODEL. The only observed inputs are the 22 selected
arrivals and their gate+repro minutes (ci-batching-sensitivity-dod8-20261124.json,
the same rows the exact replay reproduces) and, as a default for the
postmerge parameter, the measured postmerge Intel run of the qualified
production merge (30,437 allocated s = 507.3 min, run 46124408805). Every
probability is a parameter swept over a grid, never an estimate presented as
measured. In particular the cohort's 12% / 36% PR-outcome proxies are NOT
attributed eligible-member failure probabilities.

Strategies, each over the same arrivals:
  direct        every PR gets its own full gate immediately (the current default)
  batch(k,h)    same-line batches of up to k, flushed at k or h hours; one gate
                per composite; on failure, split and requalify each member
  speculative   merge-queue style: each arrival is gated against the previous
                queued composite immediately (no age wait); a failure of an
                earlier entry invalidates every later speculative gate, which
                reruns
Mechanisms (parameters):
  p_det     per-member deterministic failure (independent)
  rho       correlation: with probability rho a batch's members share one
            outcome draw (all fail or none) instead of independent draws
  p_infra   per-gate infrastructure interruption; recovery reruns a fraction
            r_infra of the gate (same-source retained recovery) and costs
            the same in every strategy
  p_conf    per-composite dependency conflict: the composite cannot be formed,
            members fall back to direct gates after the staging wait
  p_inval   per-composite invalidation during staging (a member or the base
            moved): the composite gate is spent and rerun once
  urgent    fraction of arrivals that bypass batching (direct, no wait)
  post      postmerge obligation minutes per landing push; `post_per` says
            whether a composite lands as one push (`batch`) or one per member
Outputs per cell: expected runner-minutes (premerge + postmerge), relative
to direct; mean and p95 added staging wait; the fraction of trials in
which the strategy beats direct on compute.

Usage: python3 -I batch_model_v2.py <sensitivity.json> [trials]
"""
import json
import random
import sys
from datetime import datetime, timedelta

PREFLIGHT = 10.0  # minutes per member, the committed sensitivity's own
POST_DEFAULT = 507.3  # measured postmerge Intel run of c9e05139 (30,437 s)


def t(value):
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def batches(rows, size, age_hours):
    out = []
    for release in sorted({r["release"] for r in rows}):
        line = sorted((r for r in rows if r["release"] == release), key=lambda r: t(r["arrival_proxy"]))
        cur = []
        for r in line:
            if cur and t(r["arrival_proxy"]) > t(cur[0]["arrival_proxy"]) + timedelta(hours=age_hours):
                out.append((cur, t(cur[0]["arrival_proxy"]) + timedelta(hours=age_hours)))
                cur = []
            cur.append(r)
            if len(cur) == size:
                out.append((cur, t(r["arrival_proxy"])))
                cur = []
        if cur:
            out.append((cur, t(cur[0]["arrival_proxy"]) + timedelta(hours=age_hours)))
    return out


def outcomes(rng, k, p_det, rho):
    if rng.random() < rho:
        fail = rng.random() < p_det
        return [fail] * k
    return [rng.random() < p_det for _ in range(k)]


def gate(rng, minutes, p_infra, r_infra):
    """One gate's cost including a possible infrastructure recovery."""
    return minutes + (minutes * r_infra if rng.random() < p_infra else 0.0)


def direct(rng, rows, prm):
    cost = 0.0
    for r in rows:
        cost += gate(rng, r["job_minutes"] + PREFLIGHT, prm["p_infra"], prm["r_infra"])
        if rng.random() < prm["p_det"]:  # its own failure: fixed and regated once
            cost += gate(rng, r["job_minutes"] + PREFLIGHT, prm["p_infra"], prm["r_infra"])
        cost += prm["post"]
    return cost, []


def batched(rng, rows, prm, size, age):
    cost, waits = 0.0, []
    urgent = {r["pr"] for r in rows if rng.random() < prm["urgent"]}
    normal = [r for r in rows if r["pr"] not in urgent]
    for r in rows:
        if r["pr"] in urgent:
            c, _ = direct(rng, [r], prm)
            cost += c
    for members, trigger in batches(normal, size, age):
        waits += [(trigger - t(m["arrival_proxy"])).total_seconds() / 60 for m in members]
        k = len(members)
        solo = [m["job_minutes"] + PREFLIGHT for m in members]
        if k == 1:
            c, _ = direct(rng, members, prm)
            cost += c
            continue
        if rng.random() < prm["p_conf"]:  # cannot compose: direct after waiting
            for m in members:
                c, _ = direct(rng, [m], prm)
                cost += c
            continue
        composite = max(m["job_minutes"] for m in members) + PREFLIGHT * k
        cost += gate(rng, composite, prm["p_infra"], prm["r_infra"])
        if rng.random() < prm["p_inval"]:  # spent; rerun once on the new tree
            cost += gate(rng, composite, prm["p_infra"], prm["r_infra"])
        fails = outcomes(rng, k, prm["p_det"], prm["rho"])
        if any(fails):  # split: requalify each member; the failed ones twice
            for m, f in zip(solo, fails):
                cost += gate(rng, m, prm["p_infra"], prm["r_infra"])
                if f:
                    cost += gate(rng, m, prm["p_infra"], prm["r_infra"])
            cost += prm["post"] * k
        else:
            cost += prm["post"] * (1 if prm["post_per"] == "batch" else k)
    return cost, waits


def speculative(rng, rows, prm):
    """Queue order = arrival order per line; each entry gated at once on top of
    the previous entries; a failure invalidates every later in-flight gate."""
    cost = 0.0
    for release in sorted({r["release"] for r in rows}):
        line = sorted((r for r in rows if r["release"] == release), key=lambda r: t(r["arrival_proxy"]))
        for i, r in enumerate(line):
            g = r["job_minutes"] + PREFLIGHT
            cost += gate(rng, g, prm["p_infra"], prm["r_infra"])
            if rng.random() < prm["p_det"]:
                cost += gate(rng, g, prm["p_infra"], prm["r_infra"])  # its own fix
                # Later entries already speculating on this one rerun; bound by
                # a window of 2 in flight (a merge-queue build concurrency).
                for later in line[i + 1:i + 3]:
                    cost += gate(rng, later["job_minutes"] + PREFLIGHT, prm["p_infra"], prm["r_infra"])
            cost += prm["post"]
    return cost, []


def percentile(values, p):
    if not values:
        return 0.0
    v = sorted(values)
    k = (len(v) - 1) * p
    lo = int(k)
    hi = min(lo + 1, len(v) - 1)
    return v[lo] + (v[hi] - v[lo]) * (k - lo)


def cell(rows, prm, strategy, trials, seed):
    rng = random.Random(seed)
    wins, rel, waits_all = 0, [], []
    for _ in range(trials):
        d_rng = random.Random(rng.random())
        s_rng = random.Random(rng.random())
        base, _ = direct(d_rng, rows, prm)
        if strategy == "speculative":
            c, w = speculative(s_rng, rows, prm)
        else:
            c, w = batched(s_rng, rows, prm, strategy[0], strategy[1])
        rel.append(c / base - 1)
        wins += c < base
        waits_all += w
    return {"mean_change_pct": round(100 * sum(rel) / trials, 2),
            "p05_change_pct": round(100 * percentile(rel, 0.05), 2),
            "p95_change_pct": round(100 * percentile(rel, 0.95), 2),
            "beats_direct_fraction": round(wins / trials, 3),
            "wait_mean_min": round(sum(waits_all) / len(waits_all), 1) if waits_all else 0.0,
            "wait_p95_min": round(percentile(waits_all, 0.95), 1)}


def main():
    doc = json.load(open(sys.argv[1]))
    trials = int(sys.argv[2]) if len(sys.argv) > 2 else 400
    rows = doc["rows"]
    base = {"p_det": 0.12, "rho": 0.0, "p_infra": 0.05, "r_infra": 0.3, "p_conf": 0.0, "p_inval": 0.0,
            "urgent": 0.0, "post": 0.0, "post_per": "member"}
    sweeps = {
        "p_det": [0.0, 0.05, 0.12, 0.2, 0.25, 0.3, 0.36],
        "rho": [0.0, 0.25, 0.5, 1.0],
        "p_conf": [0.0, 0.1, 0.25, 0.5],
        "p_inval": [0.0, 0.1, 0.25, 0.5],
        "urgent": [0.0, 0.2, 0.5],
        "post": [0.0, POST_DEFAULT],
        "post_per": ["member", "batch"],
    }
    strategies = {"batch(2,6h)": (2, 6), "batch(3,12h)": (3, 12), "speculative": "speculative"}
    result = {"schema": "lexlean/closure-603-batch-model/2", "trials_per_cell": trials, "base": base,
              "observed_inputs": {"arrivals": len(rows), "arrival_minutes": round(sum(r["job_minutes"] for r in rows), 3),
                                  "postmerge_default_minutes": POST_DEFAULT},
              "sweeps": {}}
    seed = 0x603
    for name, values in sweeps.items():
        result["sweeps"][name] = []
        for v in values:
            prm = dict(base, **{name: v})
            if name == "post_per":
                prm["post"] = POST_DEFAULT
            row = {"value": v}
            for label, strategy in strategies.items():
                seed += 1
                row[label] = cell(rows, prm, strategy, trials, seed)
            result["sweeps"][name].append(row)
    json.dump(result, sys.stdout, indent=1)


if __name__ == "__main__":
    main()
