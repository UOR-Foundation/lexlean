"""Temporal attribution of the frozen BEFORE exact-final-head allocation (#603 DOD-10b).

A SEPARATE VIEW; it does not rewrite the frozen baseline. Exact-final-head
attribution (every enumerated attempt of every run on a PR's final head,
whenever it ran) is not the same as premerge execution. For each allocated
execution [a, b) of a PR's runs and that PR's merge instant m:
    pre  = max(0, min(b, m) - a)
    post = max(0, b - max(a, m))
so pre + post = b - a exactly (conservation is checked per PR and in
aggregate against the frozen 5,266,241 s).

Executions are the replay's: allocated rows (runner_id > 0) deduplicated by
(run, name, canonical UTC start, canonical UTC end), carried successes once.

The four measurement scopes stay separate and are never compared across:
  1 exact-final-head allocation   all of it, whenever it ran (the frozen total)
  2 strictly premerge allocation  the pre portion only
  3 obligation-complete           2 plus OWED postmerge exact-tree / native
                                  validation; NOT derivable from timestamps:
                                  post-merge allocation is not automatically
                                  an obligation (reported as not computed)
  4 full development lifecycle    includes earlier revisions, recovery and
                                  regeneration; outside this extract (not
                                  computed)
Cost: minute-ceiling pricing applies to whole executions. A time-proportional
split of a crossing job is a MODELED allocation, not a second bill; this file
reports seconds only.

Usage: python3 -I temporal_scope.py <ci-before-pr50-runs.json> <before/jobs.jsonl>
Exit 1 on any refused input or failed control.
"""
import hashlib
import json
import statistics
import sys
from datetime import datetime, timezone

PINNED = {"frozen": "10e98355dbc6127e1e032af6ea8aa01be99b8c48cc3670bb229c52747cb7b420",
          "jobs": "49cc7d6810a99f318fa0593300413e84932838a7e5b8764ac2dba6129ef20cca"}
FROZEN_SECONDS = 5266241


class Refused(Exception):
    pass


def ts(value, where):
    if not isinstance(value, str):
        raise Refused(f"{where}: missing timestamp")
    parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if parsed.tzinfo is None:
        raise Refused(f"{where}: {value!r} has no time zone")
    return parsed.astimezone(timezone.utc)


def split(a, b, m):
    if b < a:
        raise Refused(f"negative interval {a}..{b}")
    pre = max(0.0, (min(b, m) - a).total_seconds())
    post = max(0.0, (b - max(a, m)).total_seconds())
    return pre, post


def attribute(inventory, jobs):
    run_pr, pr_info = {}, {}
    for row in inventory["rows"]:
        pr_info[row["number"]] = row
        for run in row["runs"]:
            run_pr[run["id"]] = (row["number"], run)
    seen, out = set(), {}
    linked = set()
    for j in sorted(jobs, key=lambda j: (j["run_id"], j["run_attempt"], j["id"])):
        if j["run_id"] not in run_pr:
            raise Refused(f"job {j['id']} names run {j['run_id']} outside the inventory")
        linked.add(j["run_id"])
        if not j.get("runner_id"):
            continue
        a = ts(j["started_at"], f"job {j['id']} start")
        b = ts(j["completed_at"], f"job {j['id']} end")
        key = (j["run_id"], j["name"], a, b)
        if key in seen:
            continue
        seen.add(key)
        pr, run = run_pr[j["run_id"]]
        m = ts(pr_info[pr]["merged_at"], f"PR {pr} merged_at")
        pre, post = split(a, b, m)
        o = out.setdefault(pr, {"pre": 0.0, "post": 0.0, "total": 0.0, "jobs": 0, "before": 0, "cross": 0, "after": 0,
                                "post_by_event": {}})
        total = (b - a).total_seconds()
        o["pre"] += pre
        o["post"] += post
        o["total"] += total
        o["jobs"] += 1
        kind = "before" if b <= m else "after" if a >= m else "cross"
        o[kind] += 1
        if kind == "cross":
            o["cross_pre"] = o.get("cross_pre", 0.0) + pre
            o["cross_post"] = o.get("cross_post", 0.0) + post
        if post:
            ev = f"{run['event']}:{run['name']}"
            o["post_by_event"][ev] = o["post_by_event"].get(ev, 0.0) + post
    return out, pr_info, linked, set(run_pr)


def controls():
    out = []
    m = datetime(2026, 1, 1, 12, tzinfo=timezone.utc)

    def at(h, mi=0):
        return datetime(2026, 1, 1, h, mi, tzinfo=timezone.utc)

    def check(name, ok, **kw):
        out.append({"control": name, "ok": bool(ok), **kw})

    check("entirely before merge is all pre", split(at(10), at(11), m) == (3600.0, 0.0))
    check("entirely after merge is all post", split(at(13), at(14), m) == (0.0, 3600.0))
    check("crossing merge splits exactly", split(at(11, 30), at(12, 15), m) == (1800.0, 900.0))
    check("ending exactly at merge is all pre", split(at(11), at(12), m) == (3600.0, 0.0))
    check("starting exactly at merge is all post", split(at(12), at(13), m) == (0.0, 3600.0))
    check("zero duration contributes nothing", split(at(12), at(12), m) == (0.0, 0.0))
    for name, fn in (("negative duration is refused", lambda: split(at(13), at(12), m)),
                     ("missing timestamp is refused", lambda: ts(None, "x")),
                     ("naive timestamp is refused", lambda: ts("2026-01-01T00:00:00", "x"))):
        try:
            fn()
            check(name, False)
        except Refused:
            check(name, True)
    return out


def main():
    raws = {"frozen": open(sys.argv[1], "rb").read(), "jobs": open(sys.argv[2], "rb").read()}
    digests = {k: hashlib.sha256(v).hexdigest() for k, v in raws.items()}
    checks = controls()
    try:
        for k, d in digests.items():
            if d != PINNED[k]:
                raise Refused(f"{k} is {d}, pinned {PINNED[k]}")
        inventory = json.loads(raws["frozen"])
        jobs = [json.loads(line) for line in raws["jobs"].decode().splitlines() if line.strip()]
        per, pr_info, linked, all_runs = attribute(inventory, jobs)
    except Refused as error:
        print(f"REFUSED {error}", file=sys.stderr)
        sys.exit(1)
    conserved = all(abs(o["pre"] + o["post"] - o["total"]) < 1e-6 for o in per.values())
    total = sum(o["total"] for o in per.values())
    pre = sum(o["pre"] for o in per.values())
    post = sum(o["post"] for o in per.values())
    checks += [{"control": "per-PR conservation pre + post = total", "ok": conserved},
               {"control": "aggregate reconciles with the frozen 5,266,241 s", "ok": round(total) == FROZEN_SECONDS, "total": total},
               {"control": "every PR with allocation is in the frozen inventory and every allocated PR is counted",
                "ok": set(per) <= set(pr_info), "prs_with_allocation": len(per), "inventory_prs": len(pr_info)}]
    by_base = {}
    for n, row in pr_info.items():
        o = per.get(n, {"pre": 0.0, "post": 0.0})
        b = by_base.setdefault(row["base_branch"], {"prs": 0, "prs_with_post": 0, "pre_s": 0.0, "post_s": 0.0})
        b["prs"] += 1
        b["prs_with_post"] += o["post"] > 0
        b["pre_s"] += o["pre"]
        b["post_s"] += o["post"]
    for b in by_base.values():
        b["post_share_pct"] = round(100 * b["post_s"] / (b["pre_s"] + b["post_s"]), 2) if b["pre_s"] + b["post_s"] else 0.0
    events = {}
    for o in per.values():
        for ev, v in o["post_by_event"].items():
            events[ev] = events.get(ev, 0.0) + v
    exact = [per.get(n, {"total": 0.0})["total"] / 60 for n in pr_info]
    strict = [per.get(n, {"pre": 0.0})["pre"] / 60 for n in pr_info]
    result = {
        "schema": "lexlean/closure-603-temporal-scope/1", "inputs_sha256": digests,
        "scopes": {
            "1_exact_final_head_allocation_s": total,
            "2_strictly_premerge_allocation_s": pre,
            "3_obligation_complete": "not computed: owed postmerge exact-tree/native obligations are not derivable from timestamps",
            "4_full_development_lifecycle": "not computed: earlier revisions, recovery and regeneration are outside this extract"},
        "after_merge_portion_of_exact_head_s": post,
        "after_merge_share_pct": round(100 * post / total, 2),
        "jobs": {k: sum(o[k] for o in per.values()) for k in ("jobs", "before", "cross", "after")},
        "crossing_jobs_split_s": {"pre": sum(o.get("cross_pre", 0.0) for o in per.values()),
                                  "post": sum(o.get("cross_post", 0.0) for o in per.values())},
        "prs": len(pr_info), "prs_with_post_merge_allocation": sum(1 for o in per.values() if o["post"] > 0),
        "median_per_pr_min": {"exact_final_head": round(statistics.median(exact), 3),
                              "strictly_premerge": round(statistics.median(strict), 3)},
        "by_base": dict(sorted(by_base.items())),
        "post_merge_seconds_by_event_workflow": dict(sorted(events.items())),
        "inventory_runs": len(all_runs), "runs_with_job_rows": len(linked),
        "runs_without_job_rows": len(all_runs) - len(linked),
        "controls": checks,
        "limitations": ["a run's event type is not a temporal boundary",
                        "post-merge allocation is not automatically an owed obligation",
                        "seconds only; minute-ceiling cost applies to whole executions"],
    }
    json.dump(result, sys.stdout, indent=1, sort_keys=True)
    sys.stdout.write("\n")
    if not all(c["ok"] for c in checks):
        sys.exit(1)


if __name__ == "__main__":
    main()
