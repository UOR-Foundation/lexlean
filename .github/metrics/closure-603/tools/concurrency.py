"""Historical runner concurrency of the frozen BEFORE executions (#603 DOD-9/10).

OBSERVED historical occupancy of the selected exact-final-head workload: it
is not predicted queue delay, capacity demand, future load or a peak
guarantee, and it omits every other CI activity of the repository.

Executions: allocated rows (runner_id > 0) deduplicated by (run, name,
canonical UTC start, canonical UTC end); intervals are half-open [a, b);
events at an equal instant are coalesced (ends before starts). The span is
the first start to the last end, idle included. A time-weighted percentile
is the first integer occupancy whose cumulative duration reaches the
threshold. 'Fixed peak-fleet occupancy' = job-hours / (peak x span hours).
'Excess slot-hours above p95' integrates max(0, occupancy - p95) over time:
observed overflow IF historical start times were preserved, not delay.

Usage: python3 -I concurrency.py <before/jobs.jsonl>
"""
import hashlib
import json
import sys
from datetime import datetime, timezone

PINNED = "49cc7d6810a99f318fa0593300413e84932838a7e5b8764ac2dba6129ef20cca"


def ts(v):
    p = datetime.fromisoformat(v.replace("Z", "+00:00"))
    assert p.tzinfo is not None
    return p.astimezone(timezone.utc)


def profile(intervals, span):
    events = {}
    for a, b in intervals:
        if b > a:
            events[a] = events.get(a, 0) + 1
            events[b] = events.get(b, 0) - 1
    level, last, dur = 0, span[0], {}
    for t in sorted(events):
        dur[level] = dur.get(level, 0.0) + (t - last).total_seconds()
        level += events[t]
        last = t
    dur[level] = dur.get(level, 0.0) + (span[1] - last).total_seconds()
    total = (span[1] - span[0]).total_seconds()
    assert abs(sum(dur.values()) - total) < 1e-6 and level == 0
    def pct(q):
        acc = 0.0
        for k in sorted(dur):
            acc += dur[k]
            if acc >= q * total - 1e-9:
                return k
    peak = max(k for k, v in dur.items() if v > 0)
    job_s = sum(k * v for k, v in dur.items())
    return dur, {"job_hours": round(job_s / 3600, 3), "mean_concurrent": round(job_s / total, 3),
                 "p95": pct(0.95), "p99": pct(0.99), "peak": peak,
                 "fixed_peak_fleet_occupancy_pct": round(100 * job_s / (peak * total), 2)}


def main():
    raw = open(sys.argv[1], "rb").read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != PINNED:
        print(f"REFUSED jobs is {digest}, pinned {PINNED}", file=sys.stderr)
        sys.exit(1)
    rows = [json.loads(l) for l in raw.decode().splitlines() if l.strip()]
    seen, by_sku = set(), {}
    for j in rows:
        if not j.get("runner_id"):
            continue
        a, b = ts(j["started_at"]), ts(j["completed_at"])
        key = (j["run_id"], j["name"], a, b)
        if key in seen:
            continue
        seen.add(key)
        by_sku.setdefault(j["labels"][0], []).append((a, b))
    allv = [iv for v in by_sku.values() for iv in v]
    span = (min(a for a, _ in allv), max(b for _, b in allv))
    span_h = (span[1] - span[0]).total_seconds() / 3600
    out = {"inputs_sha256": {"jobs": digest}, "executions": len(allv),
           "span": [span[0].isoformat(), span[1].isoformat()], "span_hours": round(span_h, 4), "by_sku": {}}
    excess = {}
    for sku, ivs in sorted(by_sku.items()):
        dur, stats = profile(ivs, span)
        stats["excess_slot_hours_above_p95"] = round(sum(max(0, k - stats["p95"]) * v for k, v in dur.items()) / 3600, 3)
        excess[sku] = stats["excess_slot_hours_above_p95"]
        out["by_sku"][sku] = stats
    _, all_stats = profile(allv, span)
    peaks = sum(s["peak"] for s in out["by_sku"].values())
    job_h = sum(s["job_hours"] for s in out["by_sku"].values())
    out["all_sku"] = {"simultaneous_peak": all_stats["peak"], "sum_of_sku_peaks": peaks,
                      "fixed_sku_peak_fleet_occupancy_pct": round(100 * job_h / (peaks * span_h), 2),
                      "sum_of_sku_p95": sum(s["p95"] for s in out["by_sku"].values()),
                      "excess_slot_hours_above_sku_p95": round(sum(excess.values()), 3)}
    out["limitations"] = ["observed occupancy of the selected exact-final-head workload only; other CI activity omitted",
                          "not queue delay, capacity demand, physical core equivalence or a peak guarantee",
                          "public standard hosted compute is $0 by policy; self-hosting cannot reduce that charge",
                          "no self-hosted TCO is estimated"]
    json.dump(out, sys.stdout, indent=1, sort_keys=True)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()
