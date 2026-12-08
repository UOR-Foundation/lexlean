"""Fail-closed admission evaluator. Only a trusted provider adapter may supply evidence."""
import re

def admit(policy, evidence):
    if evidence.get("complete") is not True:
        return False, "incomplete evidence"
    if evidence.get("repository") != policy.get("repository"):
        return False, "repository mismatch"
    for key in ("base", "head"):
        if not re.fullmatch("[0-9a-f]{40}", str(evidence.get(key, ""))):
            return False, "invalid commit identity"
    if evidence.get("draft") is not False:
        return False, "draft or unknown state"
    if evidence.get("impact") not in ("docs", "governance", "functional", "mixed"):
        return False, "unknown impact"
    number = evidence.get("pr")
    if type(number) is not int or number < 1:
        return False, "invalid pull request identity"
    if number in policy.get("retired_prs", []):
        return False, "retired intake identity"
    if number not in policy.get("existing_prs", []):
        exception = policy.get("intake_exceptions", {}).get(str(number))
        if not isinstance(exception, dict) or exception.get("base") != evidence["base"] or exception.get("head") != evidence["head"] or exception.get("decision") != evidence.get("decision") or exception.get("status") != "accepted":
            return False, "missing revision-bound intake exception"
    if number not in policy.get("existing_prs", []) or evidence.get("impact") != "docs":
        approvals = evidence.get("approvals", [])
        if not any(a.get("state") == "APPROVED" and
                   a.get("actor") in policy.get("authorized_reviewers", []) and
                   a.get("actor") != evidence.get("author") and
                   all(a.get(k) == evidence.get(k) for k in ("base", "head", "pr", "decision")) and
                   isinstance(evidence.get("decision"), str) and
                   re.fullmatch("[0-9a-f]{40}", evidence["decision"])
                   for a in approvals):
            return False, "missing independent exact-revision approval"
    return True, evidence["impact"]
