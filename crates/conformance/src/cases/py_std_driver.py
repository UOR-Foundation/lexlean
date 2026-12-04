# Runs py-std renderings of calculus fixtures and compares them with the calculus interpreter's
# outcomes (conformance case CL-42). Input, a JSON file: a list of jobs
#   {"name", "module": path to the rendered .py, "arguments": [Value], "expected": Outcome}
# with Value and Outcome as `lexlean::calculus` serializes them. Output, one JSON line per job:
#   {"name", "result": "equal" | "differ" | "aborted", "detail"}.
# It never trusts Python's `==` alone: values are compared by type and structure, so `True` is not 1.
import importlib.util, json, sys

ORDER = {"lt": -1, "eq": 0, "gt": 1}

def cons(items):
    out = None
    for item in reversed(items):
        out = (item, out)
    return out

def to_py(v):
    k = v["kind"]
    if k == "unit": return None
    if k == "bool": return v["value"]
    if k in ("nat", "int", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"): return int(v["value"])
    if k == "string": return v["value"]
    if k == "bytes": return bytes.fromhex(v["hex"])
    if k == "ordering": return ORDER[v["value"]]
    if k == "none": return (0,)
    if k == "some": return (1, to_py(v["value"]))
    if k == "ok": return (0, to_py(v["value"]))
    if k == "error": return (1, to_py(v["value"]))
    if k == "list": return cons([to_py(x) for x in v["items"]])
    if k == "pair": return (to_py(v["left"]), to_py(v["right"]))
    if k == "adt": return (v["constructor"], *[to_py(x) for x in v["fields"]])
    if k == "closure": return (v["function"], *[to_py(x) for x in v["captures"]])
    raise ValueError(f"no value kind {k}")

def same(a, b):
    """Equal by type and structure, iteratively along tuples' last slot (lists are long, shallow)."""
    while True:
        if type(a) is not type(b):
            return False
        if type(a) is not tuple:
            return a == b
        if len(a) != len(b):
            return False
        for x, y in zip(a[:-1], b[:-1]):
            if not same(x, y):
                return False
        if not a:
            return True
        a, b = a[-1], b[-1]

def main(path):
    jobs = json.load(open(path, encoding="utf-8"))
    for job in jobs:
        spec = importlib.util.spec_from_file_location(f"fixture_{len(job['name'])}", job["module"])
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        expected = job["expected"]
        if expected["kind"] not in ("value", "overflow"):
            print(json.dumps({"name": job["name"], "result": "skipped", "detail": expected["kind"]}))
            continue
        try:
            got = module.run(*[to_py(a) for a in job["arguments"]])
        except RecursionError:
            print(json.dumps({"name": job["name"], "result": "aborted", "detail": "RecursionError"}))
            continue
        if expected["kind"] == "overflow":
            ok = got is module.OVERFLOW
        else:
            ok = got is not module.OVERFLOW and same(got, to_py(expected["value"]))
        print(json.dumps({"name": job["name"], "result": "equal" if ok else "differ",
                          "detail": "" if ok else f"got {got!r:.200} want {expected!r:.200}"}))

if __name__ == "__main__":
    sys.setrecursionlimit(1000)  # the default, stated: the driver measures the package as a host runs it
    main(sys.argv[1])
