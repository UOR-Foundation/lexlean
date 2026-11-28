"""DOD-8a independent replay of the committed batching sensitivity
(ci-batching-sensitivity-dod8-20261124.json, blob d26efe4c), from its own 22
rows, then extended with a failure model whose rate is MEASURED from the
frozen BEFORE run ledger instead of assumed.

Batch rule (the sensitivity's stated assumptions): per release line, in
arrival order; a batch opens at its first arrival and flushes when it reaches
`size` members (at that member's arrival) or `age` hours after it opened;
every batch, singletons included, costs max(member gate+repro minutes) + 10
preflight minutes per member (the rule that reproduces all nine committed
scenario costs exactly). Staging-wait medians are reported both as the lower
median (the committed definition) and interpolated.

Failure extension: a multi-member batch needs one extra complete gate with
probability q, where q comes from the measured per-gate retry/failure rate
of the BEFORE cohort, combined over members: q = 1 - (1 - f)^k for k members.
This counts only the extra gate, not the staging, isolation or review time
a failed composite costs, so it is favourable to batching.

Usage: python3 -I batch_replay.py <sensitivity.json> <measured f>
"""
import json
import sys
from datetime import datetime, timedelta


def t(value):
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def simulate(rows, size, age_hours):
    batches = []
    for release in sorted({r["release"] for r in rows}):
        line = sorted((r for r in rows if r["release"] == release), key=lambda r: t(r["arrival_proxy"]))
        current = []
        for r in line:
            if current and t(r["arrival_proxy"]) > t(current[0]["arrival_proxy"]) + timedelta(hours=age_hours):
                batches.append((current, t(current[0]["arrival_proxy"]) + timedelta(hours=age_hours)))
                current = []
            current.append(r)
            if len(current) == size:
                batches.append((current, t(r["arrival_proxy"])))
                current = []
        if current:
            batches.append((current, t(current[0]["arrival_proxy"]) + timedelta(hours=age_hours)))
    out = []
    for members, trigger in batches:
        cost = max(m["job_minutes"] for m in members) + 10 * len(members)
        waits = [(trigger - t(m["arrival_proxy"])).total_seconds() / 60 for m in members]
        out.append({"prs": [m["pr"] for m in members], "cost": cost, "waits": waits,
                    "extra_gate": max(m["job_minutes"] for m in members) if len(members) > 1 else 0.0})
    return out


def pct(values, p):
    values = sorted(values)
    k = (len(values) - 1) * p
    lo, hi = int(k), min(int(k) + 1, len(values) - 1)
    return values[lo] + (values[hi] - values[lo]) * (k - lo)


def main():
    doc = json.load(open(sys.argv[1]))
    f = float(sys.argv[2])
    rows = doc["rows"]
    independent = sum(r["job_minutes"] for r in rows)
    result = {"independent_minutes": round(independent, 3), "measured_member_failure_rate": f, "scenarios": []}
    for s in doc["scenarios"]:
        batches = simulate(rows, s["size"], s["age_hours"])
        base = sum(b["cost"] for b in batches)
        stress = base + sum(b["extra_gate"] for b in batches)
        expected = base + sum((1 - (1 - f) ** len(b["prs"])) * b["extra_gate"] for b in batches)
        multi = [b for b in batches if len(b["prs"]) > 1]
        waits = [w for b in batches for w in b["waits"]]
        extra = sum(b["extra_gate"] for b in multi)
        breakeven = (independent - base) / extra if extra else None
        result["scenarios"].append({
            "size": s["size"], "age_hours": s["age_hours"],
            "gate_invocations": len(batches), "committed_gate_invocations": s["gate_invocations"],
            "model_no_recovery": round(base, 3), "committed_no_recovery": s["model_job_minutes_no_recovery"],
            "model_one_extra_gate_every_multi": round(stress, 3),
            "committed_one_extra_gate_every_multi": s["model_job_minutes_one_extra_gate_every_multi_batch"],
            "model_expected_at_measured_f": round(expected, 3),
            "change_vs_independent_pct_measured_f": round(100 * (expected - independent) / independent, 3),
            "breakeven_extra_gate_fraction": round(breakeven, 5) if breakeven is not None else None,
            "staging_wait_median_lower_min": round(sorted(waits)[(len(waits) - 1) // 2], 3),
            "staging_wait_median_interpolated_min": round(pct(waits, 0.5), 3),
            "staging_wait_p95_min": round(pct(waits, 0.95), 3),
            "committed_wait_median": s["staging_wait_median_minutes"], "committed_wait_p95": s["staging_wait_p95_minutes"],
        })
    json.dump(result, sys.stdout, indent=1)


if __name__ == "__main__":
    main()
