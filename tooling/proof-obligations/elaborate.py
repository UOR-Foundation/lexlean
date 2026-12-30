#!/usr/bin/env python3
"""Elaborate a `lexlean/lean-modules/1` document with the pinned Lean, module by module.

    elaborate.py LEAN_MODULES_JSON OUT_DIR [--reuse PREV_OUT_DIR PREV_JSON]

Writes each module's text under OUT_DIR/src and its .olean parts under OUT_DIR/build,
in the document's elaboration order, with OUT_DIR/build on LEAN_PATH. With --reuse,
a module whose text kappa and whose imports' kappas equal the previous run's is copied,
not elaborated (module-granular cutoff, the conservative rule). Prints one JSON line per
module: name, kappa, reused, wall ms, peak RSS kB (from /usr/bin/time).
"""
import json, os, shutil, subprocess, sys, time

def main():
    doc = json.load(open(sys.argv[1]))
    out = sys.argv[2]
    prev = None
    if len(sys.argv) > 3 and sys.argv[3] == "--reuse":
        prev_out, prev_doc = sys.argv[4], json.load(open(sys.argv[5]))
        prev = (prev_out, {m["lean_module"]: m["kappa"] for m in prev_doc["modules"]})
    src, build = os.path.join(out, "src"), os.path.join(out, "build")
    os.makedirs(src, exist_ok=True); os.makedirs(build, exist_ok=True)
    env = dict(os.environ, LEAN_PATH=build)
    dirty = set()
    total = 0.0
    for m in doc["modules"]:
        name, text = m["lean_module"], m["text"]
        rel = name.replace(".", "/")
        path = os.path.join(src, rel + ".lean")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "w").write(text)
        olean = os.path.join(build, rel + ".olean")
        os.makedirs(os.path.dirname(olean), exist_ok=True)
        imports = [l.split()[-1] for l in text.splitlines() if l.startswith(("import ", "public import "))]
        same = prev is not None and prev[1].get(name) == m["kappa"] and not any(i in dirty for i in imports)
        if same:
            # Every part Lean wrote for the module: the .olean, its .server and .private
            # companions, and the .ir file an importer needs to load it (Lean 4.32).
            for ext in (".olean", ".olean.server", ".olean.private", ".ir"):
                p = os.path.join(prev[0], "build", rel + ext)
                if os.path.exists(p):
                    shutil.copy2(p, os.path.join(build, rel + ext))
            print(json.dumps({"module": name, "kappa": m["kappa"], "reused": True}), flush=True)
            continue
        dirty.add(name)
        t0 = time.monotonic()
        r = subprocess.run(["/usr/bin/time", "-f", "%M", "lean", "-R", src, "-o", olean, path],
                           env=env, capture_output=True, text=True)
        ms = round((time.monotonic() - t0) * 1000)
        total += ms
        peak = r.stderr.strip().splitlines()[-1] if r.stderr.strip() else "?"
        print(json.dumps({"module": name, "kappa": m["kappa"], "reused": False, "ms": ms,
                          "peak_kb": peak, "exit": r.returncode}), flush=True)
        if r.returncode != 0:
            sys.stderr.write(r.stdout[-3000:] + r.stderr[-3000:])
            sys.exit(1)
    print(json.dumps({"elaborate_total_ms": round(total)}), flush=True)

main()
