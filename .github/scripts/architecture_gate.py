"""Protected admission entry point. Policy and code must come from the trusted base."""
import argparse
import json
import re
import subprocess
from architecture_admission import admit
from architecture_provider import evidence
from architecture_impact import classify

def evaluate(policy, repo, number, base, head):
    impact = classify(base, head)
    if impact == "unknown":
        return False, "unknown impact; protected bootstrap review required"
    decision = policy.get("decisions", {}).get(str(number))
    if impact != "docs" or number not in policy.get("existing_prs", []):
        if not isinstance(decision, dict) or decision.get("status") != "accepted":
            return False, "no accepted canonical decision"
        revision = decision.get("revision", "")
        path = decision.get("path", "")
        if not re.fullmatch("[0-9a-f]{40}", revision) or not re.fullmatch(r"docs/adr/[A-Za-z0-9_.-]+\.md", path):
            return False, "invalid canonical decision reference"
        blob = subprocess.check_output(["git","rev-parse",base+":"+path],text=True).strip()
        if blob != revision:
            return False, "canonical decision revision mismatch"
    else:
        revision = None
    return admit(policy, evidence(repo, number, base, head, impact, revision))

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for key in ("policy","repo","base","head"):
        p.add_argument("--"+key,required=True)
    p.add_argument("--pr",required=True,type=int)
    a=p.parse_args()
    try:
        with open(a.policy,encoding="utf-8") as f:
            policy=json.load(f)
        ok, reason=evaluate(policy,a.repo,a.pr,a.base,a.head)
    except (ValueError,KeyError,TypeError,OSError,subprocess.SubprocessError) as exc:
        ok,reason=False,"evidence unavailable: "+str(exc)
    print(json.dumps(dict(admitted=ok,route=reason if ok else None,reason=reason)))
    return 0 if ok else 1

if __name__=="__main__":
    raise SystemExit(main())
