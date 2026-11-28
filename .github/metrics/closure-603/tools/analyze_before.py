"""SUPERSEDED by replay_compact.py (#642 review 7242767187): kept only because
it produced the committed before/ledger.json. It is NOT fail-closed: it skips
unknown SKUs in pricing, includes incomplete runs in aggregates, does not check
head, attempt bounds, terminal status or negative durations, and its carry key
includes the outcome. Do not use its output as evidence; use replay_compact.py.

DOD-10 Workstream C: price the 128 frozen BEFORE runs from their raw job pages.

Formulas (the committed replays' own, replay-portable-cost-20261128.mjs):
  allocated job   = a job row with a runner (runner_id not null/0)
  seconds         = completed_at - started_at
  billed minutes  = ceil(seconds / 60), per job (the provider's per-job rounding)
  SKU             = labels[0]
Carried executions: a re-run lists, under the new attempt, rows for the jobs it
did not re-execute. Those rows are deduplicated by EXECUTION identity
(name, started_at, completed_at, runner_id, conclusion), never by job id, so a
carried success is counted once, in the attempt that executed it.

Rates are the dated snapshot recorded in the committed tranche receipts and
#603 comment 7242112317 ("accessed Nov 28" 2026). docs.github.com is not
reachable from this session, so they are not re-retrieved here.

Usage: python3 -I analyze_before.py <raw dir> <frozen corrected costs> <tranche/retry receipts...>
"""
import collections
import glob
import json
import math
import os
import sys

STANDARD = {"ubuntu-24.04": 0.006, "ubuntu-24.04-arm": 0.005, "windows-2022": 0.010,
            "macos-15": 0.062, "macos-15-intel": 0.062}
NOMINAL_4CORE = {"ubuntu-24.04": 0.012, "ubuntu-24.04-arm": 0.008, "windows-2022": 0.022,
                 "macos-15": 0.062, "macos-15-intel": 0.062}
OS = {"ubuntu-24.04": "linux-x64", "ubuntu-24.04-arm": "linux-arm64", "windows-2022": "windows",
      "macos-15": "macos-arm64", "macos-15-intel": "macos-intel"}


def ts(value):
    from datetime import datetime
    return datetime.fromisoformat(value.replace("Z", "+00:00")).timestamp()


def run_ledger(directory):
    rows = [j for f in sorted(glob.glob(os.path.join(directory, "jobs-all-p*.json")))
            for j in json.load(open(f))["jobs"]]
    pages = sorted(glob.glob(os.path.join(directory, "jobs-all-p*.json")))
    total = json.load(open(pages[0]))["total_count"] if pages else None
    ids = [j["id"] for j in rows]
    seen, executions, carried, unallocated, unknown = {}, [], 0, 0, []
    for j in sorted(rows, key=lambda j: (j["run_attempt"], j["id"])):
        if not j.get("runner_id"):
            unallocated += 1
            continue
        key = (j["name"], j["started_at"], j["completed_at"], j["runner_id"], j["conclusion"])
        if key in seen:
            carried += 1
            continue
        seen[key] = j
        sku = (j.get("labels") or ["?"])[0]
        if sku not in STANDARD:
            unknown.append(sku)
        seconds = ts(j["completed_at"]) - ts(j["started_at"])
        executions.append({"sku": sku, "seconds": seconds, "attempt": j["run_attempt"],
                           "conclusion": j["conclusion"]})
    return {"rows": len(rows), "total_count": total, "unique_ids": len(set(ids)) == len(ids),
            "complete": total == len(rows), "attempts": sorted({j["run_attempt"] for j in rows}),
            "executions": executions, "carried": carried, "unallocated": unallocated,
            "unknown_sku": sorted(set(unknown))}


def price(executions, rates):
    return sum(math.ceil(e["seconds"] / 60) * rates[e["sku"]] for e in executions if e["sku"] in rates)


def main():
    raw, frozen_path, *receipts = sys.argv[1:]
    frozen = {r["id"]: r for r in json.load(open(frozen_path))["run_costs"]}
    verified = {}
    for path in receipts:
        for r in json.load(open(path)).get("results", []):
            if r.get("status", "").startswith("VERIFIED"):
                verified[r["id"]] = r
    index = json.load(open(os.path.join(raw, "index.json")))
    out, totals = [], collections.defaultdict(float)
    by_sku = collections.defaultdict(lambda: {"executions": 0, "seconds": 0.0, "billed_minutes": 0})
    for entry in index:
        rid = entry["run"]
        if entry.get("jobs") != "READ":
            out.append({"run": rid, "pr": entry["pr"], "status": "UNAVAILABLE", "error": entry.get("jobs_error")})
            continue
        led = run_ledger(os.path.join(raw, str(rid)))
        ex = led["executions"]
        seconds = sum(e["seconds"] for e in ex)
        row = {"run": rid, "pr": entry["pr"], "status": "READ" if led["complete"] and led["unique_ids"] else "INCOMPLETE",
               "meta": entry.get("meta"), "rows": led["rows"], "total_count": led["total_count"],
               "attempts": led["attempts"], "executions": len(ex), "carried_rows": led["carried"],
               "unallocated_rows": led["unallocated"], "unknown_sku": led["unknown_sku"],
               "seconds": seconds, "billed_minutes": sum(math.ceil(e["seconds"] / 60) for e in ex),
               "standard_usd": round(price(ex, STANDARD), 3), "nominal4core_usd": round(price(ex, NOMINAL_4CORE), 3)}
        f = frozen.get(rid)
        if f:
            row["frozen_minutes"] = f["job_minutes"]
            row["delta_minutes_vs_frozen"] = round(seconds / 60 - f["job_minutes"], 6)
        v = verified.get(rid)
        if v:
            row["tranche_seconds"] = v["seconds"]
            row["tranche_cost"] = v["cost"]
            row["matches_tranche"] = (abs(v["seconds"] - seconds) < 1e-6 and abs(v["cost"] - row["standard_usd"]) < 5e-4)
        for e in ex:
            g = by_sku[e["sku"]]
            g["executions"] += 1
            g["seconds"] += e["seconds"]
            g["billed_minutes"] += math.ceil(e["seconds"] / 60)
        for k in ("seconds", "billed_minutes", "standard_usd", "nominal4core_usd", "executions", "carried_rows", "unallocated_rows", "rows"):
            totals[k] += row[k]
        out.append(row)
    read = [r for r in out if r["status"] == "READ"]
    summary = {
        "runs": len(out), "read": len(read), "unavailable": [r["run"] for r in out if r["status"] == "UNAVAILABLE"],
        "incomplete": [r["run"] for r in out if r["status"] == "INCOMPLETE"],
        "multi_attempt_runs": [r["run"] for r in read if len(r["attempts"]) > 1],
        "totals": {k: (round(v, 3) if isinstance(v, float) else v) for k, v in totals.items()},
        "by_sku": {k: {**v, "seconds": round(v["seconds"], 3), "os": OS.get(k, "?"),
                       "standard_usd": round(v["billed_minutes"] * STANDARD.get(k, 0), 3),
                       "nominal4core_usd": round(v["billed_minutes"] * NOMINAL_4CORE.get(k, 0), 3)}
                   for k, v in sorted(by_sku.items())},
        "frozen_max_abs_delta_minutes": max((abs(r.get("delta_minutes_vs_frozen", 0)) for r in read), default=None),
        "tranche_checked": sum("matches_tranche" in r for r in read),
        "tranche_matched": sum(r.get("matches_tranche") is True for r in read),
        "rates": {"standard": STANDARD, "nominal4core": NOMINAL_4CORE,
                  "source": "dated snapshot recorded in tranche receipts and #603 7242112317 (accessed 2026-11-28); not re-retrieved"},
    }
    json.dump({"summary": summary, "runs": out}, sys.stdout, indent=1)


if __name__ == "__main__":
    main()
