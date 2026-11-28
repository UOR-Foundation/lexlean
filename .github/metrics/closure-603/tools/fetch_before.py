"""DOD-10 Workstream C: fetch every attempt's complete job inventory of the
128 frozen BEFORE runs (ci-before-pr50-runs.json), read-only, and keep the raw
provider pages as the evidence.

Jobs come from `actions/runs/{id}/jobs?filter=all`, which lists every
attempt's jobs, each with its own run_attempt. The per-attempt endpoint and
some runs' metadata answer 404 to this token, so run metadata is read where it
answers and otherwise recorded NOT_RE_READ. A run whose job pages cannot be
read after the retries is recorded UNAVAILABLE, never zero.

Usage: python3 -I fetch_before.py <cohort.json> <outdir>
"""
import hashlib
import json
import pathlib
import subprocess
import sys
import time

REPO = "repos/UOR-Foundation/lexlean"


def get(path, tries=6):
    last = ""
    for i in range(tries):
        p = subprocess.run(["gh", "api", path], capture_output=True, text=True)
        if p.returncode == 0:
            return p.stdout
        last = (p.stderr or p.stdout).strip()[-300:]
        if "Not Found" in last:
            break
        time.sleep(min(60, 3 * 2 ** i))
    raise RuntimeError(last)


def pages(base):
    """Every page of a jobs listing, at the largest page size that reads."""
    last = ""
    for per in (50, 30, 20, 10):
        try:
            got, n = [], 1
            while True:
                body = get(f"{base}&per_page={per}&page={n}")
                doc = json.loads(body)
                got.append((per, n, body))
                if n * per >= doc["total_count"] or not doc["jobs"]:
                    return got, doc["total_count"]
                n += 1
        except RuntimeError as error:
            last = str(error)
    raise RuntimeError(last)


def main():
    cohort, out = sys.argv[1], pathlib.Path(sys.argv[2])
    rows = json.load(open(cohort))["rows"]
    runs = [(r["number"], run["id"]) for r in rows for run in r["runs"]]
    assert len(runs) == len({i for _, i in runs}) == 128, len(runs)
    index = []
    for pr, rid in runs:
        d = out / str(rid)
        d.mkdir(parents=True, exist_ok=True)
        entry = {"pr": pr, "run": rid}
        try:
            meta = get(f"{REPO}/actions/runs/{rid}", tries=2)
            (d / "run.json").write_text(meta)
            entry["run_attempt"] = json.loads(meta)["run_attempt"]
            entry["meta"] = "READ"
        except RuntimeError as error:
            entry["meta"] = "NOT_RE_READ"
            entry["meta_error"] = str(error)[-120:]
        try:
            got, total = pages(f"{REPO}/actions/runs/{rid}/jobs?filter=all")
            for per, n, body in got:
                (d / f"jobs-all-p{n}-of{per}.json").write_text(body)
            entry.update({"total_count": total, "pages": len(got), "per_page": got[0][0], "jobs": "READ"})
        except RuntimeError as error:
            entry["jobs"] = "UNAVAILABLE"
            entry["jobs_error"] = str(error)[-200:]
        index.append(entry)
        print(json.dumps(entry), flush=True)
    (out / "index.json").write_text(json.dumps(index, indent=1))
    digests = {
        str(p.relative_to(out)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(out.rglob("*.json"))
        if p.name != "SHA256SUMS.json"
    }
    (out / "SHA256SUMS.json").write_text(json.dumps(digests, indent=1, sort_keys=True))


if __name__ == "__main__":
    main()
