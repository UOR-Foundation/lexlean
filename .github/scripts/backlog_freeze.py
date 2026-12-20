"""Run only from trusted main. Never fetch or execute a contributor's tree."""
import json
import os
import re
import urllib.request

ISSUES = set([15,27,30,92,106,115,116,119,120,121,122,123,125,128,164,179,222,249,260,267,268,269,270,271,272,273,274,275,276,277,291,301,306,316,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,358,359,360,376,379,380,381,383,385,387,388,391,404,412,420,423,424,425,426,427,434,435,438,440,454,468,494,530,546,552,555,583,637,638,641,665,666,667,668,669,670,671,675,682,684,691,694,695,699,707,716,718,719,720,721,724,733,737])
PULLS = set([239,247,295,303,362,433,437,439,481,482,537,538,542,544,548,549,558,565,568,582,585,588,589,592,593,594,628,672,689,692,693,696,697,700,701,702,703,704,705,706,709,710,722,728,729,730,731,735,736,740,741])
BASELINE = ISSUES | PULLS
START = "2026-12-20T19:42:50Z"
CONTEXT = "backlog/freeze"
ROOT = "https://api.github.com/repos/UOR-Foundation/lexlean"


def api(path, method="GET", data=None):
    request = urllib.request.Request(
        ROOT + path, method=method,
        headers={"Authorization": "Bearer " + os.environ["GH_TOKEN"],
                 "Content-Type": "application/json", "Accept": "application/vnd.github+json"},
        data=json.dumps(data).encode() if data else None)
    with urllib.request.urlopen(request, timeout=25) as response:
        return json.load(response)


def pages(path):
    sep = "&" if "?" in path else "?"
    for page in range(1, 101):
        batch = api(f"{path}{sep}per_page=100&page={page}")
        if not isinstance(batch, list):
            raise ValueError("invalid inventory")
        yield from batch
        if len(batch) < 100:
            return
    raise ValueError("incomplete inventory")


def retired(number):
    return any(e["event"] == "closed" and e["created_at"] >= START
               for e in pages(f"/issues/{number}/events"))


def authorize(pr, active):
    # A maintainer attests scope and acceptance evidence on the exact revision.
    number = pr["number"]
    for c in reversed(list(pages(f"/issues/{number}/comments"))):
        body = (c["body"] or "").strip()
        if not body.startswith("/backlog-"):
            continue
        actor = c["user"]["login"]
        if actor == pr["user"]["login"] or c["user"]["type"] != "User":
            continue
        role = api(f"/collaborators/{actor}/permission")
        if role.get("role_name") not in ("admin", "maintain") and role.get("permission") != "admin":
            continue
        if c["updated_at"] != c["created_at"] or c["created_at"] < START:
            return False
        parts = body.split(maxsplit=4)
        if len(parts) != 5 or len(parts[4].strip()) < 20:
            return False
        cmd, target, head, base, _ = parts
        if head != pr["head"]["sha"] or base != pr["base"]["sha"]:
            return False
        if cmd == "/backlog-exception" and target == "critical":
            return True
        if cmd != "/backlog-admit" or not re.fullmatch(r"#[1-9][0-9]*", target):
            return False
        item = int(target[1:])
        return item != number and item in active and not retired(item)
    return False


def evaluate(pr, active):
    n = pr["number"]
    sha = pr["head"]["sha"]
    allowed = bool(active) and authorize(pr, active)
    state = "success" if allowed else "failure"
    message = "Maintainer verified scope" if allowed else "Needs independent backlog admission on this head and base"
    path = f"/statuses/{sha}"
    current = next((s for s in pages(f"/commits/{sha}/statuses")
                    if s["context"] == CONTEXT), None)
    if not current or current["state"] != state:
        api(path, "POST", {"state": state, "context": CONTEXT, "description": message})
    print(n, state)
    return allowed


def critical_issue(n):
    for c in reversed(list(pages(f"/issues/{n}/comments"))):
        body = (c["body"] or "").strip()
        if not body.startswith("/backlog-") or c["user"]["type"] != "User":
            continue
        role = api("/collaborators/" + c["user"]["login"] + "/permission")
        if role.get("role_name") in ("admin", "maintain") or role.get("permission") == "admin":
            return (c["created_at"] == c["updated_at"] and c["created_at"] >= START
                    and bool(re.fullmatch(r"/backlog-exception critical .{20,}", body)))
    return False


def main():
    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf8") as stream:
        event = json.load(stream)
    subject = event.get("issue") or event.get("pull_request") or {}
    requested = subject.get("number")
    run = event.get("workflow_run")
    if run and run["event"] != "pull_request":
        return
    rows = list(pages("/issues?state=open&sort=created&direction=asc"))
    opened = {r["number"] for r in rows}
    if len(opened) != len(rows):
        raise ValueError("inconsistent inventory")
    pulls = list(pages("/pulls?state=open"))
    active = opened & BASELINE
    full = not (requested or run) or event.get("action") == "closed"
    if full:
        active = {n for n in active if not retired(n)}
        print("Remaining ceiling", len(active & ISSUES), len(active & PULLS))
    elif requested in active and retired(requested):
        active.remove(requested)
    for pr in pulls:
        n = pr["number"]
        sha = pr["head"]["sha"]
        if not full and n != requested and not (run and run["head_sha"] == sha):
            continue
        unique = sum(p["head"]["sha"] == sha for p in pulls) == 1
        passed = evaluate(pr, active if unique else set())
        if n not in active and not passed and (n in BASELINE or pr["created_at"] > START or
                any(e["event"] == "reopened" and e["created_at"] >= START
                    for e in pages(f"/issues/{n}/events"))):
            # Close reversibly. The branch, comments and evidence remain intact.
            current = api(f"/pulls/{n}")
            if current["head"]["sha"] == sha and current["state"] == "open":
                api(f"/pulls/{n}", "PATCH", {"state": "closed"})
    for row in rows:
        n = row["number"]
        if "pull_request" in row or n in active or (not full and n != requested):
            continue
        if n not in BASELINE and row["created_at"] <= START and not any(
                e["event"] == "reopened" and e["created_at"] >= START
                for e in pages(f"/issues/{n}/events")):
            continue
        if not critical_issue(n):
            api(f"/issues/{n}", "PATCH", {"state": "closed", "state_reason": "not_planned"})


if __name__ == "__main__":
    main()
