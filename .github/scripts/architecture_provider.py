"""Read-only GitHub evidence adapter. Run only from a protected checkout.
No candidate code is executed. An approval must explicitly bind base and decision.
"""
import json
import os
import subprocess
import re

def api(path):
    return json.loads(subprocess.check_output(["gh", "api", path], text=True))

def pages(path):
    result = json.loads(subprocess.check_output(
        ["gh", "api", "--paginate", "--slurp", path], text=True))
    if not isinstance(result, list) or any(not isinstance(p, list) for p in result):
        raise ValueError("incomplete paginated response")
    return [item for page in result for item in page]

def evidence(repo, number, expected_base, expected_head, impact, decision):
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo) or type(number) is not int or number < 1:
        raise ValueError("invalid repository or PR")
    path = f"repos/{repo}/pulls/{number}"
    p = api(path)
    if p["base"]["sha"] != expected_base or p["head"]["sha"] != expected_head or p["state"] != "open":
        raise ValueError("PR identity changed")
    reviews = pages(path + "/reviews?per_page=100")
    latest = {}
    for review in sorted(reviews, key=lambda x: x["id"]):
        if review["state"] in ("APPROVED", "CHANGES_REQUESTED", "DISMISSED"):
            latest[review["user"]["login"]] = review
    approvals = []
    marker = f"Architecture-admission: base={expected_base} decision={decision}"
    for actor, review in latest.items():
        if review["state"] == "APPROVED" and review["commit_id"] == expected_head and marker in (review.get("body") or "").splitlines():
            approvals.append(dict(actor=actor,state="APPROVED",base=expected_base,head=expected_head,pr=number,decision=decision))
    q = api(path)
    if any(p[k] != q[k] for k in ("state","draft","head","base","updated_at")):
        raise ValueError("PR changed during evidence acquisition")
    return dict(repository=repo,pr=number,base=expected_base,head=expected_head,
                draft=p["draft"],author=p["user"]["login"],impact=impact,
                decision=decision,approvals=approvals,complete=True)
