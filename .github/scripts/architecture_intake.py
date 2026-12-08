"""Deterministic WIP intake report. Inputs require trusted provider custody.
Never grants admission, closes work, or mutates the ratchet.
"""
import argparse
import json
import sys

def integer(value):
    return type(value) is int and value >= 0

def ids(values):
    if not isinstance(values, list) or any(not integer(n) or n == 0 for n in values):
        raise ValueError("invalid work-item IDs")
    if len(set(values)) != len(values):
        raise ValueError("duplicate work-item IDs")
    return set(values)

def assess(policy, snapshot):
    if policy.get("schema") != "lexlean/intake-baseline/1":
        raise ValueError("unknown policy schema")
    if snapshot.get("schema") != "lexlean/intake-snapshot/1":
        raise ValueError("unknown snapshot schema")
    if snapshot.get("repository") != policy.get("repository") or not policy.get("repository"):
        raise ValueError("repository mismatch")
    if snapshot.get("complete") is not True:
        raise ValueError("incomplete provider inventory")
    existing = ids(policy["existing_prs"])
    retired = ids(policy["retired_prs"])
    current = ids(snapshot["open_prs"])
    issues = ids(snapshot["open_issues"])
    if current & issues or existing & retired:
        raise ValueError("contradictory item identities")
    ceiling = policy["pr_ceiling"]
    issue_ceiling = policy["issue_recovery_ceiling"]
    if not integer(ceiling) or not integer(issue_ceiling) or ceiling != len(existing):
        raise ValueError("invalid ratchet baseline")
    if snapshot.get("combined_open_count") != len(current) + len(issues):
        raise ValueError("combined provider count mismatch")
    # An absent item is only a retirement candidate. Trusted closure and
    # reviewed policy update are required before lowering the durable ceiling.
    new = current - existing
    return {
        "schema": "lexlean/intake-report/1",
        "repository": policy["repository"],
        "mode": "report-only",
        "admission": False,
        "pr_count": len(current),
        "pr_ceiling": ceiling,
        "issue_count": len(issues),
        "issue_recovery_ceiling": issue_ceiling,
        "unreviewed_new_prs": sorted(new),
        "reopened_retired_prs": sorted(current & retired),
        "retirement_candidates": sorted(existing - current),
        "new_intake_requires_review": bool(new or len(current) > ceiling),
        "issue_recovery_required": len(issues) > issue_ceiling,
        "existing_delivery_blocked": False,
        "defect_reporting_blocked": False,
    }

def read(path):
    def unique(pairs):
        result = {}
        for k, v in pairs:
            if k in result:
                raise ValueError("duplicate JSON key")
            result[k] = v
        return result
    with open(path, encoding="utf-8") as f:
        return json.load(f, object_pairs_hook=unique)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--policy", required=True)
    p.add_argument("--snapshot", required=True)
    a = p.parse_args()
    try:
        print(json.dumps(assess(read(a.policy), read(a.snapshot)), sort_keys=True, indent=2))
    except (ValueError, KeyError, TypeError, AttributeError, OSError) as exc:
        print("intake report refused: " + str(exc), file=sys.stderr)
        return 2
    return 0

if __name__ == "__main__":
    sys.exit(main())
