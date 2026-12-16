# Judge one folder's result against an answer fixed before the run. Usage: check.py p6|p6b|prod <out.json> <project folder>
import json, sys, os, re, hashlib
kind, out, proj = sys.argv[1:4]
text = open(out, encoding="utf-8-sig").read()
if not text.strip(): print(kind, "DIFFERENT FROM EXPECTED: no result was written"); sys.exit(1)
d = json.loads(text); bad = []
def need(ok, what):
    if not ok: bad.append(what)
codes = sorted(x["code"] for x in d["diagnostics"] if x["severity"] == "error"); L = os.path.join(proj, ".lexlean")
ls = lambda n: sorted(os.listdir(os.path.join(L, n))) if os.path.isdir(os.path.join(L, n)) else []
need(d["command"] == "verify", "not a verify result")
if kind == "p6":
    need(codes == ["LLV7002", "LLV7019"], f"codes {codes}, expected one LLV7002 and one LLV7019")
    need(d["exit_code"] == 1 and d["success"] is False, "exit code or success")
    by = {x["code"]: json.dumps(x, ensure_ascii=False) for x in d["diagnostics"]}
    need("`fails` is refuted" in by.get("LLV7019", "") and "¬(((2 + 2) = 5))" in by.get("LLV7019", ""), "LLV7019 does not refute `fails`")
    src = open(os.path.join(proj, "src/App.lex.tex"), encoding="utf-8").read().split("\n")
    at = [src[x["primary"]["line_start"] - 1] for x in d["diagnostics"] if x["code"] == "LLV7002"]   # LLV7002 points at the claim's line and does not name it
    need(len(at) == 1 and "open_claim" in at[0], "LLV7002 does not point at open_claim")
    need("`holds`" not in "".join(by.values()), "the true claim is named in an error")
    need(ls("verified") == [], "something stands under verified/")
    need(len(ls("refutations")) == 1, f"refutations/ holds {len(ls('refutations'))}, expected 1")
else:
    need(codes == [] and d["exit_code"] == 0 and d["success"] is True, f"not verified: exit {d['exit_code']}, {codes}")
    need(re.fullmatch(r"blake3:[0-9a-f]{64}", d.get("attestation_id", "")) is not None, "no attestation")
    need(len(ls("verified")) == 1, f"verified/ holds {len(ls('verified'))}, expected 1")
print(kind, "PASS" if not bad else "DIFFERENT FROM EXPECTED: " + "; ".join(bad), "| exit", d["exit_code"], "| errors", codes, "| attestation", d.get("attestation_id", "-"), "| refutations", ls("refutations"))
sys.exit(bool(bad))
