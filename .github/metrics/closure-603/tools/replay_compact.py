"""Fail-closed offline replay of the committed compact job extracts (#603 DOD-10a).

No network. Reads a compact per-job extract (jobs.jsonl), the fetch index that
recorded how many rows the provider listed for each run, and the frozen run
inventory, and either prints one validated aggregate or refuses with the
first boundary it crossed. It never sums a partial input, never prices an
unknown runner at zero, and never treats a missing run as an empty one.

Checks (each has a planted negative control in --self-test):
  membership   the extract's runs are exactly the frozen inventory's
  pages        each run's row count equals the provider total in the index,
               and the page count equals ceil(total / per_page)
  identity     each row's run_id is its run's, and its head_sha the run's head
  attempt      run_attempt is a positive integer no higher than the run's
               frozen attempt count
  terminal     every row is completed with a known conclusion
  unique       no job id occurs twice
  sku          an allocated row's first label has a dated rate
  duration     an allocated row's completed_at is not before its started_at
  unallocated  a row without a runner is skipped or cancelled and is never
               allocation; a cancelled row's positive interval is queue time,
               reported apart; negative intervals (a provider inconsistency on
               rows that never ran) are counted, never used
  carry        a row identical in (name, labels, runner, start, completion,
               conclusion) to one in an EARLIER attempt is a carried success
               and is counted once; an identical row within the same attempt,
               or a carried non-success, is ambiguous and refused
  expected     when --expect is given, the totals must equal it exactly

Rates are the provider's published standard private per-minute rates,
independently re-verified 2026-11-28 by the #603 review lane at
https://docs.github.com/en/billing/reference/actions-runner-pricing (this
session could not reach that host). Costs are policy-derived equivalents
for a private repository, not invoices; this repository is public and its
standard runners are free.

Usage:
  python3 -I replay_compact.py replay <jobs.jsonl> <fetch-index.json> <frozen-runs.json> [--expect expected.json]
  python3 -I replay_compact.py --self-test <jobs.jsonl> <fetch-index.json> <frozen-runs.json>
"""
import copy
import json
import math
import sys
from datetime import datetime

RATE_DATE = "2026-11-28"
STANDARD = {"ubuntu-24.04": 0.006, "ubuntu-24.04-arm": 0.005, "windows-2022": 0.010,
            "macos-15": 0.062, "macos-15-intel": 0.062}
NOMINAL_4CORE = {"ubuntu-24.04": 0.012, "ubuntu-24.04-arm": 0.008, "windows-2022": 0.022,
                 "macos-15": 0.062, "macos-15-intel": 0.062}
CONCLUSIONS = {"success", "failure", "cancelled", "skipped"}


class Refused(Exception):
    pass


def require(condition, boundary, detail):
    if not condition:
        raise Refused(f"{boundary}: {detail}")


def ts(value):
    return datetime.fromisoformat(value.replace("Z", "+00:00")).timestamp()


def frozen_runs(doc):
    """{run_id: (head_sha, attempts)} from either inventory format."""
    out = {}
    if "rows" in doc:  # ci-before-pr50-runs.json
        for row in doc["rows"]:
            for run in row["runs"]:
                require(run["id"] not in out, "membership", f"run {run['id']} twice in the inventory")
                out[run["id"]] = (run["head_sha"], run["run_attempt"])
    else:  # lifecycle runs.json
        for run in doc["selected"]:
            require(run["id"] not in out, "membership", f"run {run['id']} twice in the inventory")
            out[run["id"]] = (run["head_sha"], run["run_attempt"])
    return out


def replay(rows, index, frozen):
    inventory = frozen_runs(frozen)
    entries = {}
    for e in index:
        require(e["run"] not in entries, "membership", f"run {e['run']} twice in the index")
        entries[e["run"]] = e
    require(set(entries) == set(inventory), "membership",
            f"index runs differ from the inventory: missing {sorted(set(inventory) - set(entries))[:5]}, "
            f"extra {sorted(set(entries) - set(inventory))[:5]}")
    by_run = {}
    seen_ids = set()
    for j in rows:
        require(j["id"] not in seen_ids, "unique", f"job {j['id']} twice")
        seen_ids.add(j["id"])
        require(j["run_id"] in inventory, "membership", f"job {j['id']} names run {j['run_id']} outside the inventory")
        by_run.setdefault(j["run_id"], []).append(j)
    totals = {"runs": len(inventory), "enumerated_attempts": 0, "represented_attempts": 0,
              "empty_runs": 0, "empty_attempts": [], "rows": 0, "executions": 0, "carried": 0,
              "unallocated": 0, "queue_wait_seconds": 0, "unallocated_negative_interval_rows": 0,
              "unallocated_min_interval_seconds": 0, "seconds": 0, "billed_minutes": 0,
              "standard_usd": 0.0, "nominal4core_usd": 0.0, "by_sku": {}}
    for run_id, (head, attempts) in sorted(inventory.items()):
        e = entries[run_id]
        require(e.get("jobs") == "READ", "pages", f"run {run_id} job pages not read: {e.get('jobs')}")
        got = by_run.get(run_id, [])
        require(len(got) == e["total_count"], "pages",
                f"run {run_id} has {len(got)} rows, the provider listed {e['total_count']}")
        per = e.get("per_page") or 50
        require(e["pages"] == max(1, math.ceil(e["total_count"] / per)), "pages",
                f"run {run_id} recorded {e['pages']} pages for {e['total_count']} rows at {per}")
        require(isinstance(attempts, int) and attempts >= 1, "attempt", f"run {run_id} frozen attempt {attempts!r}")
        totals["enumerated_attempts"] += attempts
        if not got:
            totals["empty_runs"] += 1
        represented = set()
        executed = {}
        for j in sorted(got, key=lambda j: (j["run_attempt"], j["id"])):
            a = j["run_attempt"]
            require(isinstance(a, int) and not isinstance(a, bool) and 1 <= a <= attempts, "attempt",
                    f"job {j['id']} attempt {a!r} outside 1..{attempts}")
            require(j["head_sha"] == head, "identity", f"job {j['id']} head {j['head_sha']} is not run {run_id}'s {head}")
            require(j["status"] == "completed" and j["conclusion"] in CONCLUSIONS, "terminal",
                    f"job {j['id']} is {j['status']}/{j['conclusion']}")
            represented.add(a)
            totals["rows"] += 1
            if not j.get("runner_id"):
                require(j["conclusion"] in ("skipped", "cancelled"), "unallocated",
                        f"job {j['id']} has no runner but concluded {j['conclusion']}")
                totals["unallocated"] += 1
                # A row without a runner never executed, so its timestamps are
                # not allocation evidence either way: the provider gives many
                # such rows a completion before their start (-1 s to -8,423 s
                # observed). A cancelled row's positive interval is the time it
                # waited for a runner (queue); a negative one is recorded as a
                # provider inconsistency, never as negative queue time.
                if j.get("started_at") and j.get("completed_at"):
                    wait = ts(j["completed_at"]) - ts(j["started_at"])
                    if wait < 0:
                        totals["unallocated_negative_interval_rows"] += 1
                        totals["unallocated_min_interval_seconds"] = min(totals["unallocated_min_interval_seconds"], wait)
                    elif j["conclusion"] == "cancelled":
                        totals["queue_wait_seconds"] += wait
                continue
            # The execution identity excludes the outcome: one runner, one job
            # name and one exact interval are one execution, so a repeat with a
            # different outcome is ambiguous, not a second execution.
            key = (j["name"], tuple(j["labels"] or []), j["runner_id"], j["started_at"], j["completed_at"])
            if key in executed:
                first_attempt, first_conclusion = executed[key]
                require(first_attempt < a, "carry", f"job {j['id']} repeats an execution within attempt {a}")
                require(j["conclusion"] == "success" and first_conclusion == "success", "carry",
                        f"job {j['id']} carries {first_conclusion} as {j['conclusion']}")
                totals["carried"] += 1
                continue
            executed[key] = (a, j["conclusion"])
            sku = (j["labels"] or [None])[0]
            require(sku in STANDARD and sku in NOMINAL_4CORE, "sku", f"job {j['id']} runner {sku!r} has no dated rate")
            seconds = ts(j["completed_at"]) - ts(j["started_at"])
            require(seconds >= 0, "duration", f"job {j['id']} duration {seconds}")
            minutes = math.ceil(seconds / 60)
            totals["executions"] += 1
            totals["seconds"] += seconds
            totals["billed_minutes"] += minutes
            totals["standard_usd"] += minutes * STANDARD[sku]
            totals["nominal4core_usd"] += minutes * NOMINAL_4CORE[sku]
            g = totals["by_sku"].setdefault(sku, {"executions": 0, "seconds": 0, "billed_minutes": 0})
            g["executions"] += 1
            g["seconds"] += seconds
            g["billed_minutes"] += minutes
        totals["represented_attempts"] += len(represented)
        for a in range(1, attempts + 1):
            if got and a not in represented:
                totals["empty_attempts"].append({"run": run_id, "attempt": a})
    require(sum(len(v) for v in by_run.values()) == len(rows), "membership", "rows outside the inventory")
    totals["standard_usd"] = round(totals["standard_usd"], 3)
    totals["nominal4core_usd"] = round(totals["nominal4core_usd"], 3)
    totals["rate_date"] = RATE_DATE
    return totals


def expect(totals, expected):
    for key, value in expected.items():
        require(totals.get(key) == value, "expected", f"{key} is {totals.get(key)!r}, expected {value!r}")


def self_test(rows, index, frozen):
    good = replay(rows, index, frozen)
    pick = next(j for j in rows if j.get("runner_id"))
    multi = next((r for r, (h, a) in frozen_runs(frozen).items() if a > 1), None)
    carried = None
    seen = {}
    for j in sorted(rows, key=lambda j: (j["run_id"], j["run_attempt"], j["id"])):
        if not j.get("runner_id"):
            continue
        k = (j["run_id"], j["name"], tuple(j["labels"] or []), j["runner_id"], j["started_at"], j["completed_at"])
        if k in seen:
            carried = j
            break
        seen[k] = j
    idle = next(j for j in rows if not j.get("runner_id"))

    def mutate_row(match, change):
        def apply(r, i, f):
            for j in r:
                if j["id"] == match["id"]:
                    change(j)
                    break
        return apply

    plants = [
        ("missing run", "membership", lambda r, i, f: i.pop(0)),
        ("extra run", "membership", lambda r, i, f: i.append({**i[0], "run": 1})),
        ("duplicate run in the index", "membership", lambda r, i, f: i.append(copy.deepcopy(i[0]))),
        ("missing row", "pages", lambda r, i, f: r.remove(next(j for j in r if j["id"] == pick["id"]))),
        ("short page count", "pages", lambda r, i, f: next(e for e in i if e["run"] == pick["run_id"]).update(pages=999)),
        ("unread run", "pages", lambda r, i, f: next(e for e in i if e["run"] == pick["run_id"]).update(jobs="UNAVAILABLE")),
        ("duplicate job", "unique", lambda r, i, f: r.append(copy.deepcopy(pick))),
        ("wrong head", "identity", mutate_row(pick, lambda j: j.update(head_sha="0" * 40))),
        ("zero attempt", "attempt", mutate_row(pick, lambda j: j.update(run_attempt=0))),
        ("foreign attempt", "attempt", mutate_row(pick, lambda j: j.update(run_attempt=99))),
        ("boolean attempt", "attempt", mutate_row(pick, lambda j: j.update(run_attempt=True))),
        ("nonterminal job", "terminal", mutate_row(pick, lambda j: j.update(status="in_progress"))),
        ("unknown SKU", "sku", mutate_row(pick, lambda j: j.update(labels=["self-hosted-unknown"]))),
        ("negative duration", "duration", mutate_row(pick, lambda j: j.update(completed_at="2000-01-01T00:00:00Z"))),
        ("unallocated success", "unallocated", mutate_row(idle, lambda j: j.update(conclusion="success"))),
        ("carried failure", "carry", mutate_row(carried, lambda j: j.update(conclusion="failure"))),
        ("same-attempt repeat", "carry", lambda r, i, f: (
            r.append({**copy.deepcopy(pick), "id": 1}),
            next(e for e in i if e["run"] == pick["run_id"]).update(
                total_count=next(e for e in i if e["run"] == pick["run_id"])["total_count"] + 1))),
        ("altered total", "expected", None),
    ]
    refused, not_applicable = [], []
    for name, boundary, change in plants:
        if name == "carried failure" and carried is None:
            not_applicable.append({"plant": name, "reason": "no carried execution in this dataset"})
            continue
        r, i, f = copy.deepcopy(rows), copy.deepcopy(index), copy.deepcopy(frozen)
        try:
            if change is None:
                expect(replay(r, i, f), {"seconds": good["seconds"] + 1})
            else:
                change(r, i, f)
                replay(r, i, f)
        except Refused as error:
            got = str(error).split(":", 1)[0]
            if got != boundary:
                raise SystemExit(f"plant {name!r} refused at {got!r}, expected {boundary!r}: {error}")
            refused.append({"plant": name, "refused": str(error)})
            continue
        raise SystemExit(f"plant {name!r} was ACCEPTED")
    return {"baseline": {k: good[k] for k in ("runs", "rows", "executions", "seconds", "standard_usd")},
            "multi_attempt_run_present": multi, "refused": refused, "not_applicable": not_applicable}


def main():
    mode, jobs, index, frozen = sys.argv[1:5]
    rows = [json.loads(line) for line in open(jobs) if line.strip()]
    idx = json.load(open(index))
    fro = json.load(open(frozen))
    try:
        if mode == "--self-test":
            print(json.dumps(self_test(rows, idx, fro), indent=1))
            return
        totals = replay(rows, idx, fro)
        if "--expect" in sys.argv:
            expect(totals, json.load(open(sys.argv[sys.argv.index("--expect") + 1])))
        print(json.dumps(totals, indent=1, sort_keys=True))
    except Refused as error:
        print(f"REFUSED {error}", file=sys.stderr)
        sys.exit(2)


if __name__ == "__main__":
    main()
