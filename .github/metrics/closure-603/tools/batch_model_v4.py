"""DOD-8 batching cost sensitivity (#603), v4: elapsed-time overlap for speculation.

Supersedes batch_model_v3.py for SPECULATION ONLY. The batch strategies, the
matched Scenario draws, the seeds and every v3 control are carried over
unchanged, so v4 reproduces v3's batch cells byte for byte.

Why v4 (#642 reviews 7243724610 and 7243753016; #603 7243722874 and
7243754769): v3's speculative() set a gate's finish to arrival + solo(r),
where solo(r) is the gate's AGGREGATE allocated runner-minutes plus
preflight. That is compute, not elapsed time: a CI matrix runs its jobs
concurrently. v4 keeps compute (what a rerun costs) and elapsed windows (when
a gate was in flight) as SEPARATE inputs, and the edge set never depends on
compute.

Overlap edges (same release line, ordered by (arrival, PR); each member and
its next two):
  aggregate_runner_proxy  arrival(v) < arrival(u) + solo(u)   (v3, history)
  elapsed_span_proxy      arrival(v) < arrival(u) + span(u), with span(u) the
                          length of u's historical allocated envelope
  historical_interval     u's and v's historical allocated envelopes (first
                          allocated start to last allocated completion over
                          the PR's CI and reproduction runs) intersect,
                          half-open: max(start) < min(end)
  historical_job_pairs    corroboration: some allocated job interval of u
                          intersects some allocated job interval of v,
                          half-open (must equal historical_interval here)
Historical overlap is NOT speculative eligibility, invalidation causality or
a queue forecast: two selected reproduction workflows predate the CI arrival
proxy, and three selected pairs include a retry.

Charging (separate sensitivity assumptions): per_edge and coalesced, see
speculative(). Analytic ratio-of-means increments are reported beside Monte
Carlo, under: independent marginal defect p, one repair per failed member,
zero postmerge, equal proportional infrastructure expectation:
  per_edge:  sum_v c(v) n(v) p / ((1+p) B)
  coalesced: sum_v c(v) (1 - (1-p)^n(v)) / ((1+p) B)
with c(v) = solo(v), n(v) = flagged incoming edges, B = sum solo.

Inputs: the committed sensitivity (selected arrivals, job minutes, ci_run,
repro_run) and the committed BEFORE compact extract (allocated job
intervals: runner_id > 0). Timestamps must carry a zone and are compared as
canonical UTC datetimes.

Fixed evidence only: both inputs must equal their pinned SHA-256 (PINNED);
every selected ci_run and repro_run must contribute at least one allocated
interval. This is not a generic ingestion tool.

Usage: python3 -I batch_model_v4.py <sensitivity.json> <before/jobs.jsonl> [trials]
Exit 1 if any control fails or an input is refused.
"""
import hashlib
import json
import random
import sys
from datetime import datetime, timedelta, timezone

PREFLIGHT = 10.0  # minutes per member, the committed sensitivity's own
POST_DEFAULT = 507.3  # measured postmerge Intel run of c9e05139 (30,437 s)


def t(value):
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def lines(rows):
    out = {}
    for r in rows:
        out.setdefault(r["release"], []).append(r)
    return {k: sorted(v, key=lambda r: t(r["arrival_proxy"])) for k, v in sorted(out.items())}


def batches(rows, size, age_hours):
    out = []
    for line in lines(rows).values():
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


class Scenario:
    """One trial's exogenous draws, shared by every strategy."""

    def __init__(self, seed, rows, prm):
        self.seed, self.prm = seed, prm
        self.fail = {}
        for line in lines(rows).values():
            prev = None
            for r in line:
                if prev is not None and self.u(f"rho:{r['pr']}") < prm["rho"]:
                    self.fail[r["pr"]] = self.fail[prev]
                else:
                    self.fail[r["pr"]] = self.u(f"det:{r['pr']}") < prm["p_det"]
                prev = r["pr"]
        self.urgent = {r["pr"] for r in rows if self.u(f"urgent:{r['pr']}") < prm["urgent"]}

    def u(self, key):
        return random.Random(f"{self.seed}|{key}").random()

    def gate(self, key, minutes):
        return minutes + (minutes * self.prm["r_infra"] if self.u(f"infra:{key}") < self.prm["p_infra"] else 0.0)


def solo(r):
    return r["job_minutes"] + PREFLIGHT


def direct_member(s, r):
    cost = s.gate(f"solo:{r['pr']}:0", solo(r))
    if s.fail[r["pr"]]:
        cost += s.gate(f"solo:{r['pr']}:1", solo(r))
    return cost + s.prm["post"]


def direct(s, rows):
    return sum(direct_member(s, r) for r in rows), [0.0] * len(rows), []


def batched(s, rows, size, age):
    prm = s.prm
    cost, all_waits, batched_waits = 0.0, [], []
    for r in rows:
        if r["pr"] in s.urgent:
            cost += direct_member(s, r)
            all_waits.append(0.0)
    normal = [r for r in rows if r["pr"] not in s.urgent]
    for members, trigger in batches(normal, size, age):
        waits = [(trigger - t(m["arrival_proxy"])).total_seconds() / 60 for m in members]
        all_waits += waits
        batched_waits += waits
        first = members[0]["pr"]
        if len(members) == 1 or s.u(f"conf:{first}") < prm["p_conf"]:
            cost += sum(direct_member(s, m) for m in members)
            continue
        composite = max(m["job_minutes"] for m in members) + PREFLIGHT * len(members)
        cost += s.gate(f"comp:{first}:0", composite)
        if s.u(f"inval:{first}") < prm["p_inval"]:
            cost += s.gate(f"comp:{first}:1", composite)
        if any(s.fail[m["pr"]] for m in members):
            cost += sum(direct_member(s, m) for m in members)
        else:
            cost += prm["post"] * (1 if prm["post_per"] == "batch" else len(members))
    return cost, all_waits, batched_waits


def speculative_v3(s, rows):
    """v3's speculation, kept for history: the overlap test adds the AGGREGATE
    runner-minutes of a gate to its arrival, a dimensional mismatch (a matrix
    runs its jobs concurrently). Equivalent to speculative(s, rows,
    edges["aggregate_runner_proxy"], "per_edge")."""
    cost = 0.0
    for line in lines(rows).values():
        for i, r in enumerate(line):
            cost += direct_member(s, r)
            if s.fail[r["pr"]]:
                finish = t(r["arrival_proxy"]) + timedelta(minutes=solo(r))
                for later in line[i + 1:i + 3]:
                    if t(later["arrival_proxy"]) < finish:
                        cost += s.gate(f"spec:{r['pr']}:{later['pr']}", solo(later))
    return cost, [0.0] * len(rows), []


def speculative(s, rows, edges, charging):
    """Direct gating plus speculative reruns over a FIXED edge set.

    per_edge   every failed predecessor of an edge charges one full successor
               gate (distinct replacement work per invalidation)
    coalesced  a successor with at least one failed predecessor is charged
               one full gate (invalidations coalesce if it did not restart
               between them)
    Neither is a queue forecast or a physical bound."""
    cost = sum(direct_member(s, r) for r in rows)
    by_pr = {r["pr"]: r for r in rows}
    if charging == "per_edge":
        for u, v in sorted(edges):
            if s.fail[u]:
                cost += s.gate(f"spec:{u}:{v}", solo(by_pr[v]))
    elif charging == "coalesced":
        hit = sorted({v for u, v in edges if s.fail[u]})
        for v in hit:
            cost += s.gate(f"spec:*:{v}", solo(by_pr[v]))
    else:
        raise ValueError(charging)
    return cost, [0.0] * len(rows), []


def run_strategy(name, s, rows):
    if name == "direct":
        return direct(s, rows)
    if name == "speculative":  # v3 history
        return speculative_v3(s, rows)
    if isinstance(name, tuple) and name[0] == "spec":
        return speculative(s, rows, name[1], name[2])
    return batched(s, rows, *name)


def percentile(values, p):
    if not values:
        return 0.0
    v = sorted(values)
    k = (len(v) - 1) * p
    lo = int(k)
    hi = min(lo + 1, len(v) - 1)
    return v[lo] + (v[hi] - v[lo]) * (k - lo)


def cell(rows, prm, strategy, trials, seed):
    rel, wins, ties, sum_c, sum_d, waits_all, waits_batched = [], 0, 0, 0.0, 0.0, [], []
    for n in range(trials):
        s = Scenario(f"{seed}:{n}", rows, prm)
        d, _, _ = direct(s, rows)
        c, wa, wb = run_strategy(strategy, s, rows)
        rel.append(c / d - 1)
        wins += c < d - 1e-9
        ties += abs(c - d) <= 1e-9
        sum_c += c
        sum_d += d
        waits_all += wa
        waits_batched += wb
    return {"mean_of_ratios_pct": round(100 * sum(rel) / trials, 2),
            "ratio_of_means_pct": round(100 * (sum_c / sum_d - 1), 2),
            "p05_pct": round(100 * percentile(rel, 0.05), 2),
            "p95_pct": round(100 * percentile(rel, 0.95), 2),
            "win": round(wins / trials, 3), "tie": round(ties / trials, 3),
            "loss": round((trials - wins - ties) / trials, 3),
            "wait_all_mean_min": round(sum(waits_all) / len(waits_all), 1) if waits_all else 0.0,
            "wait_all_p95_min": round(percentile(waits_all, 0.95), 1),
            "wait_batched_mean_min": round(sum(waits_batched) / len(waits_batched), 1) if waits_batched else 0.0,
            "wait_batched_p95_min": round(percentile(waits_batched, 0.95), 1)}




class Refused(Exception):
    pass


# The fixed evidence this model is defined over (#603 7244218966 verified
# both independently). A different input is refused, not silently modeled.
PINNED = {"sensitivity": "f4e50cabff6189625ba98f3d22b9a30d0ea15268fc8aa48caffbe8218e4e3714",
          "jobs": "49cc7d6810a99f318fa0593300413e84932838a7e5b8764ac2dba6129ef20cca"}


def bind(raws):
    got = {k: hashlib.sha256(v).hexdigest() for k, v in raws.items()}
    for k, digest in got.items():
        if digest != PINNED[k]:
            raise Refused(f"{k} is {digest}, pinned {PINNED[k]}")
    return got


def aware(value, where):
    if not isinstance(value, str):
        raise Refused(f"{where}: {value!r} is not a timestamp string")
    parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if parsed.tzinfo is None:
        raise Refused(f"{where}: {value!r} has no time zone")
    return parsed.astimezone(timezone.utc)


def overlaps(a, b):
    """Half-open intersection of two (start, end) windows."""
    return max(a[0], b[0]) < min(a[1], b[1])


def windows_from_jobs(rows, jobs):
    """{pr: {"envelope": (start, end), "intervals": [...]}} over allocated jobs
    (runner_id > 0) of the PR's CI and reproduction runs."""
    runs = {}
    for r in rows:
        for key in ("ci_run", "repro_run"):
            runs.setdefault(r[key], set()).add(r["pr"])
    out = {r["pr"]: [] for r in rows}
    covered = {run: 0 for run in runs}
    for j in jobs:
        if j["run_id"] in runs and isinstance(j.get("runner_id"), int) and not isinstance(j["runner_id"], bool) and j["runner_id"] > 0:
            covered[j["run_id"]] += 1
            a = aware(j["started_at"], f"job {j['id']} started_at")
            b = aware(j["completed_at"], f"job {j['id']} completed_at")
            if b < a:
                raise Refused(f"job {j['id']} negative interval")
            for pr in runs[j["run_id"]]:
                out[pr].append((a, b))
    # Every selected CI and reproduction run must contribute: a missing leg
    # would silently shorten a window instead of failing.
    for r in rows:
        for key in ("ci_run", "repro_run"):
            if not covered[r[key]]:
                raise Refused(f"PR {r['pr']}: {key} {r[key]} has no allocated job interval")
    result = {}
    for pr, ivs in out.items():
        if not ivs:
            raise Refused(f"PR {pr}: no allocated job interval")
        result[pr] = {"envelope": (min(a for a, _ in ivs), max(b for _, b in ivs)), "intervals": sorted(set(ivs))}
    return result


def ordered_lines(rows):
    prs = [r["pr"] for r in rows]
    for pr in prs:
        if not (isinstance(pr, int) and not isinstance(pr, bool) and pr > 0):
            raise Refused(f"PR id {pr!r} is not a positive integer")
    if len(set(prs)) != len(prs):
        raise Refused("duplicate PR id")
    out = {}
    for r in rows:
        out.setdefault(r["release"], []).append(r)
    return {k: sorted(v, key=lambda r: (aware(r["arrival_proxy"], f"PR {r['pr']} arrival"), r["pr"]))
            for k, v in sorted(out.items())}


def edge_sets(rows, windows):
    """The four overlap definitions over same-line next-two relationships."""
    sets = {"aggregate_runner_proxy": set(), "elapsed_span_proxy": set(),
            "historical_interval": set(), "historical_job_pairs": set()}
    relationships = 0
    for line in ordered_lines(rows).values():
        for i, u in enumerate(line):
            au = aware(u["arrival_proxy"], "arrival")
            wu = windows[u["pr"]]
            span = wu["envelope"][1] - wu["envelope"][0]
            for v in line[i + 1:i + 3]:
                relationships += 1
                av = aware(v["arrival_proxy"], "arrival")
                wv = windows[v["pr"]]
                e = (u["pr"], v["pr"])
                if av < au + timedelta(minutes=solo(u)):
                    sets["aggregate_runner_proxy"].add(e)
                if av < au + span:
                    sets["elapsed_span_proxy"].add(e)
                if overlaps(wu["envelope"], wv["envelope"]):
                    sets["historical_interval"].add(e)
                if any(overlaps(x, y) for x in wu["intervals"] for y in wv["intervals"]):
                    sets["historical_job_pairs"].add(e)
    return sets, relationships


def analytic(rows, edges, p):
    cost = {r["pr"]: solo(r) for r in rows}
    base = sum(cost.values())
    indeg = {}
    for _, v in edges:
        indeg[v] = indeg.get(v, 0) + 1
    per_edge = sum(cost[v] * n * p for v, n in indeg.items()) / ((1 + p) * base)
    coalesced = sum(cost[v] * (1 - (1 - p) ** n) for v, n in indeg.items()) / ((1 + p) * base)
    return {"per_edge_pct": round(100 * per_edge, 3), "coalesced_pct": round(100 * coalesced, 3)}


def describe(edges):
    indeg = {}
    for _, v in edges:
        indeg[v] = indeg.get(v, 0) + 1
    return {"edges": len(edges), "successors": len(indeg),
            "successors_with_two_predecessors": sum(1 for n in indeg.values() if n >= 2),
            "list": [list(e) for e in sorted(edges)]}


def temporal_controls():
    """Synthetic exact controls for the overlap predicate and charging."""
    out = []

    def check(name, ok, **detail):
        out.append({"control": name, "ok": bool(ok), **detail})

    def mk(pr, release, arrival_min, minutes):
        return {"pr": pr, "release": release, "job_minutes": minutes - PREFLIGHT,
                "arrival_proxy": (datetime(2026, 1, 1, tzinfo=timezone.utc) + timedelta(minutes=arrival_min)).isoformat()}

    def win(start_min, end_min):
        base = datetime(2026, 1, 1, tzinfo=timezone.utc)
        iv = (base + timedelta(minutes=start_min), base + timedelta(minutes=end_min))
        return {"envelope": iv, "intervals": [iv]}

    rows = [mk(1, "L", 0, 1000), mk(2, "L", 20, 100)]
    sets, _ = edge_sets(rows, {1: win(0, 10), 2: win(20, 30)})
    check("aggregate proxy false positive: 1000 compute-min, 10 elapsed-min, successor at minute 20",
          (1, 2) in sets["aggregate_runner_proxy"] and not sets["elapsed_span_proxy"] and not sets["historical_interval"])
    sets, _ = edge_sets(rows, {1: win(0, 30), 2: win(20, 40)})
    check("true overlap is an edge in every elapsed definition",
          (1, 2) in sets["elapsed_span_proxy"] and (1, 2) in sets["historical_interval"] and (1, 2) in sets["historical_job_pairs"])
    sets, _ = edge_sets([mk(1, "L", 0, 10), mk(2, "L", 10, 10)], {1: win(0, 10), 2: win(10, 20)})
    check("touching intervals are not an overlap", not sets["elapsed_span_proxy"] and not sets["historical_interval"]
          and not sets["historical_job_pairs"])
    sets, _ = edge_sets([mk(1, "L", 5, 10), mk(2, "L", 5, 10)], {1: win(5, 5), 2: win(0, 10)})
    check("a zero-duration window overlaps nothing", not sets["historical_interval"] and not sets["historical_job_pairs"])
    sets, _ = edge_sets([mk(1, "L", 0, 100), mk(2, "M", 1, 100)], {1: win(0, 50), 2: win(1, 50)})
    check("different release lines never form an edge", not any(sets.values()))
    w = {1: win(0, 30), 2: win(20, 40), 3: win(25, 60)}
    a, _ = edge_sets([mk(1, "L", 0, 10), mk(2, "L", 20, 10), mk(3, "L", 25, 10)], w)
    b, _ = edge_sets([mk(1, "L", 0, 10000), mk(2, "L", 20, 5), mk(3, "L", 25, 99999)], w)
    check("compute cost cannot change elapsed or historical edges",
          all(a[k] == b[k] for k in ("elapsed_span_proxy", "historical_interval", "historical_job_pairs")))
    rows3 = [mk(1, "L", 0, 10), mk(2, "L", 1, 10), mk(3, "L", 2, 100)]
    edges = {(1, 3), (2, 3)}

    class Fixed:
        prm = {"post": 0.0, "r_infra": 0.0, "p_infra": 0.0}
        fail = {1: True, 2: True, 3: False}

        def gate(self, key, minutes):
            return minutes

    s = Fixed()
    base = sum(direct_member(s, r) for r in rows3)
    per_edge = speculative(s, rows3, edges, "per_edge")[0] - base
    coalesced = speculative(s, rows3, edges, "coalesced")[0] - base
    check("two failed predecessors: per_edge charges two successor gates, coalesced one",
          per_edge == 2 * 100 and coalesced == 100, per_edge=per_edge, coalesced=coalesced)
    z1, _ = edge_sets([mk(1, "L", 0, 10), mk(2, "L", 20, 10)], {1: win(0, 30), 2: win(20, 40)})
    r2 = [dict(mk(1, "L", 0, 10)), dict(mk(2, "L", 20, 10))]
    r2[1]["arrival_proxy"] = "2026-01-01T02:20:00+02:00"  # the same instant as 00:20Z
    z2, _ = edge_sets(r2, {1: win(0, 30), 2: win(20, 40)})
    check("equivalent timezone offsets give identical edges", z1 == z2)
    for name, bad in (("naive arrival", [{**mk(1, "L", 0, 10), "arrival_proxy": "2026-01-01T00:00:00"}, mk(2, "L", 20, 10)]),
                      ("duplicate PR", [mk(1, "L", 0, 10), mk(1, "L", 20, 10)]),
                      ("nonpositive PR", [mk(0, "L", 0, 10), mk(2, "L", 20, 10)])):
        try:
            edge_sets(bad, {1: win(0, 30), 2: win(20, 40), 0: win(0, 30)})
            check(f"{name} is refused", False)
        except Refused as error:
            check(f"{name} is refused", True, refused=str(error))
    try:
        windows_from_jobs([{"pr": 1, "ci_run": 11, "repro_run": 12}],
                          [{"id": 1, "run_id": 11, "runner_id": 5, "started_at": "2026-01-01T00:00:00Z",
                            "completed_at": "2026-01-01T01:00:00Z"}])
        check("a selected run with no allocated interval (missing repro leg) is refused", False)
    except Refused as error:
        check("a selected run with no allocated interval (missing repro leg) is refused", True, refused=str(error))
    try:
        bind({"jobs": b"altered", "sensitivity": b"{}"})
        check("inputs differing from the pinned digests are refused", False)
    except Refused as error:
        check("inputs differing from the pinned digests are refused", True, refused=str(error))
    for name, jobs in (("missing window", []),
                       ("negative window", [{"id": 1, "run_id": 11, "runner_id": 5, "started_at": "2026-01-01T01:00:00Z",
                                             "completed_at": "2026-01-01T00:00:00Z"}])):
        try:
            windows_from_jobs([{"pr": 1, "ci_run": 11, "repro_run": 12}], jobs)
            check(f"{name} is refused", False)
        except Refused as error:
            check(f"{name} is refused", True, refused=str(error))
    return out


def controls_v3(rows, base, trials):
    """Exact checks on the matched construction; each returns (name, ok, detail)."""
    out = []

    def every_trial(name, prm, strategy, expected):
        bad = 0
        for n in range(trials):
            s = Scenario(f"control:{name}:{n}", rows, prm)
            d, _, _ = direct(s, rows)
            c, _, _ = run_strategy(strategy, s, rows)
            bad += abs(c - expected(s, d)) > 1e-6
        out.append({"control": name, "ok": bad == 0, "mismatched_trials": bad, "trials": trials})

    every_trial("identical policy is exactly zero", base, "direct", lambda s, d: d)
    every_trial("urgent-all batching equals direct", dict(base, urgent=1.0), (2, 6), lambda s, d: d)
    every_trial("conflict-all batching equals direct", dict(base, p_conf=1.0), (2, 6), lambda s, d: d)
    every_trial("speculative with no failures equals direct", dict(base, p_det=0.0), "speculative", lambda s, d: d)
    clean = dict(base, p_det=0.0, p_infra=0.0, p_conf=0.0, p_inval=0.0, urgent=0.0, post=0.0)
    groups = batches(rows, 2, 6)

    def arithmetic(extra_gate):
        total = 0.0
        for members, _ in groups:
            if len(members) == 1:
                total += solo(members[0])
            else:
                g = max(m["job_minutes"] for m in members) + PREFLIGHT * len(members)
                total += g * (2 if extra_gate else 1)
        return total

    every_trial("no failures: batching equals composite arithmetic", clean, (2, 6), lambda s, d: arithmetic(False))
    every_trial("p_inval = 1: exactly one extra composite gate", dict(clean, p_inval=1.0), (2, 6), lambda s, d: arithmetic(True))
    composites = sum(1 for m, _ in groups if len(m) > 1)
    multi = sum(len(m) for m, _ in groups if len(m) > 1)
    post_member = dict(clean, post=POST_DEFAULT, post_per="member")
    post_batch = dict(clean, post=POST_DEFAULT, post_per="batch")
    s = Scenario("control:post", rows, post_member)
    saved = run_strategy((2, 6), s, rows)[0] - run_strategy((2, 6), Scenario("control:post", rows, post_batch), rows)[0]
    want = (multi - composites) * POST_DEFAULT
    out.append({"control": "one postmerge per composite saves (members - composites) x post",
                "ok": abs(saved - want) < 1e-6, "saved": round(saved, 3), "expected": round(want, 3)})
    s1 = Scenario("control:corr", rows, dict(base, rho=1.0, p_det=0.5))
    by_line = [[s1.fail[r["pr"]] for r in line] for line in lines(rows).values()]
    out.append({"control": "rho = 1 gives each line one shared outcome",
                "ok": all(len(set(v)) == 1 for v in by_line), "lines": len(by_line)})
    return out



def main():
    raws = {"sensitivity": open(sys.argv[1], "rb").read(), "jobs": open(sys.argv[2], "rb").read()}
    try:
        inputs = bind(raws)
    except Refused as error:
        print(f"REFUSED {error}", file=sys.stderr)
        sys.exit(1)
    doc = json.loads(raws["sensitivity"])
    jobs = [json.loads(line) for line in raws["jobs"].decode().splitlines() if line.strip()]
    trials = int(sys.argv[3]) if len(sys.argv) > 3 else 400
    rows = doc["rows"]
    base = {"p_det": 0.12, "rho": 0.0, "p_infra": 0.05, "r_infra": 0.3, "p_conf": 0.0, "p_inval": 0.0,
            "urgent": 0.0, "post": 0.0, "post_per": "member"}
    try:
        windows = windows_from_jobs(rows, jobs)
        sets, relationships = edge_sets(rows, windows)
    except Refused as error:
        print(f"REFUSED {error}", file=sys.stderr)
        sys.exit(1)
    # v3 history must equal the aggregate proxy edge set charged per edge.
    s = Scenario("control:v3-equivalence", rows, dict(base, p_det=0.5))
    v3_equal = abs(speculative_v3(s, rows)[0] - speculative(s, rows, sets["aggregate_runner_proxy"], "per_edge")[0]) < 1e-6
    checks = controls_v3(rows, base, 200) + temporal_controls()
    checks.append({"control": "v3 speculation equals aggregate_runner_proxy x per_edge", "ok": v3_equal})
    checks.append({"control": "FIXED-CORPUS INVARIANT (not a general requirement): historical envelopes and individual job intervals flag the same edges",
                   "ok": sets["historical_interval"] == sets["historical_job_pairs"]})
    spans = {pr: round((w["envelope"][1] - w["envelope"][0]).total_seconds() / 60, 3) for pr, w in windows.items()}
    result = {"schema": "lexlean/closure-603-batch-model/4", "supersedes": "batch_model_v3.py speculation (aggregate-minutes overlap)",
              "trials_per_cell": trials, "base": base, "inputs_sha256": inputs,
              "v3_cells": "this file repeats 18 of v3's 52 batching cells (the p_det and rho sweeps), byte-identical; "
                          "the other 34 (p_conf, p_inval, urgent, post, post_per, rho 0.25/0.5) are preserved only in batch-model-v3.json",
              "observed_inputs": {"arrivals": len(rows), "arrival_minutes": round(sum(r["job_minutes"] for r in rows), 3),
                                  "B_with_preflight": round(sum(solo(r) for r in rows), 3),
                                  "postmerge_default_minutes": POST_DEFAULT, "next_two_relationships": relationships,
                                  "elapsed_span_minutes": {str(k): v for k, v in sorted(spans.items())},
                                  "compute_to_span_ratio": {str(r["pr"]): round(solo(r) / spans[r["pr"]], 2) if spans[r["pr"]] else None
                                                            for r in sorted(rows, key=lambda r: r["pr"])}},
              "overlap": {k: describe(v) for k, v in sets.items()},
              "analytic": {k: {str(p): analytic(rows, sets[k], p) for p in (0.12, 0.36)} for k in sets},
              "limitations": ["historical overlap is not speculative eligibility, prefix identity or invalidation causality",
                              "no capacity, queue latency, cancellation timing or partial-work cost",
                              "two selected reproduction workflows predate the CI arrival proxy; three selected pairs include a retry",
                              "per_edge and coalesced are separate charging assumptions, not bounds",
                              "zero real composites were evidence-eligible"],
              "controls": checks, "sweeps": {}}
    strategies = {"batch(2,6h)": (2, 6), "batch(3,12h)": (3, 12)}
    for mode in ("aggregate_runner_proxy", "elapsed_span_proxy", "historical_interval"):
        for charging in ("per_edge", "coalesced"):
            strategies[f"spec[{mode},{charging}]"] = ("spec", frozenset(sets[mode]), charging)
    sweeps = {"p_det": [0.0, 0.05, 0.12, 0.2, 0.25, 0.3, 0.36], "rho": [0.0, 1.0]}
    for name, values in sweeps.items():
        result["sweeps"][name] = []
        for v in values:
            prm = dict(base, **{name: v})
            row = {"value": v}
            for label, strategy in strategies.items():
                row[label] = cell(rows, prm, strategy, trials, f"0x603:{name}:{v}")
            result["sweeps"][name].append(row)
    json.dump(result, sys.stdout, indent=1)
    sys.stdout.write("\n")
    if not all(c["ok"] for c in checks):
        sys.exit(1)


if __name__ == "__main__":
    main()
