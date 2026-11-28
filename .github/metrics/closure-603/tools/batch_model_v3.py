"""DOD-8 batching cost sensitivity (#603), v3: matched (common-random) scenarios.

Supersedes batch_model_v2.py. The #642 review (7243202100) showed that v2 drew
independent random histories for direct gating and for each strategy, so a
"win" could reflect different sampled member outcomes rather than a benefit
on the same workload: two identical direct policies "won" against each other
in about 10.6% of one-PR trials. v3 draws ONE exogenous scenario per trial and
prices every strategy against it:

  member failure   fail[m]: does member m carry a deterministic defect. With
                   probability rho, a member inherits its same-line
                   predecessor's draw (a shared cause across adjacent
                   arrivals); the marginal rate stays p_det.
  infrastructure   one draw per named gate, keyed by what is gated:
                   solo:<pr>:<k> for a member's own k-th gate (the same draw
                   whether direct gating or a split requalification runs it),
                   comp:<first pr>:<k> for a composite's k-th gate
  conflict, invalidation, urgency
                   one draw per composite (keyed by its first member) or per
                   member (urgency)

Every draw comes from random.Random("<trial seed>|<key>"), so it is
deterministic and shared by every strategy that gates the same thing.

Everything here is a MODEL: a bounded cost sensitivity, not a provider
simulation. The only observed inputs are the 22 selected arrivals with their
gate-plus-reproduction minutes (the rows the exact replay reproduces), and
the default postmerge obligation of 507.3 min (the allocated time of the
measured postmerge Intel run of the qualified production merge). Every
probability is a swept parameter. The cohort's 12% / 36% PR-outcome proxies
are NOT attributed eligible-member failure probabilities. Zero real composites
were evidence-eligible; that remains binding.

Strategies:
  direct        every member gets its own gate at arrival; a defective one is
                fixed and regated once
  batch(k,h)    same-line composites of up to k, flushed at k or h hours;
                urgent members bypass (gated direct, zero wait); a conflicted
                composite falls back to direct gates after its wait; an
                invalidated composite is spent and rerun once; any defective
                member splits the composite and every member is requalified
                by its own gate (the defective ones twice)
  speculative   per line, each member is gated at arrival on top of the
                entries ahead of it (unbounded capacity, a window of 2). When
                a member is defective, only later entries whose gate had
                started before its gate finished (actual overlap) rerun.
                This strategy does NOT model p_conf, p_inval, urgent bypass,
                capacity limits or queue latency; those parameters are
                ignored for it, by construction.

Per cell it reports, over the same trials:
  mean_of_ratios_pct     mean of (C - D) / D over trials
  ratio_of_means_pct     sum(C) / sum(D) - 1 (the expected-cost ratio)
  p05/p95 of the trial ratio, matched win/tie/loss fractions
  staging wait over ALL members (urgent bypass counts as 0) and over the
  batched (non-urgent) members only

Model limits: no runner contention or capacity limit; no wall-clock
scheduler; one regate fixes a defect; infrastructure recovery reruns a fixed
fraction r_infra of a gate; arrival times are the committed proxy.

Controls (the script exits 1 if any fails): an identical policy is exactly
zero in every trial; urgent-all and conflict-all batching cost exactly what
direct costs; with no failures and no infrastructure, batching costs exactly
the composite arithmetic; p_inval = 1 costs exactly one extra composite gate
per composite; with no failures, one postmerge per composite saves exactly
(members - composites) x post; speculative with no failures equals direct.

Usage: python3 -I batch_model_v3.py <sensitivity.json> [trials]
"""
import json
import random
import sys
from datetime import datetime, timedelta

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


def speculative(s, rows):
    cost = 0.0
    for line in lines(rows).values():
        for i, r in enumerate(line):
            cost += direct_member(s, r)
            if s.fail[r["pr"]]:
                finish = t(r["arrival_proxy"]) + timedelta(minutes=solo(r))
                for later in line[i + 1:i + 3]:
                    if t(later["arrival_proxy"]) < finish:  # its gate overlapped and is invalidated
                        cost += s.gate(f"spec:{r['pr']}:{later['pr']}", solo(later))
    return cost, [0.0] * len(rows), []


def run_strategy(name, s, rows):
    if name == "direct":
        return direct(s, rows)
    if name == "speculative":
        return speculative(s, rows)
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


def controls(rows, base, trials):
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
    checks = controls(rows, base, 200)
    result = {"schema": "lexlean/closure-603-batch-model/3", "supersedes": "batch_model_v2.py (independent draws)",
              "trials_per_cell": trials, "base": base,
              "observed_inputs": {"arrivals": len(rows), "arrival_minutes": round(sum(r["job_minutes"] for r in rows), 3),
                                  "postmerge_default_minutes": POST_DEFAULT},
              "unsupported_for_speculative": ["p_conf", "p_inval", "urgent", "capacity", "queue latency"],
              "controls": checks, "sweeps": {}}
    for name, values in sweeps.items():
        result["sweeps"][name] = []
        for v in values:
            prm = dict(base, **{name: v})
            if name == "post_per":
                prm["post"] = POST_DEFAULT
            row = {"value": v}
            for label, strategy in strategies.items():
                # One scenario seed per cell value, shared by all strategies.
                row[label] = cell(rows, prm, strategy, trials, f"0x603:{name}:{v}")
            result["sweeps"][name].append(row)
    json.dump(result, sys.stdout, indent=1)
    sys.stdout.write("\n")
    if not all(c["ok"] for c in checks):
        sys.exit(1)


if __name__ == "__main__":
    main()
