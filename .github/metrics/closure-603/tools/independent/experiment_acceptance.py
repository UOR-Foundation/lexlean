"""Offline matched-subset receipt check for exp_group.py; not full qualification.
Expected chunks must come from an independently frozen experiment plan, not output.
Checks existing producer receipts, does not authenticate snapshot/toolchain provenance.
"""
import json
import math
import re
import sys


class Refused(ValueError):
    pass


def require(condition, reason):
    if not condition:
        raise Refused(reason)


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key: {key}")
        result[key] = value
    return result


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f, object_pairs_hook=unique_object)


def positive_int(x):
    return type(x) is int and x > 0


def nonnegative(x):
    return type(x) in (int, float) and math.isfinite(x) and x >= 0


def validate(expected, base, treatment, base_outputs, treatment_outputs):
    require(isinstance(expected, list) and bool(expected), "empty expected inventory")
    require(all(isinstance(x, str) and x for x in expected), "invalid chunk ID")
    require(len(set(expected)) == len(expected), "duplicate expected chunk")
    require(base.get("variant") == "base", "baseline variant")
    variant = treatment.get("variant")
    require(isinstance(variant, str) and (variant == "debug:none" or re.fullmatch(r"group:[1-9][0-9]*", variant) and int(variant[6:]) >= 2), "treatment variant")
    for name in ("jobs", "rep"):
        require(positive_int(base.get(name)) and positive_int(treatment.get(name)) and base[name] == treatment[name], f"unmatched {name}")
    for label, receipt, outputs in (("base", base, base_outputs), ("treatment", treatment, treatment_outputs)):
        for key in ("build_exit", "exec_nonzero"):
            require(type(receipt.get(key)) is int and receipt[key] == 0, f"{label}: {key} not success")
        require(type(receipt.get("chunks")) is int and receipt["chunks"] == len(expected), f"{label}: receipt chunk count")
        require(isinstance(outputs, dict) and set(outputs) == set(expected), f"{label}: missing or extra output")
        for key in ("build_wall_s", "build_cpu_s", "exec_wall_s", "target_bytes"):
            require(nonnegative(receipt.get(key)), f"{label}: invalid {key}")
        require(receipt["build_wall_s"] > 0, f"{label}: nonpositive build duration")
        for chunk, row in outputs.items():
            require(isinstance(row, dict) and type(row.get("exit")) is int and row["exit"] == 0, f"{label}: {chunk} failed")
            digest = row.get("stdout_sha256")
            require(isinstance(digest, str) and re.fullmatch(r"[0-9a-f]{64}", digest), f"{label}: {chunk} invalid stdout digest")
    changed = [chunk for chunk in expected if base_outputs[chunk]["stdout_sha256"] != treatment_outputs[chunk]["stdout_sha256"]]
    require(not changed, f"stdout differs: {changed[:5]}")
    return {"status": "MATCHED_SUBSET_OUTPUTS", "chunks": len(expected), "variant": variant,
            "build_wall_delta_pct": round(100 * (treatment["build_wall_s"] / base["build_wall_s"] - 1), 3),
            "limits": "Receipt-level subset comparison only; independently verify source snapshot, environment, repetitions, resource ceilings, full oracle/plant/export and native stack evidence."}


def main():
    try:
        require(len(sys.argv) == 6, "usage: experiment_acceptance.py expected.json base-receipt.json treatment-receipt.json base-outputs.json treatment-outputs.json")
        print(json.dumps(validate(*(load(p) for p in sys.argv[1:])), sort_keys=True))
    except (Refused, OSError, ValueError, TypeError, AttributeError) as e:
        print(f"REFUSED: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
