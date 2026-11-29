"""Fail-closed offline replay of the committed compact job extracts (#603 DOD-10a).

No network. Reads a compact per-job extract (jobs.jsonl), the fetch index that
recorded how many rows the provider listed for each run, and the frozen run
inventory. It either prints one validated aggregate or refuses at the first
boundary it crosses. It never sums a partial input, never prices an unknown
runner at zero, and never treats a missing run as an empty one.

What this does NOT establish: equality of the index's row counts with the
extract shows the supplied files are consistent with each other. It does not
show how or whether each provider page was acquired (raw pages are not
committed; their digests are in raw-page-sha256.json). Binding (below) fixes
WHICH bytes are replayed, not their provenance.

Checks (each has a planted negative control in --self-test):
  json         every input parses with no duplicate object keys
  lane         an explicit lane is backed by the lane inventory; the
               inventory names only jobs the extract holds, each once
  mode         the mode and argument count are exactly one of the two usages
  binding      with --expect, the SHA-256 of each input file equals the one
               pinned in expected.json's "inputs"
  membership   the extract's runs are exactly the frozen inventory's
  pages        each run's row count equals the provider total in the index,
               and the page count equals ceil(total / per_page)
  identity     each row's head_sha is its run's frozen head
  attempt      the frozen attempt count is a positive integer (not a bool),
               and each row's run_attempt is a positive integer no higher
  terminal     every row is completed with a known conclusion
  jobid        every job id and run id is a positive integer (not a bool,
               string or float)
  unique       no job id occurs twice
  runner       runner_id is null or 0 (never allocated) or a positive integer
               (not a bool, string or negative number)
  timestamp    every timestamp present is ISO 8601 with an explicit zone; it
               is compared as a canonical UTC instant, so 'Z' and '+00:00'
               (or any equivalent offset) name the same time
  sku          an allocated row carries exactly one label with a dated rate
  duration     an allocated row's completed_at is not before its started_at
  unallocated  a row without a runner is skipped or cancelled and is never
               allocation. A cancelled row's positive interval is reported
               as an OBSERVED UNALLOCATED-WAIT PROXY. It is not proven runner
               queue time: dependencies, approvals and provider timestamps
               can confound it. Negative intervals (a provider inconsistency
               on rows that never ran) are counted, never used.
  carry        one execution is one (lane, canonical start, canonical
               completion) in a run. The runner is NOT part of the identity:
               it is mutable metadata checked against the origin. A later row
               with that identity is a carried success, counted once, only
               if: its runner equals the origin's; its canonical (sorted)
               label set equals the origin's; its attempt holds no earlier
               copy (every attempt may hold an execution at most once); and
               both rows succeeded. Anything else is ambiguous and refused.
  allocation   an unallocated row never has the exact identity of an
               allocated execution
  overlap      distinct allocated windows on one lane of a run never
               intersect (half-open); sequential retries on a lane are valid
               and so are parallel jobs on DISTINCT lanes

Lane: a row's explicit "lane" only when an independent lane inventory
(--lanes, bound by digest under --expect) assigns that job that lane; else
its job name, and an explicit lane without an inventory entry is refused at
`lane` (HOLD), so relabelling cannot create executions. The name is a candidate lane established for THESE fixed extracts only:
the #603 review lane (7243785314) found zero same-window runner conflicts,
zero mixed allocated/unallocated identities and zero overlapping distinct
windows within any (run, name) in either corpus. It is not a general
provider job identity; parallel same-name jobs elsewhere need an explicit
stable lane, or they are refused at `overlap` (HOLD).
  expected     with --expect, the totals equal expected.json exactly

Rates are the provider's published standard private per-minute rates,
independently re-verified 2026-11-28 by the #603 review lane at
https://docs.github.com/en/billing/reference/actions-runner-pricing (this
session could not reach that host). Costs are policy-derived equivalents for a
private repository, not invoices; this repository is public and its standard
runners are free by policy. Rounded minutes are modeled billable-equivalent
minutes, not observed billed usage.

Usage:
  python3 -I replay_compact.py replay <jobs.jsonl> <fetch-index.json> <frozen-runs.json> [--expect expected.json]
  python3 -I replay_compact.py --self-test <jobs.jsonl> <fetch-index.json> <frozen-runs.json>
Exit: 0 accepted, 2 refused.
"""
import copy
import hashlib
import json
import math
import sys
from datetime import datetime, timedelta, timezone

RATE_DATE = "2026-11-28"
STANDARD = {"ubuntu-24.04": 0.006, "ubuntu-24.04-arm": 0.005, "windows-2022": 0.010,
            "macos-15": 0.062, "macos-15-intel": 0.062}
NOMINAL_4CORE = {"ubuntu-24.04": 0.012, "ubuntu-24.04-arm": 0.008, "windows-2022": 0.022,
                 "macos-15": 0.062, "macos-15-intel": 0.062}
CONCLUSIONS = {"success", "failure", "cancelled", "skipped"}
REVIEW_CARRY = (132408973865, 132576017459)  # run 43582153525 'plan': attempt 1 origin, attempt 2 carry
USAGE = ("usage: replay_compact.py replay <jobs.jsonl> <fetch-index.json> <frozen-runs.json> [--lanes lanes.json] [--expect expected.json]\n"
         "       replay_compact.py --self-test <jobs.jsonl> <fetch-index.json> <frozen-runs.json>")


class Refused(Exception):
    pass


def require(condition, boundary, detail):
    if not condition:
        raise Refused(f"{boundary}: {detail}")


def strict_object(pairs):
    keys = [k for k, _ in pairs]
    dupes = sorted({k for k in keys if keys.count(k) > 1})
    require(not dupes, "json", f"duplicate keys {dupes}")
    return dict(pairs)


def parse(text, where):
    try:
        return json.loads(text, object_pairs_hook=strict_object)
    except json.JSONDecodeError as error:
        raise Refused(f"json: {where}: {error}") from None


def load_bytes(raw, where, lines=False):
    text = raw.decode("utf-8")
    if lines:
        return [parse(line, f"{where} line {n}") for n, line in enumerate(text.splitlines(), 1) if line.strip()]
    return parse(text, where)


def is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def ts(value, where):
    require(isinstance(value, str), "timestamp", f"{where}: {value!r} is not a string")
    try:
        parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError:
        raise Refused(f"timestamp: {where}: {value!r} is not ISO 8601") from None
    require(parsed.tzinfo is not None, "timestamp", f"{where}: {value!r} has no time zone")
    return parsed.astimezone(timezone.utc)


def frozen_runs(doc):
    """{run_id: (head_sha, attempts)} from either inventory format."""
    out = {}
    runs = [run for row in doc["rows"] for run in row["runs"]] if "rows" in doc else doc["selected"]
    for run in runs:
        require(run["id"] not in out, "membership", f"run {run['id']} twice in the inventory")
        a = run["run_attempt"]
        require(is_int(a) and a >= 1, "attempt", f"run {run['id']} frozen attempt {a!r}")
        out[run["id"]] = (run["head_sha"], a)
    return out


def lane_of(j, lanes=None):
    """The job's lane. An explicit lane is only accepted when an independent
    lane inventory (--lanes, digest-bound under --expect) assigns that job
    that lane: a caller cannot relabel a row onto a fresh lane to escape the
    carry and overlap checks. Without an inventory the lane is the name."""
    if lanes is not None and j["id"] in lanes:
        lane = lanes[j["id"]]
        require("lane" not in j or j["lane"] == lane, "lane",
                f"job {j['id']} claims lane {j['lane']!r}, the inventory assigns {lane!r}")
    else:
        require("lane" not in j, "lane",
                f"job {j['id']} claims lane {j.get('lane')!r} with no independent lane inventory entry (HOLD)")
        lane = j["name"]
    require(isinstance(lane, str) and lane, "identity", f"job {j['id']} lane {lane!r}")
    return lane


def lane_inventory(doc, rows):
    """{job id: lane} from an independent inventory document
    {"schema": ..., "lanes": [{"job": id, "lane": name}, ...]}."""
    require(isinstance(doc, dict) and isinstance(doc.get("lanes"), list), "lane", "lane inventory has no lanes list")
    ids = {j["id"] for j in rows}
    out = {}
    for entry in doc["lanes"]:
        job, lane = entry.get("job"), entry.get("lane")
        require(is_int(job) and job > 0 and isinstance(lane, str) and lane, "lane", f"lane entry {entry!r}")
        require(job not in out, "lane", f"job {job} assigned twice in the lane inventory")
        require(job in ids, "lane", f"lane inventory names job {job}, which the extract does not hold")
        out[job] = lane
    return out


def sku_of(j):
    labels = j["labels"]
    require(isinstance(labels, list) and all(isinstance(x, str) for x in labels), "sku",
            f"job {j['id']} labels {labels!r}")
    known = [x for x in labels if x in STANDARD and x in NOMINAL_4CORE]
    require(len(known) == 1, "sku", f"job {j['id']} runner labels {labels!r} name {len(known)} dated rates")
    return known[0]


def replay(rows, index, frozen, lanes=None):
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
        require(is_int(j.get("id")) and j["id"] > 0, "jobid", f"job id {j.get('id')!r} is not a positive integer")
        require(is_int(j.get("run_id")) and j["run_id"] > 0, "jobid", f"job {j['id']} run id {j.get('run_id')!r}")
        require(j["id"] not in seen_ids, "unique", f"job {j['id']} twice")
        seen_ids.add(j["id"])
        require(j["run_id"] in inventory, "membership", f"job {j['id']} names run {j['run_id']} outside the inventory")
        by_run.setdefault(j["run_id"], []).append(j)
    totals = {"runs": len(inventory), "enumerated_attempts": 0, "represented_attempts": 0,
              "empty_runs": 0, "empty_attempts": [], "rows": 0, "executions": 0, "carried": 0,
              "unallocated": 0, "unallocated_cancelled_wait_proxy_seconds": 0,
              "unallocated_negative_interval_rows": 0, "unallocated_min_interval_seconds": 0,
              "seconds": 0, "modeled_billable_minutes": 0, "standard_usd": 0.0, "nominal4core_usd": 0.0, "by_sku": {}}
    for run_id, (head, attempts) in sorted(inventory.items()):
        e = entries[run_id]
        require(e.get("jobs") == "READ", "pages", f"run {run_id} job pages not read: {e.get('jobs')}")
        got = by_run.get(run_id, [])
        require(len(got) == e["total_count"], "pages",
                f"run {run_id} has {len(got)} rows, the provider listed {e['total_count']}")
        per = e.get("per_page") or 50
        require(e["pages"] == max(1, math.ceil(e["total_count"] / per)), "pages",
                f"run {run_id} recorded {e['pages']} pages for {e['total_count']} rows at {per}")
        totals["enumerated_attempts"] += attempts
        if not got:
            totals["empty_runs"] += 1
        represented = set()
        executed = {}
        unallocated_ids = set()
        windows = {}
        for j in got:
            a = j["run_attempt"]
            require(is_int(a) and 1 <= a <= attempts, "attempt", f"job {j['id']} attempt {a!r} outside 1..{attempts}")
        for j in sorted(got, key=lambda j: (j["run_attempt"], j["id"])):
            a = j["run_attempt"]
            require(j["head_sha"] == head, "identity", f"job {j['id']} head {j['head_sha']} is not run {run_id}'s {head}")
            require(j["status"] == "completed" and j["conclusion"] in CONCLUSIONS, "terminal",
                    f"job {j['id']} is {j['status']}/{j['conclusion']}")
            runner = j.get("runner_id")
            require(runner is None or (is_int(runner) and runner >= 0), "runner",
                    f"job {j['id']} runner_id {runner!r}")
            for field in ("started_at", "completed_at"):
                if j.get(field) is not None:
                    ts(j[field], f"job {j['id']} {field}")
            represented.add(a)
            totals["rows"] += 1
            if not runner:
                require(j["conclusion"] in ("skipped", "cancelled"), "unallocated",
                        f"job {j['id']} has no runner but concluded {j['conclusion']}")
                totals["unallocated"] += 1
                # A row without a runner never executed, so its timestamps are
                # not allocation evidence either way: the provider gives many
                # such rows a completion before their start. A cancelled row's
                # positive interval is a wait proxy (not proven queue time);
                # a negative one is a provider inconsistency and never used.
                if j.get("started_at") and j.get("completed_at"):
                    ident = (lane_of(j, lanes), ts(j["started_at"], ""), ts(j["completed_at"], ""))
                    require(ident not in executed, "allocation",
                            f"job {j['id']} is unallocated with the identity of an allocated execution")
                    unallocated_ids.add(ident)
                    wait = (ident[2] - ident[1]).total_seconds()
                    if wait < 0:
                        totals["unallocated_negative_interval_rows"] += 1
                        totals["unallocated_min_interval_seconds"] = min(totals["unallocated_min_interval_seconds"], wait)
                    elif j["conclusion"] == "cancelled":
                        totals["unallocated_cancelled_wait_proxy_seconds"] += wait
                continue
            sku = sku_of(j)
            # The identity is what executed: one runner, one job name, one
            # exact interval. Labels and outcome are checked against the
            # origin rather than keyed on, so an altered label or outcome on a
            # carried row is refused instead of counted as a second execution.
            start, end = ts(j["started_at"], f"job {j['id']}"), ts(j["completed_at"], f"job {j['id']}")
            key = (lane_of(j, lanes), start, end)
            labels = tuple(sorted(j["labels"]))
            require(key not in unallocated_ids, "allocation",
                    f"job {j['id']} is allocated with the identity of an unallocated row")
            if key in executed:
                origin = executed[key]
                require(a not in origin["attempts"], "carry",
                        f"job {j['id']} repeats an execution already present in attempt {a}")
                require(runner == origin["runner"], "carry",
                        f"job {j['id']} carries runner {origin['runner']} as {runner}")
                require(labels == origin["labels"], "carry",
                        f"job {j['id']} carries labels {list(labels)} as {list(origin['labels'])}")
                require(j["conclusion"] == "success" and origin["conclusion"] == "success", "carry",
                        f"job {j['id']} carries {origin['conclusion']} as {j['conclusion']}")
                origin["attempts"].add(a)
                totals["carried"] += 1
                continue
            executed[key] = {"attempts": {a}, "labels": labels, "conclusion": j["conclusion"], "runner": runner}
            windows.setdefault(key[0], []).append((start, end, j["id"]))
            seconds = (end - start).total_seconds()
            require(seconds >= 0, "duration", f"job {j['id']} duration {seconds}")
            minutes = math.ceil(seconds / 60)
            totals["executions"] += 1
            totals["seconds"] += seconds
            totals["modeled_billable_minutes"] += minutes
            totals["standard_usd"] += minutes * STANDARD[sku]
            totals["nominal4core_usd"] += minutes * NOMINAL_4CORE[sku]
            g = totals["by_sku"].setdefault(sku, {"executions": 0, "seconds": 0, "modeled_billable_minutes": 0})
            g["executions"] += 1
            g["seconds"] += seconds
            g["modeled_billable_minutes"] += minutes
        for lane, spans in windows.items():
            spans.sort()
            for (a0, a1, aid), (b0, b1, bid) in zip(spans, spans[1:]):
                require(not (b0 < a1), "overlap",
                        f"jobs {aid} and {bid} overlap on lane {lane!r} of run {run_id}")
        totals["represented_attempts"] += len(represented)
        for a in range(1, attempts + 1):
            if got and a not in represented:
                totals["empty_attempts"].append({"run": run_id, "attempt": a})
    totals["standard_usd"] = round(totals["standard_usd"], 3)
    totals["nominal4core_usd"] = round(totals["nominal4core_usd"], 3)
    totals["rate_date"] = RATE_DATE
    return totals


def digests(raws):
    return {name: hashlib.sha256(raw).hexdigest() for name, raw in raws.items()}


def bind(raws, expected):
    pinned = expected.get("inputs")
    require(isinstance(pinned, dict) and set(pinned) == set(raws), "binding",
            f"expected.json pins {sorted(pinned) if isinstance(pinned, dict) else pinned!r}, not {sorted(raws)}")
    for name, digest in digests(raws).items():
        require(pinned[name] == digest, "binding", f"{name} is {digest}, pinned {pinned[name]}")


def expect(totals, expected):
    for key, value in expected.items():
        if key == "inputs":
            continue
        require(totals.get(key) == value, "expected", f"{key} is {totals.get(key)!r}, expected {value!r}")


def parse_args(argv):
    """(mode, jobs, index, frozen, {"--expect": path, "--lanes": path}), or Refused('mode')."""
    if len(argv) == 4 and argv[0] == "--self-test":
        return argv[0], argv[1], argv[2], argv[3], {}
    if len(argv) >= 4 and argv[0] == "replay" and len(argv) % 2 == 0:
        flags = {}
        for flag, value in zip(argv[4::2], argv[5::2]):
            if flag not in ("--expect", "--lanes") or flag in flags:
                raise Refused(f"mode: {argv!r}\n{USAGE}")
            flags[flag] = value
        return argv[0], argv[1], argv[2], argv[3], flags
    raise Refused(f"mode: {argv!r}\n{USAGE}")


def self_test(rows, index, frozen, raws):
    good = replay(rows, index, frozen)
    pick = next(j for j in rows if j.get("runner_id"))
    carried, origin = None, None
    seen = {}
    named = {j["id"]: j for j in rows}
    if REVIEW_CARRY[0] in named and REVIEW_CARRY[1] in named:  # #642 7243783855
        origin, carried = named[REVIEW_CARRY[0]], named[REVIEW_CARRY[1]]
    for j in [] if carried else sorted(rows, key=lambda j: (j["run_id"], j["run_attempt"], j["id"])):
        if not j.get("runner_id"):
            continue
        k = (j["run_id"], j["name"], j["runner_id"], j["started_at"], j["completed_at"])
        if k in seen:
            carried, origin = j, seen[k]
            break
        seen[k] = j
    idle = next(j for j in rows if not j.get("runner_id"))
    # A single-occurrence allocated row (no carry), for the lane controls.
    windows_seen = {}
    for j in rows:
        if j.get("runner_id"):
            k = (j["run_id"], j["name"], ts(j["started_at"], ""), ts(j["completed_at"], ""))
            windows_seen[k] = windows_seen.get(k, 0) + 1
    single = next(j for j in rows if j.get("runner_id")
                  and windows_seen[(j["run_id"], j["name"], ts(j["started_at"], ""), ts(j["completed_at"], ""))] == 1)

    def shift(stamp, seconds):
        return (ts(stamp, "") + timedelta(seconds=seconds)).isoformat().replace("+00:00", "Z")

    def entry(i, run):
        return next(e for e in i if e["run"] == run)

    def mutate_row(match, change):
        def apply(r, i, f):
            for j in r:
                if j["id"] == match["id"]:
                    change(j)
                    break
        return apply

    def add_copy(match, **fields):
        def apply(r, i, f):
            r.append({**copy.deepcopy(match), "id": 1, **fields})
            e = entry(i, match["run_id"])
            e["total_count"] += 1
            e["pages"] = max(1, math.ceil(e["total_count"] / (e.get("per_page") or 50)))
        return apply

    def frozen_attempt(value):
        def apply(r, i, f):
            runs = [run for row in f["rows"] for run in row["runs"]] if "rows" in f else f["selected"]
            runs[0]["run_attempt"] = value
        return apply

    def offset_spelling(r, i, f):
        for j in r:
            if j["id"] == carried["id"]:
                j["started_at"] = j["started_at"].replace("Z", "+00:00")
                j["completed_at"] = j["completed_at"].replace("Z", "+00:00")

    def distinct_lanes(r, i, f):
        add_copy(single, started_at=shift(single["started_at"], 1), completed_at=shift(single["completed_at"], 1),
                 lane=single["name"] + "#2")(r, i, f)
        for j in r:
            if j["id"] == single["id"]:
                j["lane"] = single["name"] + "#1"
        return lane_inventory({"lanes": [{"job": single["id"], "lane": single["name"] + "#1"},
                                         {"job": 1, "lane": single["name"] + "#2"}]}, r)

    def sequential_retry(r, i, f):
        add_copy(single, started_at=single["completed_at"], completed_at=shift(single["completed_at"], 60))(r, i, f)

    def reorder_labels(r, i, f):
        for j in r:
            if j["id"] == carried["id"]:
                j["labels"] = list(reversed(j["labels"])) + ["self-hosted"]
            if j["id"] == origin["id"]:
                j["labels"] = ["self-hosted"] + j["labels"]

    plants = [
        ("missing run", "membership", lambda r, i, f: i.pop(0)),
        ("extra run", "membership", lambda r, i, f: i.append({**i[0], "run": 1})),
        ("duplicate run in the index", "membership", lambda r, i, f: i.append(copy.deepcopy(i[0]))),
        ("missing row", "pages", lambda r, i, f: r.remove(next(j for j in r if j["id"] == pick["id"]))),
        ("short page count", "pages", lambda r, i, f: entry(i, pick["run_id"]).update(pages=999)),
        ("unread run", "pages", lambda r, i, f: entry(i, pick["run_id"]).update(jobs="UNAVAILABLE")),
        ("duplicate job", "unique", lambda r, i, f: r.append(copy.deepcopy(pick))),
        ("wrong head", "identity", mutate_row(pick, lambda j: j.update(head_sha="0" * 40))),
        ("zero attempt", "attempt", mutate_row(pick, lambda j: j.update(run_attempt=0))),
        ("foreign attempt", "attempt", mutate_row(pick, lambda j: j.update(run_attempt=99))),
        ("boolean attempt", "attempt", mutate_row(pick, lambda j: j.update(run_attempt=True))),
        ("boolean frozen attempt", "attempt", frozen_attempt(True)),
        ("negative frozen attempt", "attempt", frozen_attempt(-1)),
        ("nonterminal job", "terminal", mutate_row(pick, lambda j: j.update(status="in_progress"))),
        ("negative runner id", "runner", mutate_row(pick, lambda j: j.update(runner_id=-5))),
        ("boolean runner id", "runner", mutate_row(pick, lambda j: j.update(runner_id=True))),
        ("string runner id", "runner", mutate_row(pick, lambda j: j.update(runner_id="7"))),
        ("naive timestamp", "timestamp", mutate_row(pick, lambda j: j.update(started_at=j["started_at"].rstrip("Z")))),
        ("invalid timestamp", "timestamp", mutate_row(pick, lambda j: j.update(completed_at="yesterday"))),
        ("unknown SKU", "sku", mutate_row(pick, lambda j: j.update(labels=["self-hosted-unknown"]))),
        ("two rated SKUs", "sku", mutate_row(pick, lambda j: j.update(labels=["ubuntu-24.04", "windows-2022"]))),
        ("negative duration", "duration", mutate_row(pick, lambda j: j.update(completed_at="2000-01-01T00:00:00Z"))),
        ("unallocated success", "unallocated", mutate_row(idle, lambda j: j.update(conclusion="success"))),
        ("carried failure", "carry", mutate_row(carried, lambda j: j.update(conclusion="failure"))),
        ("carried conflicting labels", "carry",
         mutate_row(carried, lambda j: j.update(labels=["windows-2022" if j["labels"] != ["windows-2022"] else "ubuntu-24.04"]))),
        ("later-attempt duplicate of a carry", "carry", add_copy(carried)),
        ("same-attempt repeat", "carry", add_copy(pick)),
        ("carried row with a changed runner (actual carry record)", "carry",
         mutate_row(carried, lambda j: j.update(runner_id=j["runner_id"] + 1))),
        ("zero job id", "jobid", mutate_row(pick, lambda j: j.update(id=0))),
        ("negative job id", "jobid", mutate_row(pick, lambda j: j.update(id=-7))),
        ("string job id", "jobid", mutate_row(pick, lambda j: j.update(id=str(j["id"])))),
        ("float job id", "jobid", mutate_row(pick, lambda j: j.update(id=float(j["id"])))),
        ("boolean job id", "jobid", mutate_row(pick, lambda j: j.update(id=True))),
        ("unallocated row with an allocated execution's identity", "allocation",
         add_copy(pick, runner_id=None, conclusion="cancelled", labels=[])),
        ("overlapping distinct window on one lane", "overlap", add_copy(pick, started_at=shift(pick["started_at"], 1),
                                                                      completed_at=shift(pick["completed_at"], 1))),
        ("carry relabelled to a fabricated lane, no lane inventory", "lane",
         mutate_row(carried, lambda j: j.update(lane="fabricated"))),
        ("explicit lane contradicting the lane inventory", "lane", "lane-conflict"),
        ("lane inventory naming a job the extract does not hold", "lane", "lane-foreign"),
        ("duplicate JSON key", "json", "json"),
        ("invalid mode", "mode", "mode"),
        ("altered input bytes", "binding", "binding"),
        ("altered total", "expected", "expected"),
    ]
    needs_carry = {"carried failure", "carried conflicting labels", "later-attempt duplicate of a carry",
                   "carried row with a changed runner (actual carry record)",
                   "carry relabelled to a fabricated lane, no lane inventory",
                   "explicit lane contradicting the lane inventory"}
    refused, not_applicable, accepted_controls = [], [], []
    for name, boundary, change in plants:
        if name in needs_carry and carried is None:
            not_applicable.append({"plant": name, "reason": "no carried execution in this dataset"})
            continue
        r, i, f = copy.deepcopy(rows), copy.deepcopy(index), copy.deepcopy(frozen)
        try:
            if change == "json":
                parse('{"id": 1, "id": 2}', "planted row")
            elif change == "lane-conflict":
                for j in r:
                    if j["id"] == carried["id"]:
                        j["lane"] = "fabricated"
                replay(r, i, f, lane_inventory({"lanes": [{"job": carried["id"], "lane": carried["name"]}]}, r))
            elif change == "lane-foreign":
                lane_inventory({"lanes": [{"job": 999999999999, "lane": "x"}]}, r)
            elif change == "mode":
                parse_args(["--replay", "a", "b", "c"])
            elif change == "binding":
                pinned = digests(raws)
                bind({**raws, "jobs": raws["jobs"] + b"\n"}, {"inputs": pinned})
            elif change == "expected":
                expect(replay(r, i, f), {"seconds": good["seconds"] + 1})
            else:
                change(r, i, f)
                replay(r, i, f)
        except Refused as error:
            got = str(error).split(":", 1)[0]
            if got != boundary:
                raise SystemExit(f"plant {name!r} refused at {got!r}, expected {boundary!r}: {error}")
            refused.append({"plant": name, "refused": str(error).splitlines()[0]})
            continue
        raise SystemExit(f"plant {name!r} was ACCEPTED")
    # Positive controls: semantics-preserving changes must be accepted and
    # must not move any total.
    # Each positive control names the totals it is allowed to move.
    more = {"executions": 1}
    positives = [("rows in reverse order", lambda r, i, f: r.reverse(), {}),
                 ("parallel same-name jobs on distinct explicit lanes", distinct_lanes, more),
                 ("sequential retry on one lane (touching windows)", sequential_retry, more)]
    if carried is not None:
        positives.append(("carried row with reordered canonical labels", reorder_labels, {}))
        positives.append(("carried row spelling its instants +00:00 instead of Z (actual carry record)", offset_spelling, {}))
    for name, change, allowed in positives:
        r, i, f = copy.deepcopy(rows), copy.deepcopy(index), copy.deepcopy(frozen)
        lanes = change(r, i, f)
        try:
            again = replay(r, i, f, lanes if isinstance(lanes, dict) else None)
        except Refused as error:
            raise SystemExit(f"positive control {name!r} was REFUSED: {error}")
        for key, delta in allowed.items():
            if again[key] != good[key] + delta:
                raise SystemExit(f"positive control {name!r}: {key} {again[key]}, expected {good[key] + delta}")
        volatile = {"executions", "rows", "seconds", "modeled_billable_minutes", "standard_usd", "nominal4core_usd", "by_sku"} if allowed else set()
        moved = sorted(k for k in good if k not in volatile and again.get(k) != good[k])
        if moved:
            raise SystemExit(f"positive control {name!r} moved {moved}")
        accepted_controls.append({"control": name, "accepted": True,
                                  "moved": {k: again[k] - good[k] for k in allowed} or "no total moved"})
    return {"baseline": {k: good[k] for k in ("runs", "rows", "executions", "seconds", "standard_usd")},
            "refused": refused, "not_applicable": not_applicable, "accepted": accepted_controls}


def main():
    try:
        mode, jobs, index, frozen, flags = parse_args(sys.argv[1:])
        expect_path = flags.get("--expect")
        raws = {name: open(path, "rb").read() for name, path in (("jobs", jobs), ("index", index), ("frozen", frozen))}
        if "--lanes" in flags:
            raws["lanes"] = open(flags["--lanes"], "rb").read()
        rows = load_bytes(raws["jobs"], jobs, lines=True)
        idx = load_bytes(raws["index"], index)
        fro = load_bytes(raws["frozen"], frozen)
        if mode == "--self-test":
            print(json.dumps(self_test(rows, idx, fro, raws), indent=1))
            return
        lanes = lane_inventory(load_bytes(raws["lanes"], flags["--lanes"]), rows) if "lanes" in raws else None
        totals = replay(rows, idx, fro, lanes)
        totals["inputs"] = digests(raws)
        if expect_path:
            expected = load_bytes(open(expect_path, "rb").read(), expect_path)
            bind(raws, expected)
            expect(totals, expected)
        print(json.dumps(totals, indent=1, sort_keys=True))
    except Refused as error:
        print(f"REFUSED {error}", file=sys.stderr)
        sys.exit(2)


if __name__ == "__main__":
    main()
